use traversal_core::{
    board::row_of,
    position::{Outcome, Position},
};

const SCORE_RATE: i32 = 200;
const DISTANCE_RATE: i32 = 10;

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
