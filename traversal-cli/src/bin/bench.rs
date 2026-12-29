use std::time::Instant;

use transfish::{
    bench::{count_move_differences, run_match},
    eval::{evaluatev2, evaluatev3},
    search::best_move,
    tt::TranspositionTable,
    zobrist::Zobrist,
};
use traversal_core::{position::Position, terrain::generate_rdm_height};

fn main() {
    let start = Instant::now();
    let zobrist = Zobrist::new(0);
    let bot1 = |pos: &Position| {
        let mut tt = TranspositionTable::new(1 << 16);
        best_move(pos, &evaluatev2, 4, &mut tt, &zobrist)
    };
    let bot2 = |pos: &Position| {
        let mut tt = TranspositionTable::new(1 << 16);
        best_move(pos, &evaluatev3, 4, &mut tt, &zobrist)
    };
    let score = run_match(0, 200, bot1, bot2);
    let (mut diff, mut comp) = (0, 0);
    for i in 0..10 {
        let (diffi, compi) = count_move_differences(generate_rdm_height(i), bot1, bot2);
        diff += diffi;
        comp += compi;
    }
    let ratio = diff as f32 / comp as f32;
    println!(
        "score:{score:?} move diff: {ratio} comp :{comp}, time:{:?}",
        start.elapsed()
    )
}
