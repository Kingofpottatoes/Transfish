use transfish::{
    bench::{count_move_differences, run_match}, eval::{evaluate, evaluatev2}, search::best_move,
};
use traversal_core::{position::Position, terrain::generate_rdm_height};

fn main() {
    let bot1 = |pos: &Position| best_move(pos, &|pos| evaluate(pos), 4);
    let bot2 = |pos: &Position| best_move(pos, &|pos| evaluatev2(pos), 4);
    let score = run_match(0, 50, bot1, bot2);
    let (diff,comp)=count_move_differences(generate_rdm_height(0), bot1, bot2);
    let ratio=diff as f32/comp as f32;
    println!("score:{score:?} move diff: {ratio}")
}
