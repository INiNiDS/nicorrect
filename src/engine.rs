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

    /// Fixing one word
    fn lookup(&self, word: &str) -> String {
        let lower = word.to_lowercase();
        if self.exact.contains_key(&lower) {
            return word.to_string();
        }

        let mut candidates: HashSet<usize> = HashSet::new();
        for del in Self::generate_deletes(&lower) {
            if let Some(ids) = self.deletes.get(&del) {
                candidates.extend(ids)
            }
        }

        let mut best_word: Option<&str> = None;
        let mut best_dist = usize::MAX;
        let mut best_freq = 0;
        for id in candidates {
            let (cand, freq) = &self.entries[id];
            let dist = Self::damerau_levenshtein(&lower, cand);
            if dist > 2  {
                continue;
            }

            if best_word.is_none() || dist < best_dist || (dist == best_dist && *freq > best_freq) {
                best_word = Some(cand);
                best_dist = dist;
                best_freq = *freq;
            }
        }
        let Some(returning_word) = best_word else {
            return lower
        };
        returning_word.to_string()
    }

    // So hard name :(
    fn damerau_levenshtein(a: &str, b: &str) -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        let n = a_chars.len();
        let m = b_chars.len();
        if n.abs_diff(m) > 2 {
            return usize::MAX;
        }

        let mut dp = vec![vec![0; m + 1]; n + 1];
        for i in 0..=n {
            dp[i][0] = i;
        }
        for j in 0..=m {
            dp[0][j] = j;
        }

        for i in 1..=n {
            for j in 1..=m {
                let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
                let top = dp[i - 1][j] + 1;
                let left = dp[i][j - 1] + 1;
                let diag = dp[i - 1][j - 1] + cost;
                dp[i][j] = top.min(left).min(diag);
                if i > 1 && j > 1 && a_chars[i - 1] == b_chars[j - 2] && a_chars[i - 2] == b_chars[j - 1] {
                    dp[i][j] = dp[i][j].min(dp[i - 2][j - 2] + 1);
                }
            }
        }
        dp[n][m]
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