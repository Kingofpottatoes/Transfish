use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{position::Position};
const BLOCK_PENALTY:u16 = 2;
pub const SIZE: usize = 10;
pub const NUM_SQUARE: usize = SIZE * SIZE;

pub fn square(row: usize, col: usize) -> usize {
    row * SIZE + col
}
pub fn row_of(square: usize) -> usize {
    square / SIZE
}
pub fn col_of(square: usize) -> usize {
    //DUTY .... ok that wasnt funny.
    square % SIZE
}
pub fn neighbors(square: usize) -> [Option<usize>; 4] {
    [
        //top square
        if row_of(square) < SIZE - 1 {
            Some(square + SIZE)
        } else {
            None
        },
        //bottom square
        if row_of(square) > 0 {
            Some(square - SIZE)
        } else {
            None
        },
        //left square
        if col_of(square) != 0 {
            Some(square - 1)
        } else {
            None
        },
        //right square
        if col_of(square) != SIZE - 1 {
            Some(square + 1)
        } else {
            None
        },
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct Board {
    heights: [u8; NUM_SQUARE],
}

impl Board {
    pub fn new(heights: [u8; NUM_SQUARE]) -> Board {
        for square in 0..NUM_SQUARE {
            for &neighbor in neighbors(square).iter().flatten() {
                assert!(
                    heights[square].abs_diff(heights[neighbor]) <= 2,
                    "Board new: terrain height isnt valid {square} and {neighbor}"
                );
            }
        }

        Board { heights }
    }
    pub fn height(&self, square: usize) -> u8 {
        self.heights[square]
    }
    ///return the movement difference between 2 adjacent square
    /// doest verify if the two square are neighbors
    pub fn step_cost(&self, start: usize, end: usize) -> u8 {
        self.heights[start].abs_diff(self.heights[end]) + 1
    }
    ///no height constraint
    pub fn parse(txt: &str) -> Board {
        let lines = txt
            .lines()
            .filter(|&line| !line.trim().is_empty())
            .collect::<Vec<&str>>();
        assert_eq!(
            lines.len(),
            SIZE,
            "wrong format, your board should have {SIZE} lines"
        );
        let mut heights = [0u8; NUM_SQUARE];
        for (i, &line) in lines.iter().enumerate() {
            let line_heights = line
                .split_whitespace()
                .map(|c| c.parse::<u8>().expect("unparsable height"))
                .collect::<Vec<u8>>();
            assert_eq!(
                line_heights.len(),
                SIZE,
                "wrong format, your board should have {SIZE} columns"
            );
            for (j, &h) in line_heights.iter().enumerate() {
                heights[square(SIZE - 1 - i, j)] = h;
            }
        }
        Board { heights }
    }
    pub fn square_to_str(square: usize) -> String {
        let column = col_of(square);
        let row = row_of(square);
        let column_letter = (b'a' + column as u8) as char;
        format!("{column_letter}{row}")
    }
    pub fn parse_square(text: &str) -> Option<usize> {
        if text.len() != 2 {
            return None;
        }
        let mut chars = text.chars();
        let col_char = chars.next().unwrap();
        let row_char = chars.next().unwrap();
        if !('a'..='j').contains(&col_char) {
            return None;
        }
        let col = col_char as u8 - b'a';
        Some(square(row_char.to_digit(10)? as usize, col as usize))
    }
}
pub fn offset(case: usize, dr: isize, dc: isize) -> Option<usize> {
    let row = row_of(case);
    let col = col_of(case);
    let new_row = row as isize + dr;
    let new_col = col as isize + dc;
    if new_col < 0 || new_col >= SIZE as isize || new_row < 0 || new_row >= SIZE as isize {
        return None;
    }
    Some(square(new_row as usize, new_col as usize))
}

pub fn goal_distance(pos:&Position,goal_row:usize)-> [u16; NUM_SQUARE]{
    let mut costs = [u16::MAX; NUM_SQUARE];
    let board=pos.board();
    let mut map=BinaryHeap::new();
    for i in 0..SIZE{
        let out=square(goal_row, i);
        map.push(Reverse((0,out)));
        costs[out]=0;
    }
    while let Some(Reverse((cost,square)))=map.pop() {
        if cost > costs[square] { continue; }
        let occupation = pos.piece_at(square);
        let occupation_cost=match occupation {
            None => {
                0
            }
            Some(_) => {
                BLOCK_PENALTY
            }
        };
        for neighbor in neighbors(square) {
            if neighbor.is_none() {
                continue;
            }
            let neighbor = neighbor.unwrap();
            let new_cost = cost+occupation_cost + board.step_cost(square, neighbor) as u16;
            if new_cost<costs[neighbor]{
                costs[neighbor]=new_cost;
                map.push(Reverse((new_cost,neighbor)));
            }

        }
    }
    costs
}