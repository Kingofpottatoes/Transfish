use std::fmt::Display;

use crate::{
    board::{Board, NB_PIECES, NUM_SQUARE, SIZE, square},
    pieces::{
        Piece,
        PieceKind::{self, Sentinel},
        Player,
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win(Player),
    Draw,
}
#[derive(Clone, Copy, Debug)]
pub struct Position {
    board: Board,
    pieces: [Option<Piece>; NB_PIECES],
    occupancy: [Option<u8>; NUM_SQUARE],
    side_to_move: Player,
    scores: [u8; 2],
    finished: u8,
    first_finished: Option<Piece>,
    move_count: u16,
}

impl Position {
    pub fn new(board: Board) -> Position {
        let mut pieces = [None; 12];
        let mut occupancy = [None; NUM_SQUARE];
        let piece_order = [
            PieceKind::Sentinel,
            PieceKind::Vanguard,
            PieceKind::Explorer,
            PieceKind::Explorer,
            PieceKind::Vanguard,
            PieceKind::Sentinel,
        ];
        for (i, &piece) in piece_order.iter().enumerate() {
            pieces[i] = Some(Piece {
                kind: piece,
                owner: Player::One,
                square: square(0, 2 + i),
            });
            pieces[6 + i] = Some(Piece {
                kind: piece,
                owner: Player::Two,
                square: square(SIZE - 1, 2 + i),
            });
            occupancy[square(0, 2 + i)] = Some(i as u8);
            occupancy[square(SIZE - 1, 2 + i)] = Some(6 + i as u8);
        }
        Position {
            board,
            pieces,
            occupancy,
            side_to_move: Player::One,
            scores: [0, 0],
            finished: 0,
            first_finished: None,
            move_count: 0,
        }
    }
    pub fn empty(board: Board) -> Position {
        Position {
            board,
            pieces: [None; 12],
            occupancy: [None; NUM_SQUARE],
            side_to_move: Player::One,
            scores: [0, 0],
            finished: 0,
            first_finished: None,
            move_count: 0,
        }
    }
    pub fn place(&mut self, kind: PieceKind, owner: Player, square: usize) {
        assert!(self.occupancy[square].is_none(), "square is occupied");
        for (i, piece) in self.pieces.iter_mut().enumerate() {
            if piece.is_none() {
                *piece = Some(Piece {
                    kind,
                    owner,
                    square,
                });
                self.occupancy[square] = Some(i as u8);
                return;
            }
        }
        panic!("all piece are placed !")
    }
    pub fn piece_at(&self, square: usize) -> Option<Piece> {
        match self.occupancy[square] {
            Some(indice) => self.pieces[indice as usize],
            None => None,
        }
    }
    pub fn piece_index_at(&self, square: usize) -> Option<u8> {
        self.occupancy[square]
    }
    pub fn board(&self) -> &Board {
        &self.board
    }
    pub fn piece(&self, piece_i: usize) -> Option<Piece> {
        self.pieces[piece_i]
    }
    pub fn side_to_move(&self) -> Player {
        self.side_to_move
    }
    pub fn pieces(&self) -> [Option<Piece>; 12] {
        self.pieces
    }
    pub fn score(&self, player: Player) -> u8 {
        match player {
            Player::One => self.scores[0],
            Player::Two => self.scores[1],
        }
    }
    pub fn apply_move(&mut self, mv: Move) {
        match mv {
            Move::Step { piece, to } => {
                if let Some(enemy) = self.occupancy[to] {
                    self.pieces[enemy as usize] = None;
                }
                let moving_piece =
                    self.pieces[piece as usize].expect("a piece have a move whithout existing");
                self.occupancy[to] = Some(piece);
                self.occupancy[moving_piece.square] = None;
                if let Some(p) = self.pieces[piece as usize].as_mut() {
                    p.square = to;
                }
            }
            Move::Finish { piece } => {
                let moving_piece =
                    self.pieces[piece as usize].expect("a piece have a move whithout existing");
                self.occupancy[moving_piece.square] = None;
                self.pieces[piece as usize] = None;
                match moving_piece.owner {
                    Player::One => self.scores[0] += moving_piece.kind.strength(),
                    Player::Two => self.scores[1] += moving_piece.kind.strength(),
                }
                if self.first_finished.is_none() {
                    self.first_finished = Some(moving_piece);
                }
                self.finished += 1;
            }
        }
        self.side_to_move = self.side_to_move.opponent();
        self.move_count += 1
    }
    pub fn parse_move(&self, text: &str) -> Option<Move> {
        let mut txt = text.split_whitespace();
        let start = txt.next()?;
        let end = txt.next()?;
        let start_square = Board::parse_square(start)?;
        if end == "out" {
            return Some(Move::Finish {
                piece: self.piece_index_at(start_square)?,
            });
        }
        let end_square = Board::parse_square(end)?;
        Some(Move::Step {
            piece: self.piece_index_at(start_square)?,
            to: end_square,
        })
    }
    pub fn move_to_str(&self, mv: Move) -> String {
        match mv {
            Move::Step { piece, to } => {
                let piece = self.piece(piece as usize).expect("no piece to move");
                let piece_char = get_symbol(piece);
                let start = piece.square;
                let start_chr = Board::square_to_str(start);
                let end_str = Board::square_to_str(to);
                format!("{piece_char}{start_chr} -> {end_str}")
            }
            Move::Finish { piece } => {
                let piece = self.piece(piece as usize).expect("no piece to move");
                let piece_char = get_symbol(piece);
                let start = piece.square;
                let start_chr = Board::square_to_str(start);
                format!("{piece_char}{start_chr} -> out")
            }
        }
    }
    pub fn result(&self) -> Option<Outcome> {
        if let Some(piece) = self.first_finished
            && piece.kind == Sentinel
        {
            return Some(Outcome::Win(piece.owner));
        }
        if self.finished >= 2 {
            if self.scores[0] > self.scores[1] {
                return Some(Outcome::Win(Player::One));
            }
            if self.scores[0] == self.scores[1] {
                return Some(Outcome::Draw);
            }
            if self.scores[0] < self.scores[1] {
                return Some(Outcome::Win(Player::Two));
            }
        }
        if self.move_count >= 200 {
            if self.scores[0] > self.scores[1] {
                return Some(Outcome::Win(Player::One));
            }
            if self.scores[0] == self.scores[1] {
                return Some(Outcome::Draw);
            }
            if self.scores[0] < self.scores[1] {
                return Some(Outcome::Win(Player::Two));
            } else {
                return Some(Outcome::Draw);
            }
        }
        None
    }
}

pub fn get_symbol(piece: Piece) -> char {
    let c = match piece.kind {
        PieceKind::Explorer => 'E',
        PieceKind::Vanguard => 'V',
        PieceKind::Sentinel => 'S',
    };
    match piece.owner {
        Player::One => c.to_ascii_uppercase(),
        Player::Two => c.to_ascii_lowercase(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Step { piece: u8, to: usize },
    Finish { piece: u8 },
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in (0..SIZE).rev() {
            write!(f, "{i} | ")?;
            for j in 0..SIZE {
                let piece_c = match self.piece_at(square(i, j)) {
                    Some(piece) => get_symbol(piece),
                    None => '.',
                };
                write!(f, "{}{} ", self.board.height(square(i, j)), piece_c)?;
            }
            writeln!(f)?;
        }
        write!(f, "--|-")?;
        for _ in 0..SIZE {
            write!(f, "---")?;
        }
        writeln!(f)?;
        write!(f, "  |")?;
        for j in 0..SIZE {
            let col_letter = (b'a' + j as u8) as char;
            write!(f, " {col_letter} ")?;
        }
        writeln!(f)?;
        Ok(())
    }
}
