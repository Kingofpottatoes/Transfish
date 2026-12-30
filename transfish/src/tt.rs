use traversal_core::position::Move;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}
#[derive(Clone, Copy, Debug)]
pub struct TTEntry {
    pub key: u64,
    pub depth: usize,
    pub score: i32,
    pub bound: Bound,
    pub best_move: Option<Move>,
}
pub struct TranspositionTable {
    entries: Vec<Option<TTEntry>>,
}
impl TranspositionTable {
    pub fn new(size: usize) -> TranspositionTable {
        assert!(size.is_power_of_two(), "size should be a power of 2");
        let entries = vec![None; size];
        TranspositionTable { entries }
    }
    fn index(&self, hash: u64) -> usize {
        hash as usize & (self.entries.len() - 1)
    }
    pub fn probe(&self, hash: u64) -> Option<TTEntry> {
        let entry = self.entries[self.index(hash)];
        if entry.is_some() && entry.unwrap().key == hash {
            return entry;
        }
        None
    }
    pub fn store(&mut self, entry: TTEntry) {
        let i = self.index(entry.key);
        self.entries[i] = Some(entry);
    }
    pub fn clear(&mut self) {
        self.entries.fill(None)
    }
}
