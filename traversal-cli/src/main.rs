use std::time::Duration;

use transfish::{bot::Bot, eval::evaluatev2, search::Searcher};
use traversal_core::{board::Board, movegen::generate_moves, pieces::Player, position::Position};

fn main() {
    let heights = std::fs::read_to_string("boards/dunes.txt").unwrap();
    let board = Board::parse(&heights);
    let mut pos = Position::new(board);
    let bot1 = |pos: &Position| {
        let mut searcher1 = Searcher::new(
            &evaluatev2,
            1 << 16,
            4,
            false,
            false,
            Duration::from_millis(200),
        );
        searcher1.choose_move(pos)
    };
    while pos.result().is_none() {
        println!("{pos}");
        println!("Player {:#?} turn to play", pos.side_to_move());
        let mv = bot1(&pos);
        if mv.is_none() {
            println!("unparsable move, mistyped ?");
        }
        let mv = mv.unwrap();
        if !generate_moves(&pos).contains(&mv) {
            println!("IMPOSSIBLE MOVE");
            continue;
        }
        println!("{}", pos.move_to_str(mv));
        pos.apply_move(mv);
    }
    let winner = pos.result().unwrap();
    println!("{:?}", winner);
    println!(
        "p1:{}, p2:{}",
        pos.score(Player::One),
        pos.score(Player::Two)
    );
}
