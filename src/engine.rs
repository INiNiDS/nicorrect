//! SymSpelling algorithm in Rust. (invented by Wolf Carbe)

use crate::models::IncomingText;
use crate::nn::Nn;
use color_eyre::eyre::OptionExt;
use reqwest::{Client, Url};
use std::collections::{HashMap, HashSet};
use tracing::{error, warn};

const DICTIONARY: &str = include_str!("frequency_dictionary_en_82_765.txt");

pub struct EngineConstructor<'a> {
    pub dictionary: &'a str,
    pub remote: Option<Url>,
}

pub struct Engine {
    entries: Vec<(String, u64)>,
    exact: HashMap<String, usize>,
    deletes: HashMap<String, Vec<usize>>,
    nn: Option<Nn>,
    remote: Option<Url>,
    client: Client,
}

impl Engine {
    pub fn new(remote: Option<Url>) -> Self {
        Self::from(EngineConstructor {
            dictionary: DICTIONARY,
            remote,
        })
    }

    pub async fn fix(&self, text: &str) -> color_eyre::Result<String> {
        if let Some(remote) = &self.remote {
            if let Ok(fixed) = self.try_remote(remote, text).await {
                return Ok(fixed);
            }
        }
        let mut result = String::with_capacity(text.len());
        let mut token = String::new(); // Buffer for current word
        let mut word_start = None;

        /*
        Le me think
        We have for example "Say hels to your friend"
        OK
        We iterates:
        S.is_alphamuneric()? yes token = "S"
        a.is_a...()? yes token = "Sa"
        y.is_a...()? yes token = "Say"
         .is_a...()? no fixing token: Say. Now we should find context of say:
         we know we should receive:
         [MASK] hels to your friend
         What we want:
         ohh hmm maybe we should create ids?
         current_token_ids = [0, 1, 2]
         That means we should instead those ids put 6 new ids. So we have text_ids:
         [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23]
         and now we have to include what i say symbolds:
         [(0,"S"),(1,"a"),(2,"y"), (3, " ")...]
         In word say we have 3 ids
         and from that we make
         [(0, "["), (1, "M"), (2, "A"), (3, "S"), (4, "K"), (5, "]"), (6, " ")...]
         " " becomes from 3 to 6. That means we should all next chars make ids + 3.
         And how we would find, easy, just search where we have S, a and y together.
         But how we would find them:
         searching for first char if yes, next, and like that stop at the last symbol
         Le me search...
         Wait what if we instead of this use format!("{}[MASK]{}", text[..start], text[end..])
         in our example start = 0, end = 3
        */

        for (index, ch) in text.char_indices() {
            if ch.is_alphanumeric() || ch == '_' {
                token.push(ch);
                if word_start.is_none() {
                    word_start = Some(index)
                }
            } else {
                if !token.is_empty() {
                    let context = format!(
                        "{}[MASK]{}",
                        &text[..word_start
                            .ok_or_eyre("That's weird cuz it's probably should been")?],
                        &text[index..]
                    );
                    result.push_str(&self.process_word(&token, &context));
                    word_start = None
                }
                token.clear();
                result.push(ch);
            }
        }

        if !token.is_empty() {
            let context = format!(
                "{}[MASK]{}",
                &text[..word_start.ok_or_eyre("That's weird cuz it's probably should been")?],
                &text[text.len()..]
            );
            result.push_str(&self.process_word(&token, &context));
        }

        Ok(result)
    }

