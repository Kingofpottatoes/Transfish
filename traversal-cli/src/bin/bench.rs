use transfish::{
    bench::{count_move_differences, run_match}, eval::{evaluatev3, evaluatev2}, search::best_move,
};
use traversal_core::{position::Position, terrain::generate_rdm_height};

fn main() {
    let bot1 = |pos: &Position| best_move(pos, &|pos| evaluatev2(pos), 5);
    let bot2 = |pos: &Position| best_move(pos, &|pos| evaluatev3(pos), 4);
    let score = run_match(0, 25, bot1, bot2);
    let (mut diff,mut comp)=(0,0);
    for i in 0..10{
        let (diffi,compi)=count_move_differences(generate_rdm_height(i), bot1, bot2);
        diff+=diffi;
        comp+=compi;
    }
    let ratio=diff as f32/comp as f32;
    println!("score:{score:?} move diff: {ratio} comp :{comp}")
}
