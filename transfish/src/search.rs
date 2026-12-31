use std::{
    cmp::Reverse,
    time::{Duration, Instant},
};

use traversal_core::{
    board::{NB_PIECES, NUM_SQUARE},
    movegen::{generate_moves, generate_noisy_moves},
    position::{Move, Position},
};

use crate::{
    tt::{Bound, TTEntry, TranspositionTable},
    zobrist::Zobrist,
};
const INF: i32 = 1_000_000;
const END_GAME_THRESHOLD: i32 = 9_000;
const Q_MAX_DEPTH: usize = 8;
const MAX_PLY: usize = 64;

pub struct Searcher<E> {
    pub eval: E,
    pub tt: TranspositionTable,
    pub zobrist: Zobrist,
    pub depth: usize,
    pub quiescence: bool,
    pub time_limit: Duration,
    pub killers: [[Option<Move>; 2]; MAX_PLY],
    pub depth_sum: usize,
    pub move_count: usize,
    pub history: [[i32; NUM_SQUARE]; NB_PIECES],
    pub history_check: bool,
}

impl<E: Fn(&Position) -> i32> Searcher<E> {
    pub fn new(
        eval: E,
        tt_size: usize,
        depth: usize,
        quiescence: bool,
        history_check: bool,
        time_limit: Duration,
    ) -> Searcher<E> {
        let tt = TranspositionTable::new(tt_size);
        let zobrist = Zobrist::new(0);
        let killers = [[None; 2]; MAX_PLY];
        let depth_sum = 0;
        let move_count = 0;
        let history = [[0; NUM_SQUARE]; NB_PIECES];
        Searcher {
            eval,
            tt,
            zobrist,
            depth,
            quiescence,
            time_limit,
            killers,
            depth_sum,
            move_count,
            history,
            history_check,
        }
    }
    pub fn depth(&self) -> usize {
        self.depth
    }
    pub fn negamax(
        &mut self,
        pos: &Position,
        depth: usize,
        mut alpha: i32,
        beta: i32,
        ply: usize,
    ) -> i32 {
        if pos.result().is_some() {
            let score = (self.eval)(pos);
            if score > 0 {
                return score - ply as i32;
            } else if score < 0 {
                return score + ply as i32;
            } else {
                return score;
            }
        }
        if depth == 0 {
            if self.quiescence {
                return self.quiescence(pos, alpha, beta, ply, Q_MAX_DEPTH);
            }
            return (self.eval)(pos);
        }
        let hash = self.zobrist.hash(pos);
        let mut tt_move = None;
        if let Some(entry) = self.tt.probe(hash) {
            tt_move = entry.best_move;
            let score = if entry.score > END_GAME_THRESHOLD {
                entry.score - ply as i32
            } else if entry.score < -END_GAME_THRESHOLD {
                entry.score + ply as i32
            } else {
                entry.score
            };
            if entry.depth >= depth {
                match entry.bound {
                    Bound::Exact => return score,
                    Bound::Lower => {
                        if score >= beta {
                            return score;
                        }
                    }
                    Bound::Upper => {
                        if score <= alpha {
                            return score;
                        }
                    }
                };
            }
        }
        let alpha_origin = alpha;
        let mut best_mv = None;
        let mut max_score = -INF;
        let mut moves = generate_moves(pos);
        let killers = if ply < MAX_PLY {
            self.killers[ply]
        } else {
            [None; 2]
        };
        moves.sort_by_key(|&mv| {
            if Some(mv) == tt_move {
                Reverse((5, 0))
            } else if Some(mv) == killers[0] {
                Reverse((3, 0))
            } else if Some(mv) == killers[1] {
                Reverse((2, 0))
            } else if is_noisy(pos, mv) {
                Reverse((4, move_priority(pos, mv)))
            } else if let Move::Step { piece, to } = mv {
                if self.history_check {
                    Reverse((1, self.history[piece as usize][to]))
                } else {
                    Reverse((1, 0))
                }
            } else {
                Reverse((1, 0))
            }
        });
        if moves.is_empty() {
            return (self.eval)(pos);
        }
        for (i, &mv) in moves.iter().enumerate() {
            let mut next_pos = *pos;
            next_pos.apply_move(mv);
            let after_opponent = if depth >= 3
                && i >= 3
                && !is_noisy(pos, mv)
                && Some(mv) != tt_move
                && Some(mv) != killers[0]
                && Some(mv) != killers[1]
            {
                let score = -self.negamax(&next_pos, depth - 2, -beta, -alpha, ply + 1);
                if score <= alpha {
                    score
                } else {
                    -self.negamax(&next_pos, depth - 1, -beta, -alpha, ply + 1)
                }
            } else {
                -self.negamax(&next_pos, depth - 1, -beta, -alpha, ply + 1)
            };
            if after_opponent > max_score {
                max_score = after_opponent;
            }
            if max_score > alpha {
                alpha = max_score;
                best_mv = Some(mv);
            }
            if alpha >= beta {
                let noisy = is_noisy(pos, mv);
                if !noisy && ply < MAX_PLY && self.killers[ply][0] != Some(mv) {
                    self.killers[ply][1] = self.killers[ply][0];
                    self.killers[ply][0] = Some(mv);
                }
                if !noisy && let Move::Step { piece, to } = mv {
                    self.history[piece as usize][to] += depth as i32 * depth as i32;
                }
                break;
            }
        }
        let bound = if max_score <= alpha_origin {
            Bound::Upper
        } else if max_score >= beta {
            Bound::Lower
        } else {
            Bound::Exact
        };
        let stored_score = if max_score > END_GAME_THRESHOLD {
            max_score + ply as i32
        } else if max_score < -END_GAME_THRESHOLD {
            max_score - ply as i32
        } else {
            max_score
        };
        self.tt.store(TTEntry {
            key: hash,
            depth,
            score: stored_score,
            bound,
            best_move: best_mv,
        });
        max_score
    }
    pub fn best_move(
        &mut self,
        pos: &Position,
        depth: usize,
        prev_best: Option<Move>,
    ) -> Option<Move> {
        if depth == 0 || pos.result().is_some() {
            return None;
        }
        let mut max_score = -INF;
        let mut moves = generate_moves(pos);
        moves.sort_by_key(|&mv| {
            if Some(mv) == prev_best {
                Reverse(i32::MAX)
            } else {
                Reverse(move_priority(pos, mv))
            }
        });
        let mut best_mv = None;
        let mut alpha = -INF;
        for &mv in moves.iter() {
            let mut next_pos = *pos;
            next_pos.apply_move(mv);
            let after_opponent = -self.negamax(&next_pos, depth - 1, -INF, -alpha, 1);
            if after_opponent > max_score {
                max_score = after_opponent;
                best_mv = Some(mv);
            }
            if max_score > alpha {
                alpha = max_score;
            }
        }
        best_mv
    }
    pub fn iterative_deepening(&mut self, pos: &Position, max_depth: usize) -> Option<Move> {
        let mut mv = None;
        let mut reached = 0;
        let start = Instant::now();
        for d in 1..=max_depth {
            mv = self.best_move(pos, d, mv);
            reached = d;
            if start.elapsed() > self.time_limit / 10 {
                break;
            }
        }
        self.depth_sum += reached;
        self.move_count += 1;
        mv
    }
    pub fn quiescence(
        &mut self,
        pos: &Position,
        mut alpha: i32,
        beta: i32,
        ply: usize,
        qdepth: usize,
    ) -> i32 {
        if pos.result().is_some() {
            let score = (self.eval)(pos);
            if score > 0 {
                return score - ply as i32;
            } else if score < 0 {
                return score + ply as i32;
            } else {
                return score;
            }
        }
        let stand_pat = (self.eval)(pos);
        if qdepth == 0 {
            return stand_pat;
        }
        if stand_pat >= beta {
            return stand_pat;
        } else if stand_pat > alpha {
            alpha = stand_pat;
        }
        let mut moves = generate_noisy_moves(pos);
        moves.sort_by_key(|&mv| Reverse(move_priority(pos, mv)));
        let mut max_score = stand_pat;
        for &mv in moves.iter() {
            let mut next_pos = *pos;
            next_pos.apply_move(mv);
            let after_opponent = -self.quiescence(&next_pos, -beta, -alpha, ply + 1, qdepth - 1);
            if after_opponent > max_score {
                max_score = after_opponent;
            }
            if max_score > alpha {
                alpha = max_score;
            }
            if alpha >= beta {
                break;
            }
        }
        max_score
    }
    pub fn average_depth(&self) -> f32 {
        self.depth_sum as f32 / (self.move_count as f32 + 1e-6)
    }
}

pub fn move_priority(pos: &Position, mv: Move) -> i32 {
    match mv {
        Move::Finish { piece } => {
            let piece = pos.piece(piece as usize).expect("no piece to move");
            piece.kind.strength() as i32 * 100
        }
        Move::Step { piece: _, to } => {
            if let Some(piece) = pos.piece_at(to) {
                piece.kind.strength() as i32 * 20
            } else {
                1
            }
        }
    }
}

pub fn is_noisy(pos: &Position, mv: Move) -> bool {
    match mv {
        Move::Finish { .. } => true,
        Move::Step { to, .. } => pos.piece_at(to).is_some(),
    }
}
