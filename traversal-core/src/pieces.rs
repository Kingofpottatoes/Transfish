use crate::board::SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    One,
    Two,
}

impl Player {
    pub fn opponent(self) -> Player {
        match self {
            Player::One => Player::Two,
            Player::Two => Player::One,
        }
    }
    pub fn goal_row(self) -> usize {
        match self {
            Player::One => SIZE - 1,
            Player::Two => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceKind {
    Explorer,
    Vanguard,
    Sentinel,
}

impl PieceKind {
    pub fn movement(self) -> u8 {
        match self {
            PieceKind::Explorer => 5,
            PieceKind::Vanguard => 4,
            PieceKind::Sentinel => 3,
        }
    }
    pub fn strength(self) -> u8 {
        match self {
            PieceKind::Explorer => 1,
            PieceKind::Vanguard => 2,
            PieceKind::Sentinel => 3,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: PieceKind,
    pub owner: Player,
    pub square: usize,
}
