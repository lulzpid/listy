use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceId {
    Rss,
    Assetnote,
    XTrends,
}

#[derive(Debug, Clone)]
pub struct RawTerm {
    pub text: String,
    pub source: SourceId,
    pub observed_at: DateTime<Utc>,
}
