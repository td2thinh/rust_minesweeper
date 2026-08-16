use rand::seq::IteratorRandom;

type Coord = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq)]
enum TileState {
    Unmined(u8),
    Mined,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum TileDisplay {
    Hidden,
    Revealed,
    Flagged,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tile {
    state: TileState,
    display: TileDisplay,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Board {
    tiles: Vec<Tile>,
    size: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum GameStatus {
    Playing,
    Won,
    Lost,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct GameState {
    board: Board,
    mines: usize,
    status: GameStatus,
}

// Generate random coords from size x size board
fn random_coords(size: usize, mines: usize) -> Vec<Coord> {
    let mut rng = rand::rng();
    (0..size)
        .flat_map(|y| (0..size).map(move |x| (x, y)))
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
