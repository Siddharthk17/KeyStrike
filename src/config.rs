/// Represents the selected game mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GameMode {
    Time,
    Words,
}

impl std::fmt::Display for GameMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameMode::Time => write!(f, "time"),
            GameMode::Words => write!(f, "words"),
        }
    }
}

/// Represents the selected language/word list
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    English1k,
    English10k,
}

impl Language {
    /// Returns the string representation of the language
    pub fn as_str(&self) -> &'static str {
        match self {
            Language::English => "english",
            Language::English1k => "english_1k",
            Language::English10k => "english_10k",
        }
    }

    /// Parses a string into a `Language`, defaulting to `English`
    pub fn from_str(s: &str) -> Self {
        match s {
            "english_1k" => Language::English1k,
            "english_10k" => Language::English10k,
            _ => Language::English,
        }
    }
}

/// The active user configuration for the typing test
#[derive(Debug, Clone)]
pub struct Config {
    pub mode: GameMode,
    pub duration_secs: u64, // used when mode == Time
    pub word_count: usize,  // used when mode == Words
    pub language: Language,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: GameMode::Time,
            duration_secs: 30,
            word_count: 25,
            language: Language::English,
        }
    }
}
