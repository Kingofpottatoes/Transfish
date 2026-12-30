use crate::board::{NUM_SQUARE, SIZE, col_of, neighbors, offset, row_of, square};
use crate::pieces::PieceKind::{Explorer, Vanguard};
use crate::position::{Move, Position};
use std::{cmp::Reverse, collections::BinaryHeap};
///return the cost for the moov of the piece. Including the explorer special move.
pub fn reach_cost(pos: &Position, piece_i: u8) -> [u8; NUM_SQUARE] {
    let piece = pos
        .piece(piece_i as usize)
        .expect("there is no piece at the starting square");
    let move_lenght = piece.kind.movement();
    let start = piece.square;
    let mut costs = [u8::MAX; NUM_SQUARE];
    let board = pos.board();
    costs[start] = 0;
    let mut map = BinaryHeap::new();
    map.push(Reverse((0, start)));
    while let Some(Reverse((cost, square))) = map.pop() {
        if cost > costs[square] {
            continue;
        }
        for neighbor in neighbors(square) {
            if neighbor.is_none() {
                continue;
            }
            let neighbor = neighbor.unwrap();
            let new_cost = cost + board.step_cost(square, neighbor);
            if new_cost > move_lenght {
                continue;
            }
            let n_occupation = pos.piece_at(neighbor);
            match n_occupation {
                None => {
                    if new_cost < costs[neighbor] {
                        costs[neighbor] = new_cost;
                        map.push(Reverse((new_cost, neighbor)));
                    }
                }
                Some(other_piece) => {
                    if other_piece.owner == piece.owner {
                        continue;
                    } else if new_cost < costs[neighbor] {
                        costs[neighbor] = new_cost;
                    }
                    continue;
                }
            }
        }
    }
    if piece.kind == Explorer {
        let offsets: [(isize, isize); 8] = [
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
            (0, -2),
            (1, -1),
        ];
        for (dr, dc) in offsets {
            let end_step = offset(start, dr, dc);
            if end_step.is_none() {
                continue;
            }
            let end_step = end_step.unwrap();
            if costs[end_step] != u8::MAX {
                continue;
            }
            if pos
                .piece_at(end_step)
                .is_some_and(|p| p.owner == piece.owner)
            {
                continue;
            }
            costs[end_step] = piece.kind.movement()
        }
    }
    costs
}

pub fn generate_moves(pos: &Position) -> Vec<Move> {
    let mut moves = Vec::with_capacity(NUM_SQUARE);
    for (i, &piece) in pos.pieces().iter().enumerate() {
        let Some(piece) = piece else {
            continue;
        };
        if piece.owner != pos.side_to_move() {
            continue;
        }
        let costs = reach_cost(pos, i as u8);
        for (case, &cost) in costs.iter().enumerate() {
            if cost == u8::MAX {
                continue;
            }
            match pos.piece_at(case) {
                None => {
                    moves.push(Move::Step {
                        piece: i as u8,
                        to: case,
                    });
                }
                Some(piece_at_square) => {
                    if piece_at_square.owner != pos.side_to_move() {
                        let atk_strength = attack_strength(pos, piece.square, case, cost);
                        let def_strength = defense_strength(pos, case);
                        if atk_strength >= def_strength {
                            moves.push(Move::Step {
                                piece: i as u8,
                                to: case,
                            });
                        }
                    }
                }
            }
        }
        for col in 0..SIZE {
            let exit = square(pos.side_to_move().goal_row(), col);
            if costs[exit] < piece.kind.movement()
                && (pos.piece_at(exit).is_none() || exit == piece.square)
            {
                moves.push(Move::Finish { piece: i as u8 });
                break;
            }
        }
    }
    moves
}
pub fn generate_noisy_moves(pos:&Position)-> Vec<Move>{
    let mut moves=Vec::new();
    for (i,&piece) in pos.pieces().iter().enumerate(){
        let mut can_be_noisy=false;
        let Some(piece) = piece else {
            continue;
        };
        if piece.owner != pos.side_to_move() {
            continue;
        }
        let range=piece.kind.movement() as usize;
        let row=row_of(piece.square);
        let col=col_of(piece.square);
        for other in pos.pieces(){
            let Some(other) = other else {
                continue;
            };
            if other.owner==piece.owner{
                continue;
            }
            let distance=row_of(other.square).abs_diff(row)+col.abs_diff(col_of(other.square));
            if distance<=range{
                can_be_noisy=true;
                break;
            }
        }
        if row.abs_diff(pos.side_to_move().goal_row()) <= range{
            can_be_noisy=true;
        }
        if can_be_noisy==false{
            continue;
        }
        let costs = reach_cost(pos, i as u8);
        for (case, &cost) in costs.iter().enumerate() {
            if cost == u8::MAX {
                continue;
            }
            match pos.piece_at(case) {
                None => {
                    moves.push(Move::Step {
                        piece: i as u8,
                        to: case,
                    });
                }
                Some(piece_at_square) => {
                    if piece_at_square.owner != pos.side_to_move() {
                        let atk_strength = attack_strength(pos, piece.square, case, cost);
                        let def_strength = defense_strength(pos, case);
                        if atk_strength >= def_strength {
                            moves.push(Move::Step {
                                piece: i as u8,
                                to: case,
                            });
                        }
                    }
                }
            }
        }
        for col in 0..SIZE {
            let exit = square(pos.side_to_move().goal_row(), col);
            if costs[exit] < piece.kind.movement()
                && (pos.piece_at(exit).is_none() || exit == piece.square)
            {
                moves.push(Move::Finish { piece: i as u8 });
                break;
            }
        }
    }
    moves
}

pub fn defense_strength(pos: &Position, defender_square: usize) -> i8 {
    let piece = pos
        .piece_at(defender_square)
        .expect("the defender square doesnt have a piece");
    let mut def_strength = piece.kind.strength() as i8;
    let neighbors = neighbors(defender_square);
    for &neighbor in neighbors.iter().flatten() {
        let neighbor_piece = pos.piece_at(neighbor);
        if neighbor_piece.is_none()
            || neighbor_piece.is_some_and(|neighbor| piece.owner != neighbor.owner)
        {
            continue;
        }
        def_strength += 1;
    }
    def_strength
}
pub fn attack_strength(pos: &Position, atk_square: usize, def_square: usize, path_cost: u8) -> i8 {
    let piece = pos
        .piece_at(atk_square)
        .expect("the attacker square doesnt have a piece");
    let mut atk_strength = piece.kind.strength() as i8;
    let neighbors = neighbors(def_square);
    for &neighbor in neighbors.iter().flatten() {
        let neighbor_piece = pos.piece_at(neighbor);
        if neighbor_piece.is_none()
            || neighbor_piece.is_some_and(|neighbor| {
                piece.owner != neighbor.owner || neighbor.square == atk_square
            })
        {
            continue;
        }
        let neighbor_strenght = neighbor_piece.unwrap().kind.strength();
        atk_strength += neighbor_strenght as i8;
    }
    let atk_height = pos.board().height(atk_square);
    let def_height = pos.board().height(def_square);
    match atk_height.cmp(&def_height) {
        std::cmp::Ordering::Equal => atk_strength += 0,
        std::cmp::Ordering::Greater => atk_strength += 1,
        std::cmp::Ordering::Less => atk_strength -= 1,
    }
    if piece.kind == Vanguard && path_cost == piece.kind.movement() {
        atk_strength += 1;
    }
    atk_strength
}
