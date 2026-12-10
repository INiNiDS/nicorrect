//! SymSpelling algorithm in Rust. (invented by Wolf Carbe)

use std::collections::{HashMap, HashSet};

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

    fn generate_deletes(word: &str) -> HashSet<String> {
        let chars: Vec<char> = word.chars().take(7).collect();
        let mut hashset: HashSet<String> = HashSet::new();
        hashset.insert(chars.iter().collect());
        if chars.len() <= 1 {
            return hashset;
        }
        let mut layer1: Vec<Vec<char>> = Vec::new();
        for i in 0..chars.len() {
            let mut chars_ikta = chars.clone(); // I believe I can use this function;
            chars_ikta.remove(i);
            hashset.insert(chars_ikta.iter().collect());
            layer1.push(chars_ikta);
        }
        for sub in layer1 {
            if sub.len() <= 1 {
                continue;
            }
            for j in 0..sub.len() {
                let mut chars_uchta = sub.clone(); // I believe that looks like copy-paste;
                chars_uchta.remove(j);
                hashset.insert(chars_uchta.iter().collect());
            }
        }
        hashset
    }
}

impl From<&str> for Engine {
    fn from(value: &str) -> Self {
        let lines = value.lines();
        let mut entries: Vec<(String, u64)> = Vec::new();
        let mut exact: HashMap<String, usize> = HashMap::new();
        let mut deletes: HashMap<String, Vec<usize>> = HashMap::new();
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
            for del in Self::generate_deletes(&word) {
                deletes.entry(del).or_default().push(id);
            }
            exact.insert(word, id);
        }
        Self {
            entries,
            exact,
            deletes,
        }
    }
}