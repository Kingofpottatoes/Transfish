use std::time::{Duration, Instant};

use transfish::{
    bench::{count_move_differences, run_match}, eval::{evaluatev3, evaluatev4, evaluatev5}, search::Searcher,
};
use traversal_core::terrain::generate_rdm_height;

fn main() {
    let start = Instant::now();
    let mut v2 = Searcher::new(
        &evaluatev4,
        1 << 20,
        7,
        true,
        true,
        Duration::from_millis(200),
    );
    let mut v3 = Searcher::new(
        &evaluatev5,
        1 << 20,
        7,
        true,
        true,
        Duration::from_millis(200),
    );
    let score = run_match(0, 50, &mut v2, &mut v3);
    println!(
        "average_depths : {},{}",
        v2.average_depth(),
        v3.average_depth()
    );
    let (mut diff, mut comp) = (0, 0);
    for i in 0..10 {
        let (diffi, compi) = count_move_differences(generate_rdm_height(i), &mut v2, &mut v3);
        diff += diffi;
        comp += compi;
    }
    let ratio = diff as f32 / comp as f32;
    println!(
        "score:{score:?} move diff: {ratio} comp :{comp}, time:{:?}",
        start.elapsed()
    )
}
