use traversal_core::{
    board::{NB_PIECES, NUM_SQUARE},
    position::{Move, Position},
};

use crate::search::Searcher;

const MAX_PLY: usize = 64;
pub trait Bot {
    fn choose_move(&mut self, pos: &Position) -> Option<Move>;
    fn new_game(&mut self);
}

impl<E: Fn(&Position) -> i32> Bot for Searcher<E> {
    fn choose_move(&mut self, pos: &Position) -> Option<Move> {
        self.iterative_deepening(pos, self.depth())
    }
    fn new_game(&mut self) {
        self.tt.clear();
        self.killers = [[None; 2]; MAX_PLY];
        self.history = [[0; NUM_SQUARE]; NB_PIECES];
    }
}
