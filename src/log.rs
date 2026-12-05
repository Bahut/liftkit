//! Tiny CSV-backed workout log: `unix_ts,exercise,weight,reps`.

use crate::error::{Error, Result};
use crate::formulas::est_1rm;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub ts: u64,
    pub exercise: String,
    pub weight: f64,
    pub reps: u32,
}

impl Entry {
    pub fn to_line(&self) -> String {
        format!(
            "{},{},{},{}",
            self.ts, self.exercise, self.weight, self.reps
        )
    }

    pub fn parse(line: &str) -> Option<Entry> {
        let mut it = line.splitn(4, ',');
        Some(Entry {
            ts: it.next()?.trim().parse().ok()?,
            exercise: it.next()?.trim().to_string(),
            weight: it.next()?.trim().parse().ok()?,
            reps: it.next()?.trim().parse().ok()?,
        })
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn append(path: &Path, entry: &Entry) -> Result<()> {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| Error::Io(e.to_string()))?;
    writeln!(f, "{}", entry.to_line()).map_err(|e| Error::Io(e.to_string()))
}

pub fn load(path: &Path) -> Result<Vec<Entry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|e| Error::Io(e.to_string()))?;
    Ok(text.lines().filter_map(Entry::parse).collect())
}

/// Best estimated 1RM per exercise, sorted by exercise name.
pub fn personal_records(entries: &[Entry]) -> BTreeMap<String, f64> {
    let mut best: BTreeMap<String, f64> = BTreeMap::new();
    for e in entries {
        if let Ok(v) = est_1rm(e.weight, e.reps) {
            let slot = best.entry(e.exercise.to_lowercase()).or_insert(0.0);
            if v > *slot {
                *slot = v;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_line() {
        let e = Entry {
            ts: 100,
            exercise: "squat".into(),
            weight: 100.0,
            reps: 5,
        };
        assert_eq!(Entry::parse(&e.to_line()), Some(e));
    }

    #[test]
    fn parse_ignores_garbage() {
        assert_eq!(Entry::parse("hello"), None);
        assert_eq!(Entry::parse("1,bench,abc,5"), None);
    }

    #[test]
    fn prs_pick_best_per_exercise() {
        let es = vec![
            Entry {
                ts: 1,
                exercise: "Bench".into(),
                weight: 60.0,
                reps: 10,
            },
            Entry {
                ts: 2,
                exercise: "bench".into(),
                weight: 70.0,
                reps: 5,
            },
            Entry {
                ts: 3,
                exercise: "squat".into(),
                weight: 100.0,
                reps: 5,
            },
        ];
        let prs = personal_records(&es);
        assert_eq!(prs.len(), 2);
        assert!(prs["squat"] > prs["bench"]);
    }

    #[test]
    fn file_roundtrip() {
        let dir = std::env::temp_dir().join(format!("liftkit-test-{}", now()));
        let _ = fs::remove_file(&dir);
        let e = Entry {
            ts: 5,
            exercise: "row".into(),
            weight: 50.0,
            reps: 8,
        };
        append(&dir, &e).unwrap();
        append(&dir, &e).unwrap();
        assert_eq!(load(&dir).unwrap().len(), 2);
        let _ = fs::remove_file(&dir);
    }
}
