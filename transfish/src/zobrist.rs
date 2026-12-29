use rand::{RngExt, SeedableRng, rngs::StdRng};
use traversal_core::{
    board::NUM_SQUARE,
    pieces::{PieceKind, Player},
    position::Position,
};

const MAX_SCORE: usize = 5;

pub struct Zobrist {
    keys: [u64; 3 * 2 * NUM_SQUARE],
    score_keys: [[u64; MAX_SCORE + 1]; 2],
    side_to_move: u64,
}

impl Zobrist {
    pub fn new(seed: u64) -> Zobrist {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut keys = [0; 3 * 2 * NUM_SQUARE];
        let mut score_keys = [[0; MAX_SCORE + 1]; 2];
        let side_to_move = rng.random();
        for key in keys.iter_mut() {
            *key = rng.random();
        }
        for score_key in score_keys.iter_mut() {
            for score in score_key.iter_mut() {
                *score = rng.random();
            }
        }
        Zobrist {
            keys,
            score_keys,
            side_to_move,
        }
    }
    pub fn index(kind: PieceKind, owner: Player, square: usize) -> usize {
        let k = match kind {
            PieceKind::Explorer => 0,
            PieceKind::Vanguard => 1,
            PieceKind::Sentinel => 2,
        };
        let p = match owner {
            Player::One => 0,
            Player::Two => 1,
        };
        (k * 2 + p) * NUM_SQUARE + square
    }
    pub fn hash(&self, pos: &Position) -> u64 {
        let mut hash = 0;
        for piece in pos.pieces() {
            if piece.is_none() {
                continue;
            }
            let piece = piece.unwrap();
            let i = Zobrist::index(piece.kind, piece.owner, piece.square);
            hash ^= self.keys[i]
        }
        for p in [Player::One, Player::Two] {
            let i = if p == Player::One { 0 } else { 1 };
            hash ^= self.score_keys[i][pos.score(p) as usize]
        }
        if pos.side_to_move() == Player::Two {
            hash ^= self.side_to_move
        }
        hash
    }
}
