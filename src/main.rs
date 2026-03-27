//! ABOUTME: Entry point for the Space Invaders TUI game.
//! ABOUTME: Initializes the terminal, runs the app, and restores terminal state on exit.

mod app;
mod difficulty;
mod entities;
mod game;
mod input;
mod render;
mod scores;
mod sprites;

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = app::App::new();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}
