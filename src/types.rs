#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Coord {
    pub coord_x: i32,
    pub coord_y: i32,
}

impl Coord {
    pub fn new(row: i32, col: i32) -> Self {
        Coord {
            coord_x: col,
            coord_y: row,
        }
    }
    fn is_valid_coords(coord: &Coord, board_size: &i32) -> bool {
        coord.coord_x >= 0
            && coord.coord_x < *board_size
            && coord.coord_y >= 0
            && coord.coord_y < *board_size
    }
    pub fn neighbors(&self, board_size: &i32) -> impl Iterator<Item = Coord> {
        let directions = [
            Coord::new(-1, -1),
            Coord::new(-1, 0),
            Coord::new(-1, 1),
            Coord::new(0, -1),
            Coord::new(0, 1),
            Coord::new(1, -1),
            Coord::new(1, 0),
            Coord::new(1, 1),
        ];

        directions
            .into_iter()
            .map(|dir| *self + dir)
            .filter(|c| Coord::is_valid_coords(c, board_size))
    }
}

use std::collections::VecDeque;
use std::hash::Hash;
use std::ops::{Add, Sub};
use std::time::Instant;

impl Add for Coord {
    type Output = Coord;

    fn add(self, other: Coord) -> Coord {
        Coord {
            coord_x: self.coord_x + other.coord_x,
            coord_y: self.coord_y + other.coord_y,
        }
    }
}

impl Sub for Coord {
    type Output = Coord;

