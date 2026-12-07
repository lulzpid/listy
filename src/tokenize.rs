use crate::config::TokenizeCfg;
use std::collections::HashSet;

const STOPWORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "of", "to", "in", "on", "for", "is", "are", "was", "were",
    "with", "at", "by", "from", "as", "it", "its", "that", "this", "be", "has", "have",
];

pub fn default_stopwords() -> HashSet<String> {
    STOPWORDS.iter().map(|s| s.to_string()).collect()
}

fn clean(input: &str) -> String {
    input
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { ' ' })
        .collect()
}

pub fn tokenize(title: &str, cfg: &TokenizeCfg, stopwords: &HashSet<String>) -> Vec<String> {
    let cleaned = clean(title);
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push = |s: String, out: &mut Vec<String>| {
        if !s.is_empty() && seen.insert(s.clone()) {
            out.push(s);
        }
    };

    for token in cleaned.split_whitespace() {
        let lower = token.to_lowercase();
        if lower.len() >= cfg.min_len && !stopwords.contains(&lower) {
            if cfg.keep_case && token != lower {
                push(lower, &mut out);
                push(token.to_string(), &mut out);
            } else {
                push(lower, &mut out);
            }
        }
    }

    let slug = cleaned
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    push(slug, &mut out);

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TokenizeCfg;
    use std::collections::HashSet;

    fn cfg(min_len: usize, keep_case: bool) -> TokenizeCfg {
        TokenizeCfg { min_len, keep_case }
    }

    fn sw(words: &[&str]) -> HashSet<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn splits_on_stripped_punctuation() {
        let t = tokenize("foo/bar baz!", &cfg(3, false), &sw(&[]));
        assert!(t.contains(&"foo".into()) && t.contains(&"bar".into()) && t.contains(&"baz".into()));
    }

    #[test]
    fn drops_short_and_stopwords_from_tokens_but_keeps_slug() {
        let t = tokenize("The New API", &cfg(3, false), &sw(&["the"]));
        assert!(!t.contains(&"the".into()));
        assert!(t.contains(&"the-new-api".into()));
        assert!(t.contains(&"new".into()) && t.contains(&"api".into()));
    }

    #[test]
    fn non_ascii_does_not_panic() {
        let t = tokenize("Café ☕ Zürich", &cfg(3, false), &sw(&[]));
        assert!(t.iter().all(|s| s.chars().all(|c| c.is_ascii())));
    }

    #[test]
    fn keep_case_emits_original_variant() {
        let t = tokenize("Login", &cfg(3, true), &sw(&[]));
        assert!(t.contains(&"login".into()) && t.contains(&"Login".into()));
    }
}
