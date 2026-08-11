use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Stdin;

use rand::seq::IteratorRandom;

type Coord = (usize, usize);

enum TileState {
    Unmined(u8),
    Mined,
}
enum TileDisplay {
    Hidden,
    Revealed,
    Flagged,
}

struct Tile {
    state: TileState,
    display: TileDisplay,
}

struct Board {
    tiles: Vec<Tile>,
    size: usize,
}

enum GameStatus {
    Playing,
    Won,
    Lost,
}

struct GameState {
    board: Board,
    mines: usize,
    status: GameStatus,
}

fn scatter_mines(size: usize, mines: usize) -> HashSet<Coord> {
    let mut all: Vec<Coord> = (0..size)
        .map(|y| (0..size).map(move |x| (x, y)))
        .flatten()
        .collect();

    let mut rng = rand::rng();
    all.shuffle(&mut rng);



}

impl Board {
    fn new(size: usize, mines: usize) -> Board {
        Board()
    }
}

fn main() {
    println!("Hello, world!");
}
