use std::collections::{HashMap, HashSet};
use std::path::Path;

pub fn compose(
    ranked_dynamic: &[String],
    base_layers: &[Vec<String>],
    keep_case_extra: &[String],
) -> Vec<String> {
    let mut extras_by_lower: HashMap<String, Vec<String>> = HashMap::new();
    for e in keep_case_extra {
        extras_by_lower.entry(e.to_lowercase()).or_default().push(e.clone());
    }

    let mut out: Vec<String> = Vec::new();
    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut emitted: HashSet<String> = HashSet::new();

    let mut push = |s: &str, out: &mut Vec<String>| {
        if emitted.insert(s.to_string()) {
            out.push(s.to_string());
        }
    };

    for s in ranked_dynamic {
        let lower = s.to_lowercase();
        if seen_lower.insert(lower.clone()) {
            push(s, &mut out);
            if let Some(vars) = extras_by_lower.get(&lower) {
                for v in vars {
                    push(v, &mut out);
                }
            }
        }
    }

    for (lower, vars) in &extras_by_lower {
        if !seen_lower.contains(lower) {
            for v in vars {
                push(v, &mut out);
            }
        }
    }

    for layer in base_layers {
        for s in layer {
            let lower = s.to_lowercase();
            if seen_lower.insert(lower) {
                push(s, &mut out);
            }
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
    fn keep_case_variant_sits_in_ranked_region_above_base() {
        let out = compose(
            &["login".to_string()],
            &[vec!["admin".to_string()]],
            &["Login".to_string()],
        );
        assert_eq!(out, vec!["login", "Login", "admin"]);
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
