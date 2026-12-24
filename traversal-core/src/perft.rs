use crate::{movegen::generate_moves, position::Position};

pub fn perft(position: &Position, depth: usize) -> usize {
    if depth == 0 {
        return 1;
    }
    if position.result().is_some() {
        return 1;
    }
    let mut total = 0;
    for &mv in generate_moves(position).iter() {
        let mut pos = *position;
        pos.apply_move(mv);
        total += perft(&pos, depth - 1);
    }
    total
}
