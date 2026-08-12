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

// Generate random coords from size x size board
fn random_coords(size: usize, mines: usize) -> Vec<Coord> {
    let mut rng = rand::rng();
    (0..size)
        .map(|y| (0..size).map(move |x| (x, y)))
        .flatten()
        .sample(&mut rng, mines)
}

impl Board {
    fn idx(&self, (x, y): Coord) -> Option<usize> {
        (x < self.size && y < self.size).then(|| y * self.size + x)
    }
}

fn main() {
    println!("Hello, world!");
}
