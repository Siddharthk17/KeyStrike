import re

with open("words.txt") as f:
    content = f.read()

words = content.splitlines()

# filter
valid_words = []
for w in words:
    w = w.strip().lower()
    if len(w) >= 2 and len(w) <= 12 and re.match(r'^[a-z]+$', w):
        valid_words.append(w)

english = valid_words[:200]
english_1k = valid_words[:1000]
english_10k = valid_words[:10000]

with open("src/words.rs", "w") as f:
    f.write("/// The word lists\n")
    
    f.write("static ENGLISH: &[&str] = &[\n")
    for w in english:
        f.write(f'    "{w}",\n')
    f.write("];\n\n")

    f.write("static ENGLISH_1K: &[&str] = &[\n")
    for w in english_1k:
        f.write(f'    "{w}",\n')
    f.write("];\n\n")

    f.write("static ENGLISH_10K: &[&str] = &[\n")
    for w in english_10k:
        f.write(f'    "{w}",\n')
    f.write("];\n\n")

    f.write('''
pub struct WordList;

impl WordList {
    /// Returns the full static slice for a language.
    pub fn get(language: crate::config::Language) -> &'static [&'static str] {
        match language {
            crate::config::Language::English    => ENGLISH,
            crate::config::Language::English1k  => ENGLISH_1K,
            crate::config::Language::English10k => ENGLISH_10K,
        }
    }

    /// Returns `count` randomly selected, deduplicated words from the given language list.
    /// Uses Fisher-Yates partial shuffle so only `count` elements are drawn.
    /// If count > list length, words may repeat (cycle through list again).
    pub fn random_words(language: crate::config::Language, count: usize, rng: &mut impl rand::Rng) -> Vec<String> {
        use rand::seq::SliceRandom;
        let list = Self::get(language);
        if count <= list.len() {
            let mut indices: Vec<usize> = (0..list.len()).collect();
            // Partial Fisher-Yates: shuffle only first `count` positions
            for i in 0..count {
                let j = rng.gen_range(i..list.len());
                indices.swap(i, j);
            }
            indices[..count].iter().map(|&i| list[i].to_string()).collect()
        } else {
            // Repeat list until we have enough
            let mut result = Vec::with_capacity(count);
            while result.len() < count {
                let mut copy: Vec<&str> = list.to_vec();
                copy.shuffle(rng);
                result.extend(copy.iter().map(|s| s.to_string()));
            }
            result.truncate(count);
            result
        }
    }
}
''')
