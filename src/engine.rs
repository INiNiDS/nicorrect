//! SymSpelling algorithm in Rust. (invented by Wolf Carbe)

use std::collections::HashMap;

const DICTIONARY: &str = include_str!("frequency_dictionary_en_82_765.txt");

#[derive(PartialEq, Default, Debug)]
pub struct Engine {
    entries: Vec<(String, u64)>,
    exact: HashMap<String, usize>,
    deletes: HashMap<String, Vec<usize>>
}

impl Engine {
    pub fn new() -> Self {
        Self::from(DICTIONARY)
    }

    pub fn fix(&self, text: &str) -> color_eyre::Result<String> {
        Ok(text.to_string())
    }
}

impl From<&str> for Engine {
    fn from(value: &str) -> Self {
        let lines = value.lines();
        let mut entries: Vec<(String, u64)> = Vec::new();
        let mut exact: HashMap<String, usize> = HashMap::new();
        for line in lines {
            let mut parts = line.split_whitespace();
            let Some(word) = parts.next() else {
                continue;
            };
            let Some(freq_str) = parts.next() else {
                continue;
            };
            let word = word.to_lowercase();
            let freq = match freq_str.parse::<u64>() {
                Ok(freq) => freq,
                Err(_) => {
                    continue // TODO maybe add here warn!()?
                }
            };
            let id = entries.len();
            entries.push((word.clone(), freq));
            exact.insert(word, id);
        }
        Self {
            entries,
            exact,
            deletes: Default::default(),
        }
    }
}