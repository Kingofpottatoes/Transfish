use transfish::{
    bench::run_match,
    eval::{evaluate, evaluatev2},
    search::best_move,
};
use traversal_core::position::Position;

fn main() {
    let bot1 = |pos: &Position| best_move(pos, &|pos| evaluate(pos), 4);
    let bot2 = |pos: &Position| best_move(pos, &|pos| evaluatev2(pos), 4);
    let score = run_match(0, 100, bot1, bot2);
    println!("score:{score:?}")
}
