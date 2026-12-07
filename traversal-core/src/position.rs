use crate::{board::{Board, NUM_SQUARE, SIZE, square}, pieces::{Piece, PieceKind, Player}};






#[derive(Clone, Copy, Debug)]
pub struct Position{
    board:Board,
    pieces:[Option<Piece>; 12],
    occupancy:[Option<u8>; NUM_SQUARE],
    side_to_move:Player,
    scores:[u8; 2],
    finished:u8,
    first_finished:Option<Piece>,
    move_count:u16,
}

impl Position{
    pub fn new(board:Board)->Position{
        let mut pieces=[None;12];
        let mut occupancy=[None;NUM_SQUARE];
        let piece_order=[PieceKind::Sentinel,PieceKind::Vanguard,PieceKind::Explorer,PieceKind::Explorer,PieceKind::Vanguard,PieceKind::Sentinel];
        for (i,&piece) in piece_order.iter().enumerate(){
            pieces[i]=Some(Piece{kind:piece,owner:Player::One,square:square(0,2+i)});
            pieces[6+i]=Some(Piece{kind:piece,owner:Player::Two,square:square(SIZE - 1,2+i)});
            occupancy[square(0, 2+i)]=Some(i as u8);
            occupancy[square(9, 2+i)]=Some(6+ i as u8);
        }
        Position { board, pieces, occupancy, side_to_move: Player::One, scores: [0,0], finished: 0, first_finished: None, move_count: 0 }
    }
    pub fn piece_at(&self,square:usize)->Option<Piece>{
        match self.occupancy[square] {
            Some(indice)=>self.pieces[indice as usize],
            None=>None
        }
    }
}

pub enum Move{
    Step,
    Finish
}