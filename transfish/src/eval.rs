use traversal_core::{
    board::row_of,
    pieces::{PieceKind, Player},
    position::{Outcome, Position},
};

const SCORE_RATE: i32 = 200;
const DISTANCE_RATE: i32 = 10;
const DISTANCE_RATE_V3: i32 = 3;
const MATERIAL_RATE: i32 = 50;
const SENTINEL_RATE: i32 = 30;
const MAX_DISTANCE: i32 = 30;

const SCORE_RATE_TUNING: i32 = 132;
const DISTANCE_RATE_TUNING: i32 = 8;
const MATERIAL_RATE_TUNING: i32 = -18;
const SENTINEL_RATE_TUNING: i32 = 34;

const SCORE_RATE_TUNING_V2: i32 = 238;
const DISTANCE_RATE_TUNING_V2: i32 = 11;
const MATERIAL_RATE_TUNING_V2: i32 = -30;
const SENTINEL_RATE_TUNING_V2: i32 = 34;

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

pub fn evaluatev3(pos: &Position) -> i32 {
    let player = pos.side_to_move();
    let my_goal_cost = if player == Player::One {
        pos.board().p1_goal_cost()
    } else {
        pos.board().p2_goal_cost()
    };
    let opponent_goal_cost = if player.opponent() == Player::Two {
        pos.board().p2_goal_cost()
    } else {
        pos.board().p1_goal_cost()
    };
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
    let mut my_sentinel_progress = i32::MAX;
    let mut opponent_sentinel_progress = i32::MAX;
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score += DISTANCE_RATE_V3
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - my_goal_cost[piece.square] as i32).max(0);
            score += MATERIAL_RATE * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = my_goal_cost[piece.square] as i32;
                my_sentinel_progress = my_sentinel_progress.min(sentinel_progress);
            }
        } else {
            score -= DISTANCE_RATE_V3
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - opponent_goal_cost[piece.square] as i32).max(0);
            score -= MATERIAL_RATE * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = opponent_goal_cost[piece.square] as i32;
                opponent_sentinel_progress = opponent_sentinel_progress.min(sentinel_progress);
            }
        }
    }
    if pos.score(player) == 0 && pos.score(player.opponent()) == 0 {
        if my_sentinel_progress != i32::MAX {
            score += SENTINEL_RATE * (MAX_DISTANCE - my_sentinel_progress).max(0);
        }
        if opponent_sentinel_progress != i32::MAX {
            score -= SENTINEL_RATE * (MAX_DISTANCE - opponent_sentinel_progress).max(0);
        }
    }
    score
}