    pub fn generate_deletes(word: &str) -> HashSet<String> {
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

    pub async fn try_remote(&self, remote: &Url, text: &str) -> color_eyre::Result<String> {
        let text = IncomingText {
            text: text.to_string(),
        };
        let fixed = self
            .client
            .post(remote.clone())
            .json(&text)
            .send()
            .await?
            .error_for_status()?;

        let fixed: IncomingText = fixed.json().await?;
        Ok(fixed.text)
    }

    fn process_word(&self, word: &str, context_with_mask: &str) -> String {
        if !word.chars().all(|c| c.is_alphabetic()) {
            return word.to_string();
        }

        let is_all_caps = word.chars().count() > 1 && word.chars().all(|c| c.is_uppercase());
        let is_capitalized = word.chars().next().is_some_and(|c| c.is_uppercase());
        if !is_all_caps && word.chars().skip(1).any(|c| c.is_uppercase()) {
            return word.to_string();
        }
        let fixed = self.lookup(word, context_with_mask);
        if is_all_caps {
            fixed.to_uppercase()
        } else if is_capitalized {
            let mut chars = fixed.chars();
            let first = chars.next().unwrap_or_default();
            format!("{}{}", first.to_uppercase(), chars.as_str())
        } else {
            fixed
        }
    }

    /// Fixing one word
    fn lookup(&self, word: &str, context_with_mask: &str) -> String {
        let lower = word.to_lowercase();
        if let Some(&id) = self.exact.get(&lower) {
            let freq = self.entries[id].1;
            if freq > 1_000_000 {
                return word.to_string();
            }
        }

        let is_suspicios = self.nn.is_some() && self.exact.contains_key(&lower);
        let best_ids = self.filter_candidates(&lower, is_suspicios);
        let words: Vec<String> = best_ids
            .iter()
            .map(|&id| self.entries[id].0.clone())
            .collect();
        let returning_word = match best_ids.len() {
            0 => word.to_string(),
            1 => words[0].clone(),
            _ => match &self.nn {
                Some(nn) => nn
                    .pick_best(context_with_mask, &words)
                    .unwrap_or_else(|err| {
                        error!("Error with ai: {err}");
                        words[0].clone()
                    }),
                None => self.best_by_frequency(&best_ids),
            },
        }; // Omagad if i make that &str i should rewrite half of function, if i do String it's .clone() everywhere
        returning_word
    }

    fn filter_candidates(&self, lower: &str, is_suspicious: bool) -> Vec<usize> {
        let mut candidates: HashSet<usize> = HashSet::new();
        for del in Self::generate_deletes(&lower) {
            if let Some(ids) = self.deletes.get(&del) {
                candidates.extend(ids)
            }
        }

        self.sort_to_best_ids(candidates, is_suspicious, lower)
    }

    fn best_by_frequency(&self, ids: &[usize]) -> String {
        let mut best_freq = 0;
        let mut best_word = "".to_string();
        for id in ids {
            let (cand, freq) = &self.entries[*id];
            if freq > &best_freq {
                best_freq = *freq;
                best_word = cand.to_string();
            }
        }
        best_word
    }

    fn sort_to_best_ids(
        &self,
        candidates: HashSet<usize>,
        is_suspicious: bool,
        lower: &str,
    ) -> Vec<usize> {
        let mut best_dist = usize::MAX;
        let mut best_ids = Vec::new();
        for id in candidates {
            let (cand, _) = &self.entries[id];
            let dist = Self::damerau_levenshtein(&lower, cand);
            if !is_suspicious {
                if dist > 2 {
                    continue;
                }

                if dist < best_dist {
                    best_ids.clear();
                    best_dist = dist;
                    best_ids.push(id);
                } else if dist == best_dist {
                    best_ids.push(id);
                }
            } else {
                if dist == 1 || dist == 0 {
                    best_ids.push(id);
                }
            }
        }
        best_ids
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
                let cost = if a_chars[i - 1] == b_chars[j - 1] {
                    0
                } else {
                    1
                };
                let top = dp[i - 1][j] + 1;
                let left = dp[i][j - 1] + 1;
                let diag = dp[i - 1][j - 1] + cost;
                dp[i][j] = top.min(left).min(diag);
                if i > 1
                    && j > 1
                    && a_chars[i - 1] == b_chars[j - 2]
                    && a_chars[i - 2] == b_chars[j - 1]
                {
                    dp[i][j] = dp[i][j].min(dp[i - 2][j - 2] + 1);
                }
            }
        }
        dp[n][m]
    }
}

impl From<EngineConstructor<'_>> for Engine {
    fn from(value: EngineConstructor) -> Self {
        let text = value.dictionary.trim_start_matches('\u{FEFF}');
        let lines = text.lines();
        let mut entries: Vec<(String, u64)> = Vec::new();
        let mut exact: HashMap<String, usize> = HashMap::new();
        let mut deletes: HashMap<String, Vec<usize>> = HashMap::new();
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(3))
            .build()
            .unwrap_or_default();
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
                    warn!("Word {word} does not have freq, skipping");
                    continue;
                }
            };
            let id = entries.len();
            entries.push((word.clone(), freq));
            for del in Self::generate_deletes(&word) {
                deletes.entry(del).or_default().push(id);
            }
            exact.insert(word, id);
        }
        let nn = Nn::new().ok();
        Self {
            entries,
            exact,
            deletes,
            nn,
            remote: value.remote,
            client,
        }
    }
}

// Next section names "Test" and you can't believe what will there...
// 1
// 2
// 3
// 4 (Not yet)
// 5
// 6 (not yet too)
// 7
// 8
// 9
// 0
// HERE TESTS!!!!!

// Umm actually now there is nothing
