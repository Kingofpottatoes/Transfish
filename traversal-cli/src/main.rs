use traversal_core::{
    board::{Board}, movegen::generate_moves, position::Position,
};

fn main() {
    let heights = std::fs::read_to_string("boards/flat.txt").unwrap();
    let board = Board::parse(&heights);
    let mut pos = Position::new(board);
    while pos.result().is_none() {
        println!("{pos}");
        println!("Player {:#?} turn to play", pos.side_to_move());
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("faile to read the mv");
        let mv = input.trim();
        let mv=pos.parse_move(mv);
        if mv.is_none() {
            println!("unparsable move, mistyped ?");
        }
        let mv=mv.unwrap();
        if !generate_moves(&pos).contains(&mv){
            println!("IMPOSSIBLE MOVE");
            continue;
        }
        pos.apply_move(mv);
    }
    let winner=pos.result().unwrap();
    println!("{:?}",winner);
}
