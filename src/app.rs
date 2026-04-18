#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    MainMenu,
    Countdown {
        remaining: u8,
        started_at: std::time::Instant,
    },
    Typing,
    Results {
        result: crate::stats::TestResult,
        is_personal_best: bool,
    },
    Leaderboard,
}

pub struct App {
    pub state: AppState,
    pub game: crate::game::Game,
    pub config: crate::config::Config,
    pub scores: Vec<crate::stats::TestResult>,
    pub should_quit: bool,
    pub rng: rand::rngs::ThreadRng,
    pub app_start_time: std::time::Instant,
}

impl App {
    pub fn new(config: crate::config::Config) -> Self {
        let mut rng = rand::thread_rng();
        let scores = crate::leaderboard::load();
        let game = crate::game::Game::new(&config, &mut rng);
        Self {
            state: AppState::MainMenu,
            game,
            config,
            scores,
            should_quit: false,
            rng,
            app_start_time: std::time::Instant::now(),
        }
    }

    pub fn on_tick(&mut self) {
        match &self.state.clone() {
            AppState::Countdown {
                remaining: _,
                started_at,
            } => {
                let elapsed = std::time::Instant::now()
                    .duration_since(*started_at)
                    .as_secs();
                let new_remaining = 3u8.saturating_sub(elapsed as u8);
                if new_remaining == 0 {
                    self.state = AppState::Typing;
                } else {
                    self.state = AppState::Countdown {
                        remaining: new_remaining,
                        started_at: *started_at,
                    };
                }
            }
            AppState::Typing => {
                self.game.on_tick(&mut self.rng, self.config.language);
                if self.game.is_finished() {
                    let result = crate::stats::TestResult::from_game(&self.game);
                    let pb = crate::leaderboard::personal_best(
                        &self.scores,
                        self.config.mode,
                        &self.config,
                    );
                    let is_pb = match pb {
                        None => true,
                        Some(best) => result.wpm > best,
                    };
                    self.scores.push(result.clone());
                    crate::leaderboard::save(&self.scores);
                    self.state = AppState::Results {
                        result,
                        is_personal_best: is_pb,
                    };
                }
            }
            _ => {}
        }
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::{KeyCode, KeyModifiers};

        // Global: Ctrl+C always quits
        if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        match &self.state.clone() {
            AppState::MainMenu => self.handle_key_menu(key),
            AppState::Countdown { .. } => {} // no input during countdown
            AppState::Typing => self.handle_key_typing(key),
            AppState::Results { .. } => self.handle_key_results(key),
            AppState::Leaderboard => {
                if key.code == KeyCode::Esc {
                    self.state = AppState::MainMenu;
                }
            }
        }
    }

    fn handle_key_menu(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Enter => {
                let game = crate::game::Game::new(&self.config, &mut self.rng);
                self.game = game;
                self.state = AppState::Countdown {
                    remaining: 3,
                    started_at: std::time::Instant::now(),
                };
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('l') => {
                self.state = AppState::Leaderboard;
            }
            KeyCode::Char('t') => {
                // cycle mode: Time -> Words -> Time
                self.config.mode = match self.config.mode {
                    crate::config::GameMode::Time => crate::config::GameMode::Words,
                    crate::config::GameMode::Words => crate::config::GameMode::Time,
                };
            }
            KeyCode::Char('1') => match self.config.mode {
                crate::config::GameMode::Time => self.config.duration_secs = 15,
                crate::config::GameMode::Words => self.config.word_count = 10,
            },
            KeyCode::Char('2') => match self.config.mode {
                crate::config::GameMode::Time => self.config.duration_secs = 30,
                crate::config::GameMode::Words => self.config.word_count = 25,
            },
            KeyCode::Char('3') => match self.config.mode {
                crate::config::GameMode::Time => self.config.duration_secs = 60,
                crate::config::GameMode::Words => self.config.word_count = 50,
            },
            KeyCode::Char('4') => match self.config.mode {
                crate::config::GameMode::Time => self.config.duration_secs = 120,
                crate::config::GameMode::Words => self.config.word_count = 100,
            },
            _ => {}
        }
    }

    fn handle_key_typing(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Esc => {
                self.game = crate::game::Game::new(&self.config, &mut self.rng);
                self.state = AppState::MainMenu;
            }
            KeyCode::Tab => {
                self.game = crate::game::Game::new(&self.config, &mut self.rng);
                self.state = AppState::Countdown {
                    remaining: 3,
                    started_at: std::time::Instant::now(),
                };
            }
            KeyCode::Backspace => {
                self.game.handle_backspace();
            }
            KeyCode::Char(' ') => {
                self.game.handle_space();
            }
            KeyCode::Char(c) if c.is_ascii() && !c.is_control() => {
                self.game.handle_char(c);
            }
            _ => {}
        }
    }

    fn handle_key_results(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Enter | KeyCode::Tab => {
                self.game = crate::game::Game::new(&self.config, &mut self.rng);
                self.state = AppState::Countdown {
                    remaining: 3,
                    started_at: std::time::Instant::now(),
                };
            }
            KeyCode::Esc => {
                self.state = AppState::MainMenu;
            }
            _ => {}
        }
    }
}
