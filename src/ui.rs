use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};

const LOGO: &[&str] = &[
    "██╗  ██╗███████╗██╗   ██╗███████╗████████╗██████╗ ██╗██╗  ██╗███████╗",
    "██║ ██╔╝██╔════╝╚██╗ ██╔╝██╔════╝╚══██╔══╝██╔══██╗██║██║ ██╔╝██╔════╝",
    "█████╔╝ █████╗   ╚████╔╝ ███████╗   ██║   ██████╔╝██║█████╔╝ █████╗  ",
    "██╔═██╗ ██╔══╝    ╚██╔╝  ╚════██║   ██║   ██╔══██╗██║██╔═██╗ ██╔══╝  ",
    "██║  ██╗███████╗   ██║   ███████║   ██║   ██║  ██║██║██║  ██╗███████╗",
    "╚═╝  ╚═╝╚══════╝   ╚═╝   ╚══════╝   ╚═╝   ╚═╝  ╚═╝╚═╝╚═╝  ╚═╝╚══════╝",
];



pub fn draw(frame: &mut Frame, app: &crate::app::App) {
    let area = frame.size();
    if area.width < 40 || area.height < 20 {
        let msg = Paragraph::new("terminal too small — please resize")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Red));
        let vertical_center = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(area)[1];
        frame.render_widget(msg, vertical_center);
        return;
    }

    match &app.state {
        crate::app::AppState::MainMenu => draw_main_menu(frame, app),
        crate::app::AppState::Countdown { remaining, .. } => draw_countdown(frame, *remaining, app),
        crate::app::AppState::Typing => draw_typing(frame, app),
        crate::app::AppState::Results {
            result,
            is_personal_best,
        } => draw_results(frame, result, *is_personal_best),
        crate::app::AppState::Leaderboard => draw_leaderboard(frame, app),
    }
}

