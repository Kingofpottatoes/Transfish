use traversal_core::position::{Move, Position};

use crate::search::Searcher;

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
    }
}
