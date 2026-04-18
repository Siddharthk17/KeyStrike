/// Represents a completed typing test result
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TestResult {
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
    pub consistency: f64,
    pub correct_words: usize,
    pub incorrect_words: usize,
    pub total_words_attempted: usize,
    pub correct_chars: usize,
    pub incorrect_chars: usize,
    pub duration_secs: f64,
    pub mode: crate::config::GameMode,
    pub timestamp: u64,                 // seconds since UNIX_EPOCH
    pub wpm_snapshots: Vec<(f64, f64)>, // (elapsed_secs, wpm) for the chart
}

impl TestResult {
    /// Constructs a `TestResult` from a finished game instance
    pub fn from_game(game: &crate::game::Game) -> Self {
        let elapsed_secs: f64 = game.elapsed_secs();
        let elapsed_minutes: f64 = elapsed_secs / 60.0;

        let correct_words: usize = game
            .typed_words
            .iter()
            .zip(game.words.iter())
            .filter(|(typed, target)| typed.as_str() == target.as_str())
            .count();

        let correct_chars: usize = game
            .typed_words
            .iter()
            .zip(game.words.iter())
            .filter(|(typed, target)| typed.as_str() == target.as_str())
            .map(|(_, target)| target.len())
            .sum();

        let net_wpm = if elapsed_minutes > 0.0 {
            (correct_chars as f64 / 5.0) / elapsed_minutes
        } else {
            0.0
        };

        let raw_wpm = if elapsed_minutes > 0.0 {
            (game.raw_keystrokes as f64 / 5.0) / elapsed_minutes
        } else {
            0.0
        };

        let accuracy = if game.raw_keystrokes == 0 {
            100.0
        } else {
            (game.correct_keystrokes as f64 / game.raw_keystrokes as f64) * 100.0
        };

        let consistency_score = consistency(&game.wpm_snapshots);

        let incorrect_words = game.typed_words.len().saturating_sub(correct_words);
        let incorrect_chars: usize = game
            .typed_words
            .iter()
            .zip(game.words.iter())
            .filter(|(typed, target)| typed.as_str() != target.as_str())
            .map(|(typed, target)| {
                // count character-level differences using zip + longer-length padding
                let t: Vec<char> = typed.chars().collect();
                let g: Vec<char> = target.chars().collect();
                let max_len = t.len().max(g.len());
                (0..max_len).filter(|&i| t.get(i) != g.get(i)).count()
            })
            .sum();

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            wpm: net_wpm,
            raw_wpm,
            accuracy,
            consistency: consistency_score,
            correct_words,
            incorrect_words,
            total_words_attempted: game.typed_words.len(),
            correct_chars,
            incorrect_chars,
            duration_secs: elapsed_secs,
            mode: game.mode,
            timestamp,
            wpm_snapshots: game.wpm_snapshots.clone(),
        }
    }
}

/// Calculates the consistency score based on WPM snapshots
fn consistency(snapshots: &[(f64, f64)]) -> f64 {
    if snapshots.len() < 2 {
        return 100.0;
    }
    let wpm_vals: Vec<f64> = snapshots.iter().map(|(_, w)| *w).collect();
    let mean = wpm_vals.iter().sum::<f64>() / wpm_vals.len() as f64;
    if mean <= 0.0 {
        return 0.0;
    }
    let variance = wpm_vals.iter().map(|w| (w - mean).powi(2)).sum::<f64>() / wpm_vals.len() as f64;
    let std_dev = variance.sqrt();
    let cv = std_dev / mean; // coefficient of variation
    ((1.0 - cv).clamp(0.0, 1.0) * 100.0).round()
}