fn draw_main_menu(frame: &mut Frame, app: &crate::app::App) {
    const MENU_BLOCK_HEIGHT: u16 = 23;
    let menu_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(MENU_BLOCK_HEIGHT.min(frame.size().height)),
            Constraint::Min(0),
        ])
        .split(frame.size())[1];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(15), // Logo
            Constraint::Length(2),  // terminal speed typing test
            Constraint::Length(1),  // mode
            Constraint::Length(1),  // time/words options
            Constraint::Length(1),  // language
            Constraint::Length(2),  // padding
            Constraint::Length(1),  // footer
        ])
        .split(menu_area);

    // Center content horizontally
    let center_layout = |rect| {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(0),
                Constraint::Length(50),
                Constraint::Min(0),
            ])
            .split(rect)[1]
    };

    // 1. Animated Logo
    let elapsed = app.app_start_time.elapsed().as_secs_f64();
    let f = elapsed * 25.0; // 40ms per frame equivalent
    
    struct SplashTheme {
        wave: (f64, f64, f64),
        settled: (u8, u8, u8),
    }

    let themes = [
        SplashTheme { wave: (0.0, 1.5, 1.0), settled: (0, 80, 120) }, // Original Teal
        SplashTheme { wave: (1.5, 0.0, 1.0), settled: (120, 0, 80) }, // Cyberpunk Magenta
        SplashTheme { wave: (1.5, 0.5, 0.0), settled: (120, 30, 0) }, // Crimson Forge
        SplashTheme { wave: (1.0, 0.0, 1.5), settled: (60, 0, 120) }, // Amethyst Void
        SplashTheme { wave: (0.5, 1.5, 0.0), settled: (30, 100, 0) }, // Toxic Glow
        SplashTheme { wave: (1.5, 1.2, 0.0), settled: (120, 90, 0) }, // Golden Dawn
        SplashTheme { wave: (1.5, 1.5, 1.5), settled: (80, 80, 80) }, // Ghost White
    ];

    let pid = std::process::id() as usize;
    let current_theme = &themes[pid % themes.len()];

    let mut logo_lines = Vec::new();
    let w = LOGO[0].chars().count() as f64;
    let h = LOGO.len() as f64;
    
    let mut all_done = true;

    for (y, line_str) in LOGO.iter().enumerate() {
        let mut spans = Vec::new();
        for (x, c) in line_str.chars().enumerate() {
            let x_f = x as f64;
            let y_f = y as f64;
            
            // Dual focal points (w*0.3 and w*0.7) for overlapping sonar pulses
            let d1 = (x_f - w * 0.3).hypot(y_f * 2.5 - h / 2.0);
            let d2 = (x_f - w * 0.7).hypot(y_f * 2.5 - h / 2.0);
            
            // Wave radius expanding over time, offset by 20 frames
            let r1 = f * 1.5;
            let r2 = (f - 20.0) * 1.5;
            let mut g: f64 = 0.0;
            
            let is_done = r2 > w + 10.0;
            if !is_done {
                all_done = false;
            }

            let mut char_to_draw = c;
            let mut color_r = 0;
            let mut color_g = 0;
            let mut color_b = 0;

            if c != ' ' {
                // Calculate light bleed at wave intersection for Pulse 1
                if d1 < r1 && d1 > r1 - 8.0 {
                    g += (255.0 - (r1 - d1) * 30.0).max(0.0);
                }
                
                // Calculate light bleed at wave intersection for Pulse 2
                if d2 < r2 && d2 > r2 - 8.0 {
                    g += (255.0 - (r2 - d2) * 30.0).max(0.0);
                }

                if g > 0.0 {
                    // Render active sonar wavefront
                    color_r = (g * current_theme.wave.0).min(255.0) as u8;
                    color_g = (g * current_theme.wave.1).min(255.0) as u8;
                    color_b = (g * current_theme.wave.2).min(255.0) as u8;
                } else if d1 <= r1 - 8.0 || d2 <= r2 - 8.0 {
                    // Settled finalized payload
                    color_r = current_theme.settled.0;
                    color_g = current_theme.settled.1;
                    color_b = current_theme.settled.2;
                } else {
                    // Pitch black abyss
                    char_to_draw = ' ';
                }
            } else {
                char_to_draw = ' ';
            }

            if char_to_draw == ' ' && color_r == 0 && color_g == 0 && color_b == 0 {
                spans.push(Span::raw(" "));
            } else {
                let color = Color::Rgb(color_r, color_g, color_b);
                spans.push(Span::styled(
                    char_to_draw.to_string(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
            }
        }
        logo_lines.push(Line::from(spans));
    }

    let logo_p = Paragraph::new(logo_lines).alignment(Alignment::Center);

    if !all_done && f <= 300.0 {
        // Splash screen: Center the logo vertically and horizontally absolute
        let vertical_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(LOGO.len() as u16)])
            .flex(ratatui::layout::Flex::Center)
            .split(frame.size());
            
        frame.render_widget(logo_p, vertical_layout[0]);
        return;
    }

    frame.render_widget(logo_p, chunks[0]);

    // 2. Subtitle
    let subtitle = Paragraph::new("terminal speed typing test")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(subtitle, chunks[1]);

    // 3. Mode selector
    let mode_time_marker = if app.config.mode == crate::config::GameMode::Time {
        "●"
    } else {
        " "
    };
    let mode_words_marker = if app.config.mode == crate::config::GameMode::Words {
        "●"
    } else {
        " "
    };
    let mode_line = Line::from(vec![
        Span::styled(
            format!("{:<10}", "mode"),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw(format!(
            "[t] {} time   {} words",
            mode_time_marker, mode_words_marker
        )),
    ]);
    frame.render_widget(Paragraph::new(mode_line), center_layout(chunks[2]));

    // 4. Options selector
    let opts_line = if app.config.mode == crate::config::GameMode::Time {
        let m15 = if app.config.duration_secs == 15 {
            "●"
        } else {
            " "
        };
        let m30 = if app.config.duration_secs == 30 {
            "●"
        } else {
            " "
        };
        let m60 = if app.config.duration_secs == 60 {
            "●"
        } else {
            " "
        };
        let m120 = if app.config.duration_secs == 120 {
            "●"
        } else {
            " "
        };
        Line::from(vec![
            Span::styled(
                format!("{:<10}", "time"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::raw(format!(
                "[1] {} 15s  [2] {} 30s  [3] {} 60s  [4] {} 120s",
                m15, m30, m60, m120
            )),
        ])
    } else {
        let m10 = if app.config.word_count == 10 {
            "●"
        } else {
            " "
        };
        let m25 = if app.config.word_count == 25 {
            "●"
        } else {
            " "
        };
        let m50 = if app.config.word_count == 50 {
            "●"
        } else {
            " "
        };
        let m100 = if app.config.word_count == 100 {
            "●"
        } else {
            " "
        };
        Line::from(vec![
            Span::styled(
                format!("{:<10}", "words"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::raw(format!(
                "[1] {} 10   [2] {} 25   [3] {} 50   [4] {} 100",
                m10, m25, m50, m100
            )),
        ])
    };
    frame.render_widget(Paragraph::new(opts_line), center_layout(chunks[3]));

    // 5. Language
    let lang_line = Line::from(vec![
        Span::styled(
            format!("{:<10}", "language"),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw(app.config.language.as_str()),
    ]);
    frame.render_widget(Paragraph::new(lang_line), center_layout(chunks[4]));

    // 6. Footer
    let footer = Paragraph::new("[enter] start   [l] leaderboard   [q] quit")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, chunks[6]);
}

fn draw_countdown(frame: &mut Frame, remaining: u8, app: &crate::app::App) {
    let text = if remaining == 0 {
        "GO!".to_string()
    } else {
        remaining.to_string()
    };

    let p = Paragraph::new(text).alignment(Alignment::Center).style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    );

    let config_info = match app.config.mode {
        crate::config::GameMode::Time => format!(
            "time — {}s — {}",
            app.config.duration_secs,
            app.config.language.as_str()
        ),
        crate::config::GameMode::Words => format!(
            "words — {} — {}",
            app.config.word_count,
            app.config.language.as_str()
        ),
    };

    let p_info = Paragraph::new(config_info)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(45),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Percentage(55),
        ])
        .split(frame.size());

    frame.render_widget(p, layout[1]);
    frame.render_widget(p_info, layout[2]);
}

fn draw_typing(frame: &mut Frame, app: &crate::app::App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // header
            Constraint::Min(3),    // word area
            Constraint::Length(1), // thin progress line
            Constraint::Length(1), // footer
        ])
        .margin(1)
        .split(frame.size());

    // 1. Header
    let config_str = match app.config.mode {
        crate::config::GameMode::Time => format!(
            "time · {}s · {}",
            app.config.duration_secs,
            app.config.language.as_str()
        ),
        crate::config::GameMode::Words => format!(
            "words · {} · {}",
            app.config.word_count,
            app.config.language.as_str()
        ),
    };

    let progress_str = match app.config.mode {
        crate::config::GameMode::Time => format!("{:.0} wpm", app.game.live_wpm),
        crate::config::GameMode::Words => format!(
            "{:.0} wpm  {} / {}",
            app.game.live_wpm, app.game.current_word_index, app.config.word_count
        ),
    };

    let header_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    frame.render_widget(
        Paragraph::new(config_str).style(Style::default().fg(Color::DarkGray)),
        header_layout[0],
    );
    frame.render_widget(
        Paragraph::new(progress_str)
            .alignment(Alignment::Right)
            .style(Style::default().fg(Color::Gray)),
        header_layout[1],
    );

    // 2. Progress value
    let progress = match app.config.mode {
        crate::config::GameMode::Time => {
            let remain = app.game.time_remaining_secs();
            (remain / app.config.duration_secs as f64).clamp(0.0, 1.0)
        }
        crate::config::GameMode::Words =>
            (app.game.current_word_index as f64 / app.config.word_count as f64).clamp(0.0, 1.0),
    };

    // 3. Word Area
    let words_rect = chunks[1];
    let width = words_rect.width.saturating_sub(2) as usize;
    let cursor_pulse =
        ((app.app_start_time.elapsed().as_secs_f64() * 8.0).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    let cursor_bg = if cursor_pulse > 0.5 {
        Color::Rgb(126, 211, 152)
    } else {
        Color::Rgb(92, 184, 122)
    };
    let cursor_fg = Color::Rgb(16, 22, 18);

    let mut lines: Vec<Line> = Vec::new();
    let mut current_line: Vec<Span> = Vec::new();
    let mut current_line_len = 0;

    let mut active_line_idx = 0;

    for (w_idx, target_word) in app.game.words.iter().enumerate() {
        if w_idx > 0 && current_line_len + target_word.len() + 1 > width {
            lines.push(Line::from(current_line));
            current_line = Vec::new();
            current_line_len = 0;
        }

        if w_idx == app.game.current_word_index {
            active_line_idx = lines.len();
        }

        if w_idx > 0 {
            current_line.push(Span::raw(" "));
            current_line_len += 1;
        }

        if w_idx < app.game.current_word_index {
            // Completed word
            let typed = &app.game.typed_words[w_idx];

            // Render the target word characters, highlighting errors
            for (i, c) in target_word.chars().enumerate() {
                let typed_c = typed.chars().nth(i);
                if typed_c == Some(c) {
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default().fg(Color::Green),
                    ));
                } else if typed_c.is_some() {
                    current_line.push(Span::styled(c.to_string(), Style::default().fg(Color::Red)));
                } else {
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default()
                            .fg(Color::Red)
                            .add_modifier(Modifier::UNDERLINED),
                    ));
                }
            }

            // Show extra typed characters
            if typed.len() > target_word.len() {
                for c in typed.chars().skip(target_word.len()) {
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default().fg(Color::Red).bg(Color::DarkGray),
                    ));
                }
                current_line_len += typed.len() - target_word.len();
            }

            current_line_len += target_word.len();
        } else if w_idx == app.game.current_word_index {
            // Current word
            let input = &app.game.current_input;

            for (i, c) in target_word.chars().enumerate() {
                if i < input.len() {
                    let typed_c = input.chars().nth(i).unwrap();
                    if typed_c == c {
                        current_line.push(Span::styled(
                            c.to_string(),
                            Style::default()
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        current_line.push(Span::styled(
                            c.to_string(),
                            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                        ));
                    }
                } else if i == input.len() {
                    // Vim-like block cursor with a subtle pulse.
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default()
                            .fg(cursor_fg)
                            .bg(cursor_bg)
                            .add_modifier(Modifier::BOLD),
                    ));
                } else {
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default().fg(Color::DarkGray),
                    ));
                }
            }

            if input.len() >= target_word.len() {
                for c in input.chars().skip(target_word.len()) {
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default().fg(Color::Red).bg(Color::DarkGray),
                    ));
                }
                current_line_len += input.len() - target_word.len();

                // Cursor block at the end
                current_line.push(Span::styled(
                    "█",
                    Style::default().fg(cursor_bg).add_modifier(Modifier::BOLD),
                ));
                current_line_len += 1;
            }

            current_line_len += target_word.len();
        } else {
            // Future word
            current_line.push(Span::styled(
                target_word.clone(),
                Style::default().fg(Color::DarkGray),
            ));
            current_line_len += target_word.len();
        }
    }

    if !current_line.is_empty() {
        lines.push(Line::from(current_line));
    }

    let height = words_rect.height as usize;
    let max_lines = height.clamp(1, 3);
    let start_line = active_line_idx.saturating_sub(max_lines / 2);

    let end_line = (start_line + max_lines).min(lines.len());
    let visible_lines = &lines[start_line..end_line];

    let centered_words_rect = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length((visible_lines.len() as u16).max(1).min(words_rect.height)),
            Constraint::Min(0),
        ])
        .split(words_rect)[1];

    frame.render_widget(
        Paragraph::new(visible_lines.to_vec())
            .alignment(Alignment::Center)
            .style(Style::default().add_modifier(Modifier::BOLD)),
        centered_words_rect,
    );

    // 4. Thin bottom progress line
    let bar_width = chunks[2].width as usize;
    let filled = ((bar_width as f64) * progress).round() as usize;
    let filled = filled.min(bar_width);
    let progress_color = match app.config.mode {
        crate::config::GameMode::Time if progress > 0.50 => Color::Rgb(60, 200, 120),
        crate::config::GameMode::Time if progress > 0.20 => Color::Rgb(235, 196, 70),
        crate::config::GameMode::Time => Color::Rgb(235, 95, 95),
        crate::config::GameMode::Words => Color::Rgb(80, 170, 230),
    };
    let thin_line = format!(
        "{}{}",
        "━".repeat(filled),
        "─".repeat(bar_width.saturating_sub(filled))
    );
    frame.render_widget(
        Paragraph::new(Span::styled(thin_line, Style::default().fg(progress_color))),
        chunks[2],
    );

    // 5. Footer
    let footer = Paragraph::new("[tab] restart   [esc] menu   [ctrl+c] quit")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, chunks[3]);
}

