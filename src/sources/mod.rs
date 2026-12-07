use crate::term::{RawTerm, SourceId};

pub mod assetnote;
pub mod rss;
pub mod xtrends;

#[async_trait::async_trait]
pub trait Source: Send + Sync {
    fn id(&self) -> SourceId;
    async fn fetch(&self) -> anyhow::Result<Vec<RawTerm>>;
}

pub async fn fetch_all(sources: &[Box<dyn Source>]) -> Vec<RawTerm> {
    let tasks = sources.iter().map(|s| async move {
        match s.fetch().await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(source = ?s.id(), error = %e, "source failed; skipping");
                Vec::new()
            }
        }
    });
    futures::future::join_all(tasks)
        .await
        .into_iter()
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn raw(text: &str) -> RawTerm {
        RawTerm { text: text.into(), source: SourceId::Rss, observed_at: Utc::now() }
    }

    struct FakeSource {
        out: Option<Vec<RawTerm>>,
    }

    impl FakeSource {
        fn ok(v: Vec<RawTerm>) -> Self {
            Self { out: Some(v) }
        }
        fn err() -> Self {
            Self { out: None }
        }
    }

    #[async_trait::async_trait]
    impl Source for FakeSource {
        fn id(&self) -> SourceId {
            SourceId::Rss
        }
        async fn fetch(&self) -> anyhow::Result<Vec<RawTerm>> {
            match &self.out {
                Some(v) => Ok(v.clone()),
                None => Err(anyhow::anyhow!("boom")),
            }
        }
    }

    #[tokio::test]
    async fn fetch_all_skips_failing_source() {
        let ok = FakeSource::ok(vec![raw("a")]);
        let bad = FakeSource::err();
        let out = fetch_all(&[Box::new(ok), Box::new(bad)]).await;
        assert_eq!(out.len(), 1);
    }
}
