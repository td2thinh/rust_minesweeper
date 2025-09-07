mod types;

fn main() {
    types::GameState::new(5, 1, std::time::Instant::now()).run_game();
}
