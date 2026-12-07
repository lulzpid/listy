use std::collections::HashSet;
use std::path::Path;

pub fn compose(
    ranked_dynamic: &[String],
    base_layers: &[Vec<String>],
    keep_case_extra: &[String],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen_lower: HashSet<String> = HashSet::new();

    let mut push_folded = |s: &str, out: &mut Vec<String>| {
        let key = s.to_lowercase();
        if seen_lower.insert(key) {
            out.push(s.to_string());
        }
    };

    for s in ranked_dynamic {
        push_folded(s, &mut out);
    }
    for layer in base_layers {
        for s in layer {
            push_folded(s, &mut out);
        }
    }

    for s in keep_case_extra {
        if !out.iter().any(|existing| existing == s) {
            out.push(s.clone());
        }
    }

    out
}

pub fn write_atomic(path: &Path, lines: &[String]) -> std::io::Result<()> {
    let body = if lines.is_empty() {
        String::new()
    } else {
        let mut s = lines.join("\n");
        s.push('\n');
        s
    };
    let tmp = path.with_extension("listytmp");
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("listy-compose-{}-{}.txt", std::process::id(), tag))
    }

    #[test]
    fn dynamic_ranks_above_base_and_dedupes_across_lists() {
        let dynamic = vec!["a".to_string(), "b".to_string()];
        let base = vec![
            vec!["b".to_string(), "c".to_string()],
            vec!["c".to_string(), "d".to_string()],
        ];
        let out = compose(&dynamic, &base, &[]);
        assert_eq!(out, vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn keep_case_extra_survives_case_insensitive_dedup() {
        let out = compose(&["login".to_string()], &[], &["Login".to_string()]);
        assert_eq!(out, vec!["login", "Login"]);
    }

    #[test]
    fn write_atomic_writes_complete_file() {
        let path = tmp("full");
        write_atomic(&path, &["x".to_string(), "y".to_string()]).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "x\ny\n");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn empty_inputs_write_empty_file_without_panic() {
        let path = tmp("empty");
        write_atomic(&path, &[]).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        let _ = std::fs::remove_file(&path);
    }
}
