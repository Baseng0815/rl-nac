mod game;
use core::num;
use std::collections::HashMap;

use game::{GameResult, GameState, RandomStrategy, Tile, play};
use rand::seq::IndexedRandom;

use crate::game::{Move, StdinStrategy, Strategy};

struct ReinforcementLearningStrategy {
    state_value_estimations: HashMap<GameState, f64>,
    prev_state: GameState,
    p_exploration: f64,
    step_size: f64,
    
    player_tile: Tile,
}

impl ReinforcementLearningStrategy {
    pub fn new(player_tile: Tile, p_exploration: f64, step_size: f64) -> Self {
        ReinforcementLearningStrategy {
            state_value_estimations: Default::default(),
            prev_state: GameState::new(),
            p_exploration,
            step_size,
            player_tile,
        }
    }

    pub fn set_parameters(&mut self, p_exploration: f64, step_size: f64) {
        self.p_exploration = p_exploration;
        self.step_size = step_size;
    }

    fn get_estimation(&self, game: &GameState) -> f64 {
        match game.result() {
            GameResult::PlayerWin(tile) => {
                if tile == self.player_tile {
                    1.0 // Win for the player
                } else {
                    0.0 // Loss for the player
                }
            }
            GameResult::Draw => 0.0, // Draw
            GameResult::Continue => {
                self.state_value_estimations
                    .get(game)
                    .copied()
                    .unwrap_or(0.5) // Default to 0.5 if not estimated
            }
        }
    }

    fn explore(&self, game: &GameState) -> Move {
        let mut valid_moves = vec![];
        for row in 0..3 {
            for col in 0..3 {
                if game.state[row][col] == Tile::Empty {
                    valid_moves.push((row, col));
                }
            }
        }
        valid_moves.choose(&mut rand::rng())
            .map(|&(row, col)| Move::new(row, col, self.player_tile))
            .expect("No valid moves available")
    }

    fn exploit(&self, game: &GameState) -> Move {
        let mut best_move = None;
        let mut best_value = f64::NEG_INFINITY;

        for row in 0..3 {
            for col in 0..3 {
                if game.state[row][col] == Tile::Empty {
                    let mut next_game = game.clone();
                    next_game.apply_move(Move::new(row, col, self.player_tile)).unwrap();
                    let value = self.get_estimation(&next_game);
                    if value > best_value {
                        best_value = value;
                        best_move = Some((row, col));
                    }
                }
            }
        }

        match best_move {
            Some((row, col)) => Move::new(row, col, self.player_tile),
            None => panic!("No valid moves available"),
        }
    }
}

impl Strategy for ReinforcementLearningStrategy {
    fn next_move(&mut self, game: &GameState) -> Move {
        if rand::random::<f64>() < self.p_exploration {
            // Explore: choose a random valid move
            let exploration_move = self.explore(game);

            let mut new_state = game.clone();
            new_state.apply_move(exploration_move.clone()).unwrap();

            self.prev_state = new_state;
            exploration_move
        } else {
            // Exploit: choose the best move based on current estimations
            let greedy_move = self.exploit(game);

            // Update the estimation for the previous state
            
            let mut new_state = game.clone();
            new_state.apply_move(greedy_move.clone()).unwrap();

            let new_estimation = self.get_estimation(&new_state);
            let prev_estimation = self.get_estimation(&self.prev_state);

            let delta = new_estimation - prev_estimation;
            let new_estimation = prev_estimation + self.step_size * delta;

            // println!("Updating estimation for {}: {} -> {}", self.prev_state, prev_estimation, new_estimation);

            self.state_value_estimations.insert(self.prev_state.clone(), new_estimation);

            self.prev_state = new_state;
            greedy_move
        }
    }
}

fn index_frac_lerp(arr: &[f64], index: f64) -> f64 {
    let lower_index = index.floor() as usize;
    let upper_index = index.ceil() as usize;

    if lower_index >= arr.len() {
        return *arr.last().unwrap();
    }
    if upper_index >= arr.len() {
        return *arr.last().unwrap();
    }

    let lower_value = arr[lower_index];
    let upper_value = arr[upper_index];

    lower_value + (upper_value - lower_value) * (index - lower_index as f64)
}

fn winrate(p_exploration: &[f64], step_size: &[f64]) -> Result<(f64, ReinforcementLearningStrategy), String> {
    let mut player1 = RandomStrategy::new(Tile::Naught);
    let mut player2 = ReinforcementLearningStrategy::new(Tile::Cross, p_exploration[0], step_size[0]);

    let num_train_games = 100_000;
    let num_eval_games = 1_000;

    // train
    println!("Training Reinforcement Learning Strategy...");
    for i in 0..num_train_games {
        let ratio = i as f64 / num_train_games as f64;
        let index_p_exploration = p_exploration.len() as f64 * ratio;
        let index_step_size = step_size.len() as f64 * ratio;

        let p_exploration = index_frac_lerp(p_exploration, index_p_exploration);
        let step_size = index_frac_lerp(step_size, index_step_size);

        player2.set_parameters(p_exploration, step_size);

        play(&mut player1, &mut player2)?;
    }
    
    // evaluate
    println!("Evaluating Reinforcement Learning Strategy...");

    player2.set_parameters(0.0, 0.0);

    let mut wins_player1 = 0;
    let mut wins_player2 = 0;
    let mut draws = 0;

    for _ in 0..num_eval_games {
        let mut game = GameState::new();
        match play(&mut player1, &mut player2)? {
            GameResult::PlayerWin(tile) => {
                if tile == Tile::Naught {
                    wins_player1 += 1;
                } else {
                    wins_player2 += 1;
                }
            }
            GameResult::Draw => draws += 1,
            GameResult::Continue => return Err("Game did not finish properly".to_string()),
        }
    }

    Ok((wins_player2 as f64 / num_eval_games as f64, player2))
}

fn main() -> Result<(), String> {
    let (winrate, mut player2) = winrate(&[1.0, 0.99, 0.95], &[1.0, 0.3, 0.01])?;
    println!("Winrate of Reinforcement Learning Strategy: {:.2}%", winrate * 100.0);

    let mut player1 = StdinStrategy::new(Tile::Naught);

    play(&mut player1, &mut player2)?;

    Ok(())
}
