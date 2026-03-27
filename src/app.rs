//! ABOUTME: Application state machine — orchestrates menu, gameplay, pause, and game over states.
//! ABOUTME: Dispatches input and rendering to the appropriate handler for the current state.

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::Frame;
use std::time::{Duration, Instant};

use crate::game::Game;
use crate::input::{self, Action};
use crate::render;
use crate::scores::{HighScores, ScoreEntry};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppState {
    Menu { selected: usize },
    Playing,
    Paused,
    GameOver {
        score: u32,
        wave: u32,
        is_high_score: bool,
        initials: String,
    },
}

pub struct App {
    pub state: AppState,
    pub game: Option<Game>,
    pub high_scores: HighScores,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::Menu { selected: 0 },
            game: None,
            high_scores: HighScores::load(),
            should_quit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
        let tick_rate = Duration::from_millis(33); // ~30 FPS
        let mut last_tick = Instant::now();

        while !self.should_quit {
            terminal.draw(|f| self.render(f))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        if let Some(action) = input::map_key(key) {
                            self.handle_action(action);
                        } else if let AppState::GameOver {
                            is_high_score: true,
                            ref mut initials,
                            ..
                        } = self.state
                        {
                            // Direct character input for initials
                            if let crossterm::event::KeyCode::Char(c) = key.code {
                                if initials.len() < 3 && c.is_ascii_alphanumeric() {
                                    initials.push(c.to_ascii_uppercase());
                                }
                            }
                        }
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                self.tick();
                last_tick = Instant::now();
            }
        }

        Ok(())
    }

    fn handle_action(&mut self, action: Action) {
        match &mut self.state {
            AppState::Menu { selected } => match action {
                Action::NavUp => *selected = selected.saturating_sub(1),
                Action::NavDown => *selected = (*selected + 1).min(1),
                Action::Confirm => match selected {
                    0 => self.start_game(),
                    _ => self.should_quit = true,
                },
                Action::Quit => self.should_quit = true,
                _ => {}
            },
            AppState::Playing => match action {
                Action::Quit => self.should_quit = true,
                Action::Pause => self.state = AppState::Paused,
                _ => {
                    if let Some(game) = &mut self.game {
                        game.handle_action(action);
                    }
                }
            },
            AppState::Paused => match action {
                Action::Pause | Action::Confirm => self.state = AppState::Playing,
                Action::Quit => self.should_quit = true,
                _ => {}
            },
            AppState::GameOver {
                score,
                wave,
                is_high_score,
                initials,
            } => match action {
                Action::Confirm => {
                    if *is_high_score && initials.len() >= 1 {
                        let entry = ScoreEntry {
                            name: format!("{:_<3}", initials),
                            score: *score,
                            wave: *wave,
                            date: chrono_free_date(),
                        };
                        self.high_scores.insert(entry);
                        self.high_scores.save();
                        self.state = AppState::Menu { selected: 0 };
                    } else if !*is_high_score {
                        self.state = AppState::Menu { selected: 0 };
                    }
                }
                Action::Quit => self.should_quit = true,
                _ => {}
            },
        }
    }

    fn start_game(&mut self) {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        self.game = Some(Game::new(w, h));
        self.state = AppState::Playing;
    }

    fn tick(&mut self) {
        if self.state == AppState::Playing {
            if let Some(game) = &mut self.game {
                game.tick();
                if game.game_over {
                    let is_high_score = self.high_scores.qualifies(game.score);
                    self.state = AppState::GameOver {
                        score: game.score,
                        wave: game.wave,
                        is_high_score,
                        initials: String::new(),
                    };
                }
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();

        // Resize game field if needed
        if let Some(game) = &self.game {
            if game.field_width != area.width || game.field_height != area.height {
                // We can't mutate here, but the game will adapt
            }
        }

        match &self.state {
            AppState::Menu { selected } => {
                frame.render_widget(
                    render::MenuWidget {
                        high_scores: &self.high_scores,
                        selected: *selected,
                    },
                    area,
                );
            }
            AppState::Playing => {
                if let Some(game) = &self.game {
                    frame.render_widget(render::GameWidget { game }, area);
                }
            }
            AppState::Paused => {
                if let Some(game) = &self.game {
                    frame.render_widget(render::GameWidget { game }, area);
                }
                frame.render_widget(render::PauseOverlay, area);
            }
            AppState::GameOver {
                score,
                wave,
                is_high_score,
                initials,
            } => {
                frame.render_widget(
                    render::GameOverWidget {
                        score: *score,
                        wave: *wave,
                        is_high_score: *is_high_score,
                        initials: initials.clone(),
                        cursor_pos: initials.len(),
                    },
                    area,
                );
            }
        }
    }
}

fn chrono_free_date() -> String {
    // Get current date without pulling in chrono
    let output = std::process::Command::new("date")
        .arg("+%Y-%m-%d")
        .output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "unknown".to_string(),
    }
}
