use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table, TableState},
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
            Constraint::Min(0),
        ])
        .margin(2)
        .split(frame.size());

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
    let mut logo_lines = Vec::new();

    // Smooth breathing base
    let breathe = (elapsed * 1.5).sin() * 0.5 + 0.5;

    // Scanner position sweeps left to right
    let logo_width = LOGO[0].len() as f64;
    let scan_speed = 30.0;
    let scanner_pos = (elapsed * scan_speed).rem_euclid(logo_width * 2.0) - (logo_width * 0.5);

    for line_str in LOGO.iter() {
        let mut spans = Vec::new();
        for (x, c) in line_str.chars().enumerate() {
            if c == ' ' {
                spans.push(Span::raw(" "));
                continue;
            }

            // Base color: elegant muted dark tech blue/purple
            let mut r = 40.0 + breathe * 10.0;
            let mut g = 40.0 + breathe * 15.0;
            let mut b = 150.0 + breathe * 30.0;

            // Shimmering scanner effect
            let dist = (x as f64 - scanner_pos).abs();
            let highlight = if dist < 12.0 {
                // Smooth falloff for the glowing edge
                ((12.0 - dist) / 12.0).powi(2)
            } else {
                0.0
            };

            // Add pure bright cyan/white glow based on highlight
            r += highlight * 150.0;
            g += highlight * 215.0;
            b += highlight * 105.0;

            let color = Color::Rgb(
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
            );

            spans.push(Span::styled(
                c.to_string(),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ));
        }
        logo_lines.push(Line::from(spans));
    }

    let logo_p = Paragraph::new(logo_lines).alignment(Alignment::Center);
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
            Constraint::Length(3), // timer bar
            Constraint::Min(3),    // word area
            Constraint::Length(1), // footer
        ])
        .margin(2)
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

    // 2. Timer Bar / Progress Bar
    let (progress, label) = match app.config.mode {
        crate::config::GameMode::Time => {
            let remain = app.game.time_remaining_secs();
            let p = (remain / app.config.duration_secs as f64).clamp(0.0, 1.0);
            (p, format!("{:.0}s remaining", remain))
        }
        crate::config::GameMode::Words => {
            let p =
                (app.game.current_word_index as f64 / app.config.word_count as f64).clamp(0.0, 1.0);
            (
                p,
                format!(
                    "{} / {}",
                    app.game.current_word_index, app.config.word_count
                ),
            )
        }
    };

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE))
        .gauge_style(Style::default().fg(Color::Cyan).bg(Color::DarkGray))
        .ratio(progress)
        .label(label);
    frame.render_widget(gauge, chunks[1]);

    // 3. Word Area
    let words_rect = chunks[2];
    let width = words_rect.width as usize;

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
            let _is_correct = app.game.word_correct[w_idx];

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
                    // Cursor is on this character
                    current_line.push(Span::styled(
                        c.to_string(),
                        Style::default().fg(Color::Black).bg(Color::White),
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
                current_line.push(Span::styled("▌", Style::default().fg(Color::White)));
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

    // Scroll window: show active line and lines around it
    let height = words_rect.height as usize;
    let max_lines = height.max(1);

    let start_line = active_line_idx.saturating_sub(1);

    let end_line = (start_line + max_lines).min(lines.len());
    let visible_lines = &lines[start_line..end_line];

    frame.render_widget(Paragraph::new(visible_lines.to_vec()), words_rect);

    // 4. Footer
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

    // Big WPM (simplified for now, using standard text due to space limits, but could use ascii art)
    let wpm_text = format!("{:.1}\nwpm", result.wpm);
    let wpm_p = Paragraph::new(wpm_text).alignment(Alignment::Center).style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_widget(wpm_p, chunks[current_chunk]);
    current_chunk += 1;

    // Stats Grid
    let stats_text = vec![
        Line::from(vec![
            Span::styled(
                format!("{:<15}", "raw wpm"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{:<10.1}", result.raw_wpm),
                Style::default().fg(Color::White),
            ),
            Span::raw("│  "),
            Span::styled(
                format!("{:<15}", "accuracy"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{:<10.1}%", result.accuracy),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{:<15}", "consistency"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{:<10.0}%", result.consistency),
                Style::default().fg(Color::White),
            ),
            Span::raw("│  "),
            Span::styled(
                format!("{:<15}", "correct"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{} words", result.correct_words),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{:<15}", "incorrect"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{:<10}", result.incorrect_words),
                Style::default().fg(Color::White),
            ),
            Span::raw("│  "),
            Span::styled(
                format!("{:<15}", "time"),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(
                format!("{:<10.1}s", result.duration_secs),
                Style::default().fg(Color::White),
            ),
        ]),
    ];
    let stats_p = Paragraph::new(stats_text).alignment(Alignment::Center);
    frame.render_widget(stats_p, chunks[current_chunk]);
    current_chunk += 1;

    // Chart
    use ratatui::symbols;
    use ratatui::widgets::{Chart, Dataset, GraphType};

    let wpm_data: Vec<(f64, f64)> = result.wpm_snapshots.clone();
    let max_wpm = wpm_data.iter().map(|&(_, w)| w).fold(0.0f64, f64::max);
    let max_time = result.duration_secs;

    let datasets = vec![Dataset::default()
        .name("WPM")
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Cyan))
        .data(&wpm_data)];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title(" WPM over time ")
                .borders(Borders::ALL),
        )
        .x_axis(
            ratatui::widgets::Axis::default()
                .title("Time")
                .style(Style::default().fg(Color::DarkGray))
                .bounds([0.0, max_time])
                .labels(vec![
                    Span::raw("0s"),
                    Span::raw(format!("{:.0}s", max_time)),
                ]),
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .title("WPM")
                .style(Style::default().fg(Color::DarkGray))
                .bounds([0.0, max_wpm.max(50.0)])
                .labels(vec![
                    Span::raw("0"),
                    Span::raw(format!("{:.0}", max_wpm.max(50.0))),
                ]),
        );

    frame.render_widget(chart, chunks[current_chunk]);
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
