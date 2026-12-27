use traversal_core::{
    board::row_of,
    pieces::PieceKind,
    position::{Outcome, Position},
};

const SCORE_RATE: i32 = 200;
const DISTANCE_RATE: i32 = 10;
const MATERIAL_RATE: i32 = 50;
const SENTINEL_RATE: i32 = 30;

pub fn evaluate(pos: &Position) -> i32 {
    let player = pos.side_to_move();
    let mut score = 0;
    if let Some(result) = pos.result() {
        return match result {
            Outcome::Win(p) => {
                if p == player {
                    10000
                } else {
                    -10000
                }
            }
            Outcome::Draw => 0,
        };
    }
    score += SCORE_RATE * (pos.score(player) as i32 - pos.score(player.opponent()) as i32);
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score += DISTANCE_RATE
                * piece.kind.strength() as i32
                * (player.opponent().goal_row() as i32 - row_of(piece.square) as i32).abs()
        } else {
            score -= DISTANCE_RATE
                * piece.kind.strength() as i32
                * (player.goal_row() as i32 - row_of(piece.square) as i32).abs()
        }
    }
    score
}

pub fn evaluatev2(pos: &Position) -> i32 {
    let player = pos.side_to_move();
    let mut score = 0;
    if let Some(result) = pos.result() {
        return match result {
            Outcome::Win(p) => {
                if p == player {
                    10000
                } else {
                    -10000
                }
            }
            Outcome::Draw => 0,
        };
    }
    score += SCORE_RATE * (pos.score(player) as i32 - pos.score(player.opponent()) as i32);
    let mut my_sentinel_progress = 0;
    let mut opponent_sentinel_progress = 0;
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score += DISTANCE_RATE
                * piece.kind.strength() as i32
                * (player.opponent().goal_row() as i32 - row_of(piece.square) as i32).abs();
            score += MATERIAL_RATE * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress =
                    (player.opponent().goal_row() as i32 - row_of(piece.square) as i32).abs();
                my_sentinel_progress = my_sentinel_progress.max(sentinel_progress);
            }
        } else {
            score -= DISTANCE_RATE
                * piece.kind.strength() as i32
                * (player.goal_row() as i32 - row_of(piece.square) as i32).abs();
            score -= MATERIAL_RATE * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress =
                    (player.goal_row() as i32 - row_of(piece.square) as i32).abs();
                opponent_sentinel_progress = opponent_sentinel_progress.max(sentinel_progress);
            }
        }
    }
    if pos.score(player) == 0 && pos.score(player.opponent()) == 0 {
        score += SENTINEL_RATE * my_sentinel_progress;
        score -= SENTINEL_RATE * opponent_sentinel_progress;
    }
    score
}
