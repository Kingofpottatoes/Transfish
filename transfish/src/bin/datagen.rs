use std::{
    collections::HashSet,
    fs::File,
    io::{BufWriter, Write},
    time::Duration,
};

use rand::{RngExt, SeedableRng, rngs::StdRng};
use transfish::{
    bot::Bot,
    eval::{evaluatev4, featurev4},
    search::Searcher,
    zobrist::Zobrist,
};
use traversal_core::{
    movegen::{generate_moves, generate_noisy_moves}, position::{Outcome, Position}, terrain::generate_rdm_height,
};

fn main() {
    let mut writer = BufWriter::new(File::create("data/v3.csv").expect("cannot create data file"));
    let mut rng = StdRng::seed_from_u64(0);
    let mut searcher = Searcher::new(
        evaluatev4,
        1 << 20,
        7,
        true,
        true,
        Duration::from_millis(50),
    );
    let zobrist = Zobrist::new(0);
    for i in 0..1000 {
        let mut vu = HashSet::new();
        searcher.new_game();
        let board = generate_rdm_height(i);
        let mut pos = Position::new(board);
        let opening = rng.random_range(4..=8);
        for _ in 0..opening {
            if pos.result().is_some() {
                break;
            }
            let moves = generate_moves(&pos);
            if moves.is_empty() {
                break;
            }
            let mv = rng.random_range(0..moves.len());
            pos.apply_move(moves[mv]);
        }
        if pos.result().is_some() {
            continue;
        }
        let mut pos_scores = Vec::new();
        let outcome = loop {
            if let Some(result) = pos.result() {
                break result;
            }
            let hash = zobrist.hash(&pos);
            if !(vu.contains(&hash)) && generate_noisy_moves(&pos).is_empty() {
                vu.insert(hash);
                pos_scores.push((featurev4(&pos), pos.side_to_move()));
            }
            match searcher.choose_move(&pos) {
                Some(mv) => pos.apply_move(mv),
                None => break Outcome::Win(pos.side_to_move().opponent()),
            }
        };
        for (features, player) in &pos_scores {
            let result = match outcome {
                Outcome::Win(p) if p == *player => 1.0,
                Outcome::Win(_) => 0.0,
                Outcome::Draw => 0.5,
            };
            writeln!(
                writer,
                "{},{},{},{},{}",
                features[0], features[1], features[2], features[3], result
            )
            .unwrap();
        }
    }
    writer.flush().unwrap();
}
