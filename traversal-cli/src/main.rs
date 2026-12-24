use traversal_core::{
    board::{Board, NUM_SQUARE},
    perft::perft,
    position::Position,
};

fn main() {
    let heights = [0u8; NUM_SQUARE];
    let board = Board::new(heights);
    let pos = Position::new(board);
    println!("{pos}");
    for i in 0..5 {
        println!("moves:{}", perft(&pos, i))
    }
}
