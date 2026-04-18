pub fn scores_path() -> Option<std::path::PathBuf> {
    dirs::config_dir().map(|d| d.join("KeyStrike").join("scores.json"))
}

pub fn load() -> Vec<crate::stats::TestResult> {
    let path = match scores_path() {
        Some(p) => p,
        None => return vec![],
    };
    if !path.exists() {
        return vec![];
    }
    let raw = match std::fs::read_to_string(&path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("KeyStrike: could not read scores file: {e}");
            return vec![];
        }
    };
    match serde_json::from_str::<Vec<crate::stats::TestResult>>(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("KeyStrike: scores.json is corrupted ({e}), starting fresh");
            vec![]
        }
    }
}

pub fn save(results: &[crate::stats::TestResult]) {
    let path = match scores_path() {
        Some(p) => p,
        None => {
            eprintln!("KeyStrike: could not determine config dir, scores not saved");
            return;
        }
    };
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            eprintln!("KeyStrike: could not create config dir: {e}");
            return;
        }
    }
    match serde_json::to_string_pretty(results) {
        Ok(json) => {
            if let Err(e) = std::fs::write(&path, json) {
                eprintln!("KeyStrike: could not write scores: {e}");
            }
        }
        Err(e) => eprintln!("KeyStrike: could not serialize scores: {e}"),
    }
}

pub fn personal_best(
    results: &[crate::stats::TestResult],
    mode: crate::config::GameMode,
    config: &crate::config::Config,
) -> Option<f64> {
    results
        .iter()
        .filter(|r| {
            r.mode == mode
                && match mode {
                    crate::config::GameMode::Time => r.duration_secs as u64 == config.duration_secs,
                    crate::config::GameMode::Words => r.total_words_attempted == config.word_count,
                }
        })
        .map(|r| r.wpm)
        .reduce(f64::max)
}

pub fn reset() {
    if let Some(path) = scores_path() {
        if path.exists() {
            let _ = std::fs::remove_file(&path);
        }
    }
}