    fn sub(self, other: Coord) -> Coord {
        Coord {
            coord_x: self.coord_x - other.coord_x,
            coord_y: self.coord_y - other.coord_y,
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TileContent {
    Empty,
    Numbered(u8), // number of neighboring mines
    Mined,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum TileVisibility {
    Hidden,
    Revealed,
    Flagged,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Tile {
    pub content: TileContent,
    pub visibility: TileVisibility,
}

impl Tile {
    pub fn new(content: TileContent) -> Self {
        Tile {
            content,
            visibility: TileVisibility::Hidden,
        }
    }
    pub fn reveal(&mut self) {
        self.visibility = TileVisibility::Revealed;
    }
    pub fn toggle_flag(&mut self) {
        self.visibility = match self.visibility {
            TileVisibility::Hidden => TileVisibility::Flagged,
            TileVisibility::Flagged => TileVisibility::Hidden,
            TileVisibility::Revealed => TileVisibility::Revealed,
        }
    }
}

use im::{HashMap, HashSet};

use itertools::iproduct;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameBoard {
    pub board_size: i32,
    pub tiles: HashMap<Coord, Tile>,
}

impl GameBoard {
    fn random_coords(coords: &Vec<Coord>, count: usize) -> HashSet<Coord> {
        use rand::rng;
        use rand::seq::IteratorRandom;

        let mut rng = rng();

        coords
            .iter()
            .cloned()
            .choose_multiple(&mut rng, count)
            .into_iter()
            .collect()
    }

    fn get_tile_status(coord: &Coord, mines: &HashSet<Coord>, board_size: i32) -> TileContent {
        if mines.contains(coord) {
            return TileContent::Mined;
        }

        let neighbor_mines = coord
            .neighbors(&board_size)
            .filter(|neighbor| mines.contains(neighbor))
            .count() as u8;

        match neighbor_mines {
            0 => TileContent::Empty,
            n => TileContent::Numbered(n),
        }
    }

    pub fn new(board_size: i32, mine_count: usize) -> Self {
        let rows = 0..board_size;
        let cols = 0..board_size;

        let coords = iproduct!(rows, cols)
            .map(|(r, c)| Coord::new(r, c))
            .collect::<Vec<_>>();

        let mine_coords = Self::random_coords(&coords, mine_count);

        let tiles = coords
            .into_iter()
            .map(|coord| {
                let state = Self::get_tile_status(&coord, &mine_coords, board_size as i32);
                let tile = Tile::new(state);
                (coord, tile)
            })
            .collect::<HashMap<_, _>>();
        GameBoard { board_size, tiles }
    }

    pub fn get_tile(&self, coord: &Coord) -> Option<&Tile> {
        self.tiles.get(coord)
    }

    pub fn get_tile_mut(&mut self, coord: &Coord) -> Option<&mut Tile> {
        self.tiles.get_mut(coord)
    }
}

pub enum TileReveal {
    RevealSafe(Coord),
    RevealMines(Vec<Coord>),
}

pub enum GameStat {
    Ongoing(Instant), // time elapsed in seconds
    Won,
    Lost,
}
pub struct GameState {
    pub board: GameBoard,
    pub ongoing_state: GameStat,
}

impl GameState {
    pub fn new(board_size: i32, mine_count: usize, time: Instant) -> Self {
        GameState {
            board: GameBoard::new(board_size, mine_count),
            ongoing_state: GameStat::Ongoing(time),
        }
    }

    fn get_all_mines(&self) -> impl Iterator<Item = Coord> + '_ {
        self.board
            .tiles
            .iter()
            .filter_map(|(coord, tile)| match tile.content {
                TileContent::Mined => Some(coord),
                _ => None,
            })
            .cloned()
            .into_iter()
    }

    fn get_reveal_action(&self, coord: &Coord) -> Option<TileReveal> {
        if let Some(tile) = self.board.get_tile(coord) {
            match tile.content {
                TileContent::Mined => Some(TileReveal::RevealMines(self.get_all_mines().collect())),
                _ => Some(TileReveal::RevealSafe(*coord)),
            }
        } else {
            None
        }
    }

    fn handle_reveal_many(&self, coords: Vec<Coord>) -> GameBoard {
        let mut new_board = self.board.clone();
        for coord in coords {
            if let Some(tile) = new_board.get_tile_mut(&coord) {
                tile.reveal();
            }
        }
        new_board
    }

    fn cascade_reveal(coord: Coord, new_board: &mut GameBoard) {
        let mut visited = HashSet::new();
        let mut to_visit = VecDeque::from([coord]);

        while let Some(current_coord) = to_visit.pop_front() {
            if visited.contains(&current_coord) {
                continue;
            }
            visited.insert(current_coord);
            if let Some(tile) = new_board.get_tile_mut(&current_coord) {
                tile.reveal();
                if tile.content == TileContent::Empty {
                    to_visit.extend(
                        current_coord
                            .neighbors(&new_board.board_size)
                            .filter(|neighbor| !visited.contains(neighbor)),
                    );
                }
            }
        }
    }

    fn handle_reveal_safe(&self, coord: Coord) -> GameBoard {
        let mut new_board = self.board.clone();
        if let Some(tile) = new_board.get_tile_mut(&coord) {
            tile.reveal();
            if tile.content == TileContent::Empty {
                Self::cascade_reveal(coord, &mut new_board);
            }
        }
        new_board
    }

    pub fn reveal_tile(self, coord: &Coord) -> Self {
        match self.get_reveal_action(coord) {
            Some(TileReveal::RevealSafe(coord)) => Self {
                board: self.handle_reveal_safe(coord),
                ongoing_state: self.ongoing_state,
            },
            Some(TileReveal::RevealMines(coords)) => Self {
                board: self.handle_reveal_many(coords),
                ongoing_state: GameStat::Lost,
            },
            None => self,
        }
    }

    fn print_board(&self, remaining_mines: usize) {
        let elapsed_time = match self.ongoing_state {
            GameStat::Ongoing(start_time) => start_time.elapsed().as_secs(),
            _ => 0,
        };
        println!("Time Elapsed: {} seconds", elapsed_time);
        println!("Remaining Mines: {}", remaining_mines);
        print!("   ");
        for col in 0..self.board.board_size {
            print!("{:2} ", col);
        }
        println!();
        for row in 0..self.board.board_size {
            print!("{:2} ", row);
            for col in 0..self.board.board_size {
                let coord = Coord::new(row, col);
                if let Some(tile) = self.board.get_tile(&coord) {
                    let symbol = match tile.visibility {
                        TileVisibility::Hidden => "[?]",
                        TileVisibility::Flagged => "[F]",
                        TileVisibility::Revealed => match tile.content {
                            TileContent::Empty => "[ ]",
                            TileContent::Numbered(n) => match n {
                                1 => "[1]",
                                2 => "[2]",
                                3 => "[3]",
                                4 => "[4]",
                                5 => "[5]",
                                6 => "[6]",
                                7 => "[7]",
                                8 => "[8]",
                                _ => "[?]",
                            },
                            TileContent::Mined => "*",
                        },
                    };
                    print!(" {:2} ", symbol);
                } else {
                    print!(" ?? ");
                }
            }
            println!();
        }
    }

    fn new_state(self, coord: Coord) -> Self {
        let new_state = self.reveal_tile(&coord);
        let new_board = new_state.board;
        let all_tiles = new_board.board_size.pow(2) as usize;
        let revealed_tiles = new_board
            .tiles
            .iter()
            .filter(|(_, tile)| tile.visibility == TileVisibility::Revealed)
            .count();

        let mine_count = new_board
            .tiles
            .iter()
            .filter(|(_, tile)| tile.content == TileContent::Mined)
            .count();

        if revealed_tiles + mine_count == all_tiles {
            Self {
                board: new_board,
                ongoing_state: GameStat::Won,
            }
        } else {
            Self {
                board: new_board,
                ongoing_state: new_state.ongoing_state,
            }
        }
    }

    fn exec_move(self, coord: Coord) -> Self {
        let new_state = self.new_state(coord);
        new_state
    }

    pub fn run_game(mut self) {
        use std::io::{self, Write};

        let mine_count = self
            .board
            .tiles
            .iter()
            .filter(|(_, tile)| tile.content == TileContent::Mined)
            .count();

        loop {
            let remaining_mines = mine_count
                - self
                    .board
                    .tiles
                    .iter()
                    .filter(|(_, tile)| tile.visibility == TileVisibility::Flagged)
                    .count();

            self.print_board(remaining_mines);

            match self.ongoing_state {
                GameStat::Won => {
                    println!("Congratulations! You've won the game!");
                    break;
                }
                GameStat::Lost => {
                    println!("Game Over! You've hit a mine.");
                    break;
                }
                GameStat::Ongoing(_) => {
                    print!("Enter your move (row col): ");
                    io::stdout().flush().unwrap();

                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    let parts: Vec<&str> = input.trim().split_whitespace().collect();

                    if parts.len() != 2 {
                        println!("Invalid input. Please enter row and column.");
                        continue;
                    }

                    let row: i32 = match parts[0].parse() {
                        Ok(num) => num,
                        Err(_) => {
                            println!("Invalid row number.");
                            continue;
                        }
                    };

                    let col: i32 = match parts[1].parse() {
                        Ok(num) => num,
                        Err(_) => {
                            println!("Invalid column number.");
                            continue;
                        }
                    };

                    let coord = Coord::new(row, col);
                    if !Coord::is_valid_coords(&coord, &self.board.board_size) {
                        println!("Coordinates out of bounds. Try again.");
                        continue;
                    }

                    self = self.exec_move(coord);
                }
            }
        }
    }
}
