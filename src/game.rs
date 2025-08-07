use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Empty,
    Naught,
    Cross,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct GameState {
    pub state: [[Tile; 3]; 3],
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum GameResult {
    Draw,
    PlayerWin(Tile),
    Continue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub row: usize,
    pub col: usize,
    pub tile: Tile,
}

impl Move {
    pub fn new(row: usize, col: usize, tile: Tile) -> Self {
        Move { row, col, tile }
    }
}

impl Display for GameState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.state {
            for tile in row {
                let symbol = match tile {
                    Tile::Empty => ".",
                    Tile::Naught => "O",
                    Tile::Cross => "X",
                };
                write!(f, "{} ", symbol)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            state: [[Tile::Empty; 3]; 3],
        }
    }

    pub fn result(&self) -> GameResult {
        if self.check_win(Tile::Naught) {
            return GameResult::PlayerWin(Tile::Naught);
        }
        if self.check_win(Tile::Cross) {
            return GameResult::PlayerWin(Tile::Cross);
        }
        if self.is_draw() {
            return GameResult::Draw;
        }
        GameResult::Continue
    }

    pub fn apply_move(&mut self, r#move: Move) -> Result<GameResult, String> {
        let row = r#move.row;
        let col = r#move.col;
        let tile = r#move.tile;

        if row >= 3 || col >= 3 {
            return Err("Invalid move: out of bounds".to_string());
        }
        if self.state[row][col] != Tile::Empty {
            return Err("Invalid move: tile already set".to_string());
        }

        self.state[row][col] = tile;

        if self.check_win(tile) {
            return Ok(GameResult::PlayerWin(tile));
        }

        if self.is_draw() {
            return Ok(GameResult::Draw);
        }

        Ok(GameResult::Continue)
    }

    fn check_win(&self, tile: Tile) -> bool {
        // Check rows, columns, and diagonals for a win
        for i in 0..3 {
            if (self.state[i][0] == tile && self.state[i][1] == tile && self.state[i][2] == tile)
                || (self.state[0][i] == tile
                    && self.state[1][i] == tile
                    && self.state[2][i] == tile)
            {
                return true;
            }
        }
        (self.state[0][0] == tile && self.state[1][1] == tile && self.state[2][2] == tile)
            || (self.state[0][2] == tile && self.state[1][1] == tile && self.state[2][0] == tile)
    }

    fn is_draw(&self) -> bool {
        self.state
            .iter()
            .all(|row| row.iter().all(|&tile| tile != Tile::Empty))
    }
}

pub trait Strategy {
    fn next_move(&mut self, game: &GameState) -> Move;
}

pub struct RandomStrategy {
    pub player_tile: Tile,
}

impl RandomStrategy {
    pub fn new(player_tile: Tile) -> Self {
        RandomStrategy { player_tile }
    }
}

impl Strategy for RandomStrategy {
    fn next_move(&mut self, game: &GameState) -> Move {
        loop {
            let row = rand::random_range(0..3);
            let col = rand::random_range(0..3);
            if game.state[row][col] == Tile::Empty {
                return Move::new(row, col, self.player_tile);
            }
        }
    }
}

pub struct StdinStrategy {
    player_tile: Tile,
}

impl StdinStrategy {
    pub fn new(player_tile: Tile) -> Self {
        StdinStrategy { player_tile }
    }
}

impl Strategy for StdinStrategy {
    fn next_move(&mut self, game: &GameState) -> Move {
        loop {
            println!("Current game state:\n{}", game);
            println!("Enter your move (row and column): ");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            let parts: Vec<&str> = input.trim().split_whitespace().collect();
            if parts.len() != 2 {
                println!("Invalid input. Please enter row and column.");
                continue;
            }
            if let (Ok(row), Ok(col)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) {
                if row < 3 && col < 3 && game.state[row][col] == Tile::Empty {
                    return Move::new(row, col, self.player_tile);
                } else {
                    println!("Invalid move. Try again.");
                }
            } else {
                println!("Invalid input. Please enter valid numbers.");
            }
        }
    }
}

pub enum PlayerTurn {
    Player1,
    Player2,
}

impl PlayerTurn {
    pub fn next_player(&mut self) {
        *self = match *self {
            PlayerTurn::Player1 => PlayerTurn::Player2,
            PlayerTurn::Player2 => PlayerTurn::Player1,
        };
    }
}

pub fn play<Strategy1: Strategy, Strategy2: Strategy>(
    player1: &mut Strategy1,
    player2: &mut Strategy2,
) -> Result<GameResult, String> {
    let mut game = GameState::new();
    let mut turn = PlayerTurn::Player2;

    loop {
        let next_move = match turn {
            PlayerTurn::Player1 => player1.next_move(&game),
            PlayerTurn::Player2 => player2.next_move(&game),
        };

        game.apply_move(next_move)?;
        match game.result() {
            GameResult::PlayerWin(winning_tile) => return Ok(GameResult::PlayerWin(winning_tile)),
            GameResult::Draw => return Ok(GameResult::Draw),
            GameResult::Continue => {}
        }

        turn.next_player();
    }
}
