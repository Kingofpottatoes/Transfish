use rand::{RngExt, SeedableRng, rngs::StdRng};

use crate::board::{Board, SIZE, col_of, neighbors, row_of, square};

pub fn generate_rdm_height(seed: u64) -> Board {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut heights: [i32; SIZE * SIZE] = [0; SIZE * SIZE];
    for height in heights.iter_mut() {
        *height = rng.random_range(1..=2);
    }
    let n_top = rng.random_range(3..=6);
    for _ in 0..n_top {
        let center = rng.random_range(0..(SIZE * SIZE));
        let r = rng.random_range(1..=3);
        let delta = rng.random_range(-2..=3);
        for (i, height) in heights.iter_mut().enumerate() {
            let row = row_of(i);
            let col = col_of(i);
            let dr = row.abs_diff(row_of(center));
            let dc = col.abs_diff(col_of(center));
            if (dr * dr) + (dc * dc) <= r * r {
                *height += delta;
            }
        }
    }
    let mut lowered = 1;
    while lowered > 0 {
        lowered = 0;
        for i in 0..heights.len() {
            for n_i in neighbors(i).into_iter().flatten() {
                if heights[i] > heights[n_i] + 2 {
                    heights[i] -= 1;
                    lowered += 1;
                }
            }
        }
    }
    make_symmetric(&mut heights);
    let heights_u8 = heights.map(|v| v.max(0) as u8);
    Board::new(heights_u8)
}

pub fn make_symmetric(heights: &mut [i32; SIZE * SIZE]) {
    for r in 0..SIZE / 2 {
        for c in 0..SIZE {
            heights[square(r, c)] = heights[square(SIZE - 1 - r, c)];
        }
    }
}
