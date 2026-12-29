use transfish::{eval::evaluatev2, search::best_move, tt::TranspositionTable, zobrist::Zobrist};
use traversal_core::{board::Board, movegen::generate_moves, pieces::Player, position::Position};

fn main() {
    let heights = std::fs::read_to_string("boards/dunes.txt").unwrap();
    let board = Board::parse(&heights);
    let mut pos = Position::new(board);
    let zobrist = Zobrist::new(0);
    let bot1 = |pos: &Position| {
        let mut tt = TranspositionTable::new(1 << 16);
        best_move(pos, &evaluatev2, 4, &mut tt, &zobrist)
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
