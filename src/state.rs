use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TermRecord {
    pub term: String,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub hits: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    terms: BTreeMap<String, TermRecord>,
}

impl State {
    pub fn load(path: &Path) -> anyhow::Result<State> {
        let text = std::fs::read_to_string(path)?;
        let state = serde_json::from_str(&text)?;
        Ok(state)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let text = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("listytmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn merge(&mut self, term: &str, observed_at: DateTime<Utc>) {
        let key = term.to_lowercase();
        let record = self.terms.entry(key.clone()).or_insert_with(|| TermRecord {
            term: key,
            first_seen: observed_at,
            last_seen: observed_at,
            hits: 0,
        });
        record.hits += 1;
        if observed_at < record.first_seen {
            record.first_seen = observed_at;
        }
        if observed_at > record.last_seen {
            record.last_seen = observed_at;
        }
    }

    pub fn prune(&mut self, retain_days: u64, now: DateTime<Utc>) {
        let cutoff = now - Duration::days(retain_days as i64);
        self.terms.retain(|_, r| r.last_seen >= cutoff);
    }

    pub fn ranked(&self) -> Vec<String> {
        let mut records: Vec<&TermRecord> = self.terms.values().collect();
        records.sort_by(|a, b| {
            b.last_seen
                .cmp(&a.last_seen)
                .then(b.hits.cmp(&a.hits))
                .then(a.term.cmp(&b.term))
        });
        records.into_iter().map(|r| r.term.clone()).collect()
    }

    pub fn get(&self, term: &str) -> &TermRecord {
        &self.terms[&term.to_lowercase()]
    }

    pub fn get_opt(&self, term: &str) -> Option<&TermRecord> {
        self.terms.get(&term.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    #[test]
    fn merge_counts_each_occurrence() {
        let t0 = Utc::now();
        let mut s = State::default();
        s.merge("api", t0);
        s.merge("api", t0);
        assert_eq!(s.get("api").hits, 2);
    }

    #[test]
    fn ranking_orders_recency_then_hits_then_alpha() {
        let now = Utc::now();
        let old = now - Duration::days(5);
        let mut s = State::default();
        s.merge("newer", now);
        s.merge("beta", old);
        s.merge("beta", old);
        s.merge("beta", old);
        s.merge("zeta", old);
        s.merge("zeta", old);
        s.merge("zeta", old);
        assert_eq!(s.ranked(), vec!["newer", "beta", "zeta"]);
    }

    #[test]
    fn prune_drops_terms_older_than_window() {
        let now = Utc::now();
        let forty_days_ago = now - Duration::days(40);
        let mut s = State::default();
        s.merge("stale", forty_days_ago);
        s.merge("fresh", now);
        s.prune(30, now);
        assert!(s.get_opt("stale").is_none() && s.get_opt("fresh").is_some());
    }

    #[test]
    fn merge_is_case_insensitive() {
        let t0 = Utc::now();
        let mut s = State::default();
        s.merge("Login", t0);
        s.merge("login", t0);
        assert_eq!(s.ranked(), vec!["login"]);
    }

    #[test]
    fn load_rejects_corrupt_file_instead_of_defaulting() {
        let p = std::env::temp_dir().join(format!("listy-state-corrupt-{}.json", std::process::id()));
        std::fs::write(&p, "{ this is not valid json").unwrap();
        assert!(State::load(&p).is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn save_is_atomic_and_roundtrips() {
        let p = std::env::temp_dir().join(format!("listy-state-rt-{}.json", std::process::id()));
        let mut s = State::default();
        s.merge("api", Utc::now());
        s.save(&p).unwrap();
        let loaded = State::load(&p).unwrap();
        assert_eq!(loaded.get("api").hits, 1);
        let _ = std::fs::remove_file(&p);
    }
}
