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