fn draw_results(frame: &mut Frame, result: &crate::stats::TestResult, is_pb: bool) {
    let area = frame.size();

    let mut constraints = vec![
        Constraint::Length(2), // Padding
    ];
    if is_pb {
        constraints.push(Constraint::Length(2)); // PB text
    }
    constraints.extend(vec![
        Constraint::Length(5), // Big WPM
        Constraint::Length(6), // Stats grid
        Constraint::Min(8),    // Chart
        Constraint::Length(1), // Footer
    ]);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .margin(2)
        .split(area);

    let mut current_chunk = 1;

    if is_pb {
        let pb_text = Paragraph::new("★ new personal best ★")
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            );
        frame.render_widget(pb_text, chunks[current_chunk]);
        current_chunk += 1;
    }

    let wpm_text = format!("{:.1}
wpm", result.wpm);
    let wpm_p = Paragraph::new(wpm_text).alignment(Alignment::Center).style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_widget(wpm_p, chunks[current_chunk]);
    current_chunk += 1;

    // Stats Grid (table keeps labels/values perfectly aligned)
    let label_style = Style::default().fg(Color::DarkGray);
    let value_style = Style::default().fg(Color::White);
    let stats_rows = vec![
        Row::new(vec![
            Cell::from(Span::styled("raw wpm", label_style)),
            Cell::from(Span::styled(format!("{:.1}", result.raw_wpm), value_style)),
            Cell::from(Span::styled("accuracy", label_style)),
            Cell::from(Span::styled(format!("{:.1}%", result.accuracy), value_style)),
        ]),
        Row::new(vec![
            Cell::from(Span::styled("consistency", label_style)),
            Cell::from(Span::styled(format!("{:.0}%", result.consistency), value_style)),
            Cell::from(Span::styled("correct", label_style)),
            Cell::from(Span::styled(format!("{} words", result.correct_words), value_style)),
        ]),
        Row::new(vec![
            Cell::from(Span::styled("incorrect", label_style)),
            Cell::from(Span::styled(result.incorrect_words.to_string(), value_style)),
            Cell::from(Span::styled("time", label_style)),
            Cell::from(Span::styled(format!("{:.1}s", result.duration_secs), value_style)),
        ]),
    ];
    let stats_table = Table::new(
        stats_rows,
        [
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .column_spacing(2);
    frame.render_widget(stats_table, chunks[current_chunk]);
    current_chunk += 1;

    // Chart (connected line, no dotted ellipsis look)
    use ratatui::widgets::canvas::{Canvas, Line as CanvasLine};

    let mut wpm_data: Vec<(f64, f64)> = result.wpm_snapshots.clone();
    wpm_data.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    if wpm_data.is_empty() {
        wpm_data.push((0.0, result.wpm));
        wpm_data.push((result.duration_secs.max(1.0), result.wpm));
    } else {
        if wpm_data[0].0 > 0.0 {
            let first_wpm = wpm_data[0].1;
            wpm_data.insert(0, (0.0, first_wpm));
        }
        if wpm_data[wpm_data.len() - 1].0 < result.duration_secs {
            let last_wpm = wpm_data[wpm_data.len() - 1].1;
            wpm_data.push((result.duration_secs, last_wpm));
        }
    }

    let max_wpm = wpm_data.iter().map(|&(_, w)| w).fold(0.0f64, f64::max).max(50.0);
    let max_time = result.duration_secs.max(1.0);

    let chart_block = Block::default()
        .title(" WPM over time ")
        .borders(Borders::ALL);
    let chart_inner = chart_block.inner(chunks[current_chunk]);
    frame.render_widget(chart_block, chunks[current_chunk]);

    let chart_canvas = Canvas::default()
        .x_bounds([0.0, max_time])
        .y_bounds([0.0, max_wpm])
        .paint(|ctx| {
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: 0.0,
                x2: max_time,
                y2: 0.0,
                color: Color::DarkGray,
            });
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: 0.0,
                x2: 0.0,
                y2: max_wpm,
                color: Color::DarkGray,
            });

            for segment in wpm_data.windows(2) {
                let (x1, y1) = segment[0];
                let (x2, y2) = segment[1];
                ctx.draw(&CanvasLine {
                    x1,
                    y1,
                    x2,
                    y2,
                    color: Color::Cyan,
                });
            }
        });

    frame.render_widget(chart_canvas, chart_inner);
    current_chunk += 1;

    // Footer
    let footer = Paragraph::new("[enter] play again   [esc] menu")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, chunks[current_chunk]);
}