//score,distance,mat,sentinels
pub fn featurev4(pos: &Position) -> [f32; 4] {
    let player = pos.side_to_move();
    let my_goal_cost = if player == Player::One {
        pos.board().p1_goal_cost()
    } else {
        pos.board().p2_goal_cost()
    };
    let opponent_goal_cost = if player.opponent() == Player::Two {
        pos.board().p2_goal_cost()
    } else {
        pos.board().p1_goal_cost()
    };
    let mut score = [0.0; 4];
    if pos.result().is_some() {
        return [0.0; 4];
    }
    score[0] = (pos.score(player) as i32 - pos.score(player.opponent()) as i32) as f32;
    let mut my_sentinel_progress = i32::MAX;
    let mut opponent_sentinel_progress = i32::MAX;
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score[1] += piece.kind.strength() as f32
                * (MAX_DISTANCE - my_goal_cost[piece.square] as i32).max(0) as f32;
            score[2] += piece.kind.strength() as f32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = my_goal_cost[piece.square] as i32;
                my_sentinel_progress = my_sentinel_progress.min(sentinel_progress);
            }
        } else {
            score[1] -= piece.kind.strength() as f32
                * (MAX_DISTANCE - opponent_goal_cost[piece.square] as i32).max(0) as f32;
            score[2] -= piece.kind.strength() as f32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = opponent_goal_cost[piece.square] as i32;
                opponent_sentinel_progress = opponent_sentinel_progress.min(sentinel_progress);
            }
        }
    }
    if pos.score(player) == 0 && pos.score(player.opponent()) == 0 {
        if my_sentinel_progress != i32::MAX {
            score[3] += (MAX_DISTANCE - my_sentinel_progress).max(0) as f32;
        }
        if opponent_sentinel_progress != i32::MAX {
            score[3] -= (MAX_DISTANCE - opponent_sentinel_progress).max(0) as f32;
        }
    }
    score
}
pub fn evaluatev4(pos: &Position) -> i32 {
    let player = pos.side_to_move();
    let my_goal_cost = if player == Player::One {
        pos.board().p1_goal_cost()
    } else {
        pos.board().p2_goal_cost()
    };
    let opponent_goal_cost = if player.opponent() == Player::Two {
        pos.board().p2_goal_cost()
    } else {
        pos.board().p1_goal_cost()
    };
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
    score += SCORE_RATE_TUNING * (pos.score(player) as i32 - pos.score(player.opponent()) as i32);
    let mut my_sentinel_progress = i32::MAX;
    let mut opponent_sentinel_progress = i32::MAX;
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score += DISTANCE_RATE_TUNING
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - my_goal_cost[piece.square] as i32).max(0);
            score += MATERIAL_RATE_TUNING * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = my_goal_cost[piece.square] as i32;
                my_sentinel_progress = my_sentinel_progress.min(sentinel_progress);
            }
        } else {
            score -= DISTANCE_RATE_TUNING
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - opponent_goal_cost[piece.square] as i32).max(0);
            score -= MATERIAL_RATE_TUNING * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = opponent_goal_cost[piece.square] as i32;
                opponent_sentinel_progress = opponent_sentinel_progress.min(sentinel_progress);
            }
        }
    }
    if pos.score(player) == 0 && pos.score(player.opponent()) == 0 {
        if my_sentinel_progress != i32::MAX {
            score += SENTINEL_RATE_TUNING * (MAX_DISTANCE - my_sentinel_progress).max(0);
        }
        if opponent_sentinel_progress != i32::MAX {
            score -= SENTINEL_RATE_TUNING * (MAX_DISTANCE - opponent_sentinel_progress).max(0);
        }
    }
    score
}
pub fn evaluatev5(pos: &Position) -> i32 {
    let player = pos.side_to_move();
    let my_goal_cost = if player == Player::One {
        pos.board().p1_goal_cost()
    } else {
        pos.board().p2_goal_cost()
    };
    let opponent_goal_cost = if player.opponent() == Player::Two {
        pos.board().p2_goal_cost()
    } else {
        pos.board().p1_goal_cost()
    };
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
    score += SCORE_RATE_TUNING_V2 * (pos.score(player) as i32 - pos.score(player.opponent()) as i32);
    let mut my_sentinel_progress = i32::MAX;
    let mut opponent_sentinel_progress = i32::MAX;
    for piece in pos.pieces().iter() {
        if piece.is_none() {
            continue;
        }
        let piece = piece.unwrap();
        let owner = piece.owner;
        if player == owner {
            score += DISTANCE_RATE_TUNING_V2
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - my_goal_cost[piece.square] as i32).max(0);
            score += MATERIAL_RATE_TUNING_V2 * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = my_goal_cost[piece.square] as i32;
                my_sentinel_progress = my_sentinel_progress.min(sentinel_progress);
            }
        } else {
            score -= DISTANCE_RATE_TUNING_V2
                * piece.kind.strength() as i32
                * (MAX_DISTANCE - opponent_goal_cost[piece.square] as i32).max(0);
            score -= MATERIAL_RATE_TUNING_V2 * piece.kind.strength() as i32;
            if piece.kind == PieceKind::Sentinel {
                let sentinel_progress = opponent_goal_cost[piece.square] as i32;
                opponent_sentinel_progress = opponent_sentinel_progress.min(sentinel_progress);
            }
        }
    }
    if pos.score(player) == 0 && pos.score(player.opponent()) == 0 {
        if my_sentinel_progress != i32::MAX {
            score += SENTINEL_RATE_TUNING_V2 * (MAX_DISTANCE - my_sentinel_progress).max(0);
        }
        if opponent_sentinel_progress != i32::MAX {
            score -= SENTINEL_RATE_TUNING_V2 * (MAX_DISTANCE - opponent_sentinel_progress).max(0);
        }
    }
    score
}
