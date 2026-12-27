use transfish::{bench::run_match, search::best_move};
use traversal_core::position::Position;





fn main(){
    let bot1=|pos: &Position| best_move(pos,5);
    let bot2=|pos: &Position| best_move(pos,3);
    let score=run_match(0, 5, bot1, bot2);
    println!("score:{score:?}")
}