use std::time::Instant;

use traversal_core::{
    board::Board,
    movegen::generate_moves,
    pieces::Player,
    position::{
        Outcome::{self, Win},
        Position,
    },
    terrain::generate_rdm_height,
};

use crate::bot::Bot;

#[derive(Clone, Copy, Debug)]
pub struct MatchResult {
    first_player_win: usize,
    win: usize,
    loss: usize,
    draw: usize,
}
impl MatchResult {
    pub fn new() -> MatchResult {
        MatchResult {
            first_player_win: 0,
            win: 0,
            loss: 0,
            draw: 0,
        }
    }
    pub fn update(&mut self, outcome: Outcome, player: Player) {
        if outcome == Outcome::Win(player) {
            self.win += 1;
        } else if outcome == Outcome::Win(player.opponent()) {
            self.loss += 1;
        } else {
            self.draw += 1;
        }
        if outcome == Win(Player::One) {
            self.first_player_win += 1;
        }
    }
    pub fn score(&self) -> f32 {
        (self.win as f32 + 0.5 * self.draw as f32) / (self.win + self.loss + self.draw) as f32
    }
}

impl Default for MatchResult {
    fn default() -> Self {
        Self::new()
    }
}

pub fn play_game(board: Board, bot1: &mut impl Bot, bot2: &mut impl Bot) -> Outcome {
    bot1.new_game();
    bot2.new_game();
    let start = Instant::now();
    let mut pos = Position::new(board);
    let mut i = 0;
    while pos.result().is_none() {
        let mv = if i % 2 == 0 {
            bot1.choose_move(&pos)
        } else {
            bot2.choose_move(&pos)
        };
        if mv.is_none() {
            if i % 2 == 0 {
                return Outcome::Win(Player::Two);
            } else {
                return Outcome::Win(Player::One);
            }
        }
        let mv = mv.unwrap();
        if !generate_moves(&pos).contains(&mv) {
            panic!("impossible move played {}", pos.move_to_str(mv))
        }
        pos.apply_move(mv);
        i += 1;
    }
    println!("{:?}", start.elapsed());
    pos.result().unwrap()
}

pub fn run_match(seed: u64, n_board: usize, bot1: &mut impl Bot, bot2: &mut impl Bot) -> f32 {
    let mut match_results = MatchResult::new();
    for i in 0..n_board {
        let board = generate_rdm_height(seed + i as u64);
        let outcome = play_game(board, bot1, bot2);
        match_results.update(outcome, Player::One);
        let outcome = play_game(board, bot2, bot1);
        match_results.update(outcome, Player::Two);
    }
    println!("{:?}", match_results);
    match_results.score()
}

pub fn count_move_differences(
    board: Board,
    bot1: &mut impl Bot,
    bot2: &mut impl Bot,
) -> (usize, usize) {
    bot1.new_game();
    bot2.new_game();
    let mut pos = Position::new(board);
    let mut diff = 0;
    let mut comparaison = 0;
    let mut i = 0;
    while pos.result().is_none() {
        let mv = if i % 2 == 0 {
            bot1.choose_move(&pos)
        } else {
            bot2.choose_move(&pos)
        };
        if i % 2 == 1 {
            let ref_mv = bot1.choose_move(&pos);
            comparaison += 1;
            if mv != ref_mv {
                diff += 1;
            }
        }
        if mv.is_none() {
            break;
        }
        let mv = mv.unwrap();
        if !generate_moves(&pos).contains(&mv) {
            panic!("impossible move played {}", pos.move_to_str(mv))
        }
        pos.apply_move(mv);
        i += 1;
    }
    (diff, comparaison)
}