fn draw_leaderboard(frame: &mut Frame, app: &crate::app::App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // title
            Constraint::Min(5),    // table
            Constraint::Length(1), // footer
        ])
        .margin(2)
        .split(frame.size());

    let title = Paragraph::new("leaderboard")
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(title, chunks[0]);

    let mut scores = app.scores.clone();
    scores.sort_by(|a, b| {
        b.wpm
            .partial_cmp(&a.wpm)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut rows = Vec::new();
    for (i, r) in scores.iter().take(20).enumerate() {
        // Date formatting using timestamp
        let secs = r.timestamp;
        let days = secs / 86400; // rough, ignore leap years for simple display, or use simple math
        let year = 1970 + (days / 365);
        let month = 1 + ((days % 365) / 30);
        let day = 1 + ((days % 365) % 30);
        let date_str = format!("{:04}-{:02}-{:02}", year, month, day);

        let config_str = match r.mode {
            crate::config::GameMode::Time => format!("{}s", r.duration_secs as u64),
            crate::config::GameMode::Words => format!("{} words", r.total_words_attempted),
        };

        rows.push(Row::new(vec![
            Cell::from((i + 1).to_string()),
            Cell::from(format!("{:.1}", r.wpm)),
            Cell::from(format!("{:.1}%", r.accuracy)),
            Cell::from(r.mode.to_string()),
            Cell::from(config_str),
            Cell::from(date_str),
        ]));
    }

    let widths = [
        Constraint::Length(6),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(8),
        Constraint::Length(12),
        Constraint::Length(12),
    ];

    let table = Table::new(rows, widths)
        .header(
            Row::new(vec!["rank", "wpm", "accuracy", "mode", "config", "date"])
                .style(Style::default().fg(Color::DarkGray)),
        )
        .block(Block::default().borders(Borders::ALL))
        .column_spacing(1);

    let mut state = TableState::default();
    frame.render_stateful_widget(table, chunks[1], &mut state);

    let footer = Paragraph::new("[esc] back")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, chunks[2]);
}
