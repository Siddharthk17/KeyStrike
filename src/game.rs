pub struct Game {
    // Word data
    pub words: Vec<String>,        // target words for this session
    pub typed_words: Vec<String>,  // words the user has completed (submitted with space)
    pub current_input: String,     // what user is currently typing for the current word
    pub current_word_index: usize, // index into `words` of the current word

    // Word correctness tracking
    pub word_correct: Vec<bool>, // indexed by completed word position

    // Timing
    pub start_time: Option<std::time::Instant>,
    pub end_time: Option<std::time::Instant>,

    // Mode
    pub mode: crate::config::GameMode,
    pub duration_secs: u64,
    pub target_word_count: usize,

    // Keystroke counters
    pub raw_keystrokes: u64,     // every non-backspace, non-space key
    pub correct_keystrokes: u64, // keys correct at time of press
    pub mistakes: u64,           // cumulative mismatch count across all completed words

    // WPM snapshots for chart
    pub wpm_snapshots: Vec<(f64, f64)>,
    pub last_snapshot_at: Option<std::time::Instant>,

    // Live WPM display (updated every 500ms)
    pub live_wpm: f64,
    pub last_wpm_update: Option<std::time::Instant>,
}

impl Game {
    pub fn new(config: &crate::config::Config, rng: &mut impl rand::Rng) -> Self {
        let words = crate::words::WordList::random_words(config.language, config.word_count, rng);
        Self {
            words,
            typed_words: Vec::new(),
            current_input: String::new(),
            current_word_index: 0,
            word_correct: Vec::new(),
            start_time: None,
            end_time: None,
            mode: config.mode,
            duration_secs: config.duration_secs,
            target_word_count: config.word_count,
            raw_keystrokes: 0,
            correct_keystrokes: 0,
            mistakes: 0,
            wpm_snapshots: Vec::new(),
            last_snapshot_at: None,
            live_wpm: 0.0,
            last_wpm_update: None,
        }
    }

    pub fn extend_words(&mut self, rng: &mut impl rand::Rng, language: crate::config::Language) {
        let extra = crate::words::WordList::random_words(language, 50, rng);
        self.words.extend(extra);
    }

    pub fn handle_char(&mut self, c: char) {
        if self.start_time.is_none() {
            self.start_time = Some(std::time::Instant::now());
        }
        self.raw_keystrokes += 1;

        if let Some(expected_char) = self.words[self.current_word_index]
            .chars()
            .nth(self.current_input.len())
        {
            if c == expected_char {
                self.correct_keystrokes += 1;
            }
        }

        if self.current_input.len() <= self.words[self.current_word_index].len() + 10 {
            self.current_input.push(c);
        }
    }

    pub fn handle_space(&mut self) {
        if self.current_input.is_empty() {
            return;
        }

        let target_word = &self.words[self.current_word_index];
        if self.current_input == *target_word {
            self.word_correct.push(true);
        } else {
            self.word_correct.push(false);

            // Calculate mistakes as diff char count
            let t: Vec<char> = self.current_input.chars().collect();
            let g: Vec<char> = target_word.chars().collect();
            let max_len = t.len().max(g.len());
            let diff_count = (0..max_len).filter(|&i| t.get(i) != g.get(i)).count();
            self.mistakes += diff_count as u64;
        }

        self.typed_words.push(self.current_input.clone());
        self.current_input.clear();
        self.current_word_index += 1;

        if self.mode == crate::config::GameMode::Words
            && self.current_word_index >= self.target_word_count
        {
            self.end_time = Some(std::time::Instant::now());
        }
        // In time mode, it's handled by extend_words in tick handler
    }

    pub fn handle_backspace(&mut self) {
        if !self.current_input.is_empty() {
            self.current_input.pop();
        }
    }

    pub fn on_tick(&mut self, rng: &mut impl rand::Rng, language: crate::config::Language) {
        let Some(start) = self.start_time else { return };

        let elapsed = std::time::Instant::now().duration_since(start);

        // Time mode: check expiry
        if self.mode == crate::config::GameMode::Time
            && elapsed.as_secs() >= self.duration_secs
            && self.end_time.is_none()
        {
            self.end_time = Some(std::time::Instant::now());
        }

        // Extend word list for time mode when running low
        if self.mode == crate::config::GameMode::Time
            && self.end_time.is_none()
            && self.words.len().saturating_sub(self.current_word_index) < 20
        {
            self.extend_words(rng, language);
        }

        // WPM snapshot every 2 seconds
        let should_snapshot = match self.last_snapshot_at {
            None => elapsed.as_secs_f64() >= 2.0,
            Some(last) => std::time::Instant::now().duration_since(last).as_secs_f64() >= 2.0,
        };
        if should_snapshot && self.end_time.is_none() {
            let elapsed_mins = elapsed.as_secs_f64() / 60.0;
            let correct_chars: usize = self
                .typed_words
                .iter()
                .zip(self.words.iter())
                .filter(|(t, g)| t.as_str() == g.as_str())
                .map(|(_, g)| g.len())
                .sum();
            let snap_wpm = if elapsed_mins > 0.0 {
                (correct_chars as f64 / 5.0) / elapsed_mins
            } else {
                0.0
            };
            self.wpm_snapshots.push((elapsed.as_secs_f64(), snap_wpm));
            self.last_snapshot_at = Some(std::time::Instant::now());
        }

        // Live WPM update every 500ms
        let should_update_live = match self.last_wpm_update {
            None => elapsed.as_secs_f64() >= 3.0, // only show after 3s
            Some(last) => std::time::Instant::now().duration_since(last).as_millis() >= 500,
        };
        if should_update_live {
            let elapsed_mins = elapsed.as_secs_f64() / 60.0;
            let correct_chars: usize = self
                .typed_words
                .iter()
                .zip(self.words.iter())
                .filter(|(t, g)| t.as_str() == g.as_str())
                .map(|(_, g)| g.len())
                .sum();
            self.live_wpm = if elapsed_mins > 0.0 && elapsed.as_secs_f64() >= 3.0 {
                (correct_chars as f64 / 5.0) / elapsed_mins
            } else {
                0.0
            };
            self.last_wpm_update = Some(std::time::Instant::now());
        }
    }

    pub fn is_finished(&self) -> bool {
        self.end_time.is_some()
    }

    pub fn elapsed_secs(&self) -> f64 {
        match (self.start_time, self.end_time) {
            (Some(start), Some(end)) => end.duration_since(start).as_secs_f64(),
            (Some(start), None) => std::time::Instant::now()
                .duration_since(start)
                .as_secs_f64(),
            _ => 0.0,
        }
    }

    pub fn time_remaining_secs(&self) -> f64 {
        match self.start_time {
            None => self.duration_secs as f64,
            Some(start) => {
                let elapsed = std::time::Instant::now()
                    .duration_since(start)
                    .as_secs_f64();
                (self.duration_secs as f64 - elapsed).max(0.0)
            }
        }
    }
}
