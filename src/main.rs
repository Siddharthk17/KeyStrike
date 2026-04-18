use clap::Parser;
use ratatui::backend::CrosstermBackend;
use std::io;

mod app;
mod config;
mod game;
mod leaderboard;
mod stats;
mod ui;
mod words;

#[derive(clap::Parser)]
#[command(name = "KeyStrike", version, about = "Terminal speed typing test")]
struct Cli {
    #[arg(short, long, default_value = "time", help = "Game mode: time, words")]
    mode: String,

    #[arg(
        short,
        long,
        default_value_t = 30,
        help = "Duration in seconds for time mode (15, 30, 60, 120)"
    )]
    duration: u64,

    #[arg(
        short,
        long,
        default_value_t = 25,
        help = "Word count for words mode (10, 25, 50, 100)"
    )]
    words: usize,

    #[arg(
        short,
        long,
        default_value = "english",
        help = "Word list: english, english_1k, english_10k"
    )]
    language: String,

    #[arg(long, help = "Show leaderboard and exit")]
    leaderboard: bool,

    #[arg(long, help = "Reset all saved scores and exit")]
    reset: bool,
}

fn main() -> anyhow::Result<()> {
    use crossterm::{
        event::{DisableMouseCapture, EnableMouseCapture},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    };

    let cli = Cli::parse();

    // --reset flag: delete scores and exit
    if cli.reset {
        crate::leaderboard::reset();
        println!("KeyStrike: all scores reset.");
        return Ok(());
    }

    // --leaderboard flag: print leaderboard to stdout and exit
    if cli.leaderboard {
        let scores = crate::leaderboard::load();
        if scores.is_empty() {
            println!("No scores yet. Play a game first!");
        } else {
            println!(
                "{:<5} {:<10} {:<10} {:<8} {:<12}",
                "Rank", "WPM", "Accuracy", "Mode", "Config"
            );
            println!("{}", "-".repeat(50));
            let mut sorted = scores.clone();
            sorted.sort_by(|a, b| {
                b.wpm
                    .partial_cmp(&a.wpm)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for (i, r) in sorted.iter().take(20).enumerate() {
                println!(
                    "{:<5} {:<10.1} {:<10.1}% {:<8} {:<12}",
                    i + 1,
                    r.wpm,
                    r.accuracy,
                    r.mode.to_string(),
                    match r.mode {
                        crate::config::GameMode::Time => format!("{}s", r.duration_secs as u64),
                        crate::config::GameMode::Words =>
                            format!("{} words", r.total_words_attempted),
                    }
                );
            }
        }
        return Ok(());
    }

    // Validate CLI args
    let mode = match cli.mode.as_str() {
        "time" => crate::config::GameMode::Time,
        "words" => crate::config::GameMode::Words,
        other => anyhow::bail!("Invalid mode '{}'. Use: time, words", other),
    };

    if !matches!(cli.duration, 15 | 30 | 60 | 120) {
        anyhow::bail!("Invalid duration '{}'. Use: 15, 30, 60, 120", cli.duration);
    }

    if !matches!(cli.words, 10 | 25 | 50 | 100) {
        anyhow::bail!("Invalid word count '{}'. Use: 10, 25, 50, 100", cli.words);
    }

    let language = crate::config::Language::from_str(&cli.language);

    let config = crate::config::Config {
        mode,
        duration_secs: cli.duration,
        word_count: cli.words,
        language,
    };

    // Panic hook — restore terminal before printing panic message
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
        original_hook(panic_info);
    }));

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;
    terminal.hide_cursor()?;

    // Run app
    let result = run_app(&mut terminal, config);

    // Terminal teardown — always runs
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run_app(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    config: crate::config::Config,
) -> anyhow::Result<()> {
    use crossterm::event::{self, Event};
    use std::time::Duration;

    let mut app = crate::app::App::new(config);

    loop {
        // Draw
        terminal.draw(|frame| crate::ui::draw(frame, &app))?;

        // Poll for events with 50ms timeout
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key_event(key);
            }
        }

        // Tick
        app.on_tick();

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
