use transfish::{eval::evaluate, search::best_move};
use traversal_core::{board::Board, movegen::generate_moves, pieces::Player, position::Position};

fn main() {
    let heights = std::fs::read_to_string("boards/dunes.txt").unwrap();
    let board = Board::parse(&heights);
    let mut pos = Position::new(board);
    while pos.result().is_none() {
        println!("{pos}");
        println!("Player {:#?} turn to play", pos.side_to_move());
        let mv = best_move(&pos, &|pos| evaluate(pos), 5);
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
