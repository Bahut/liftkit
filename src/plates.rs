//! Barbell plate calculator using a greedy algorithm.

use crate::error::{Error, Result};

/// Standard plate set in kg, heaviest first.
pub const PLATES: [f64; 8] = [25.0, 20.0, 15.0, 10.0, 5.0, 2.5, 1.25, 0.5];

#[derive(Debug, PartialEq)]
pub struct PlateLoad {
    /// (plate weight, count) for ONE side of the bar.
    pub per_side: Vec<(f64, u32)>,
    /// Weight that could not be matched with the plates available (kg, total).
    pub leftover: f64,
}

pub fn plates_for(target: f64, bar: f64) -> Result<PlateLoad> {
    if target < bar {
        return Err(Error::Invalid {
            what: "target (lighter than the bar)",
            value: target.to_string(),
        });
    }
    let mut remaining = (target - bar) / 2.0;
    let mut per_side = Vec::new();
    for &p in PLATES.iter() {
        let n = (remaining / p + 1e-9).floor() as u32;
        if n > 0 {
            per_side.push((p, n));
            remaining -= p * n as f64;
        }
    }
    let leftover = if remaining < 1e-6 {
        0.0
    } else {
        (remaining * 2.0 * 100.0).round() / 100.0
    };
    Ok(PlateLoad { per_side, leftover })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hundred_kg_on_olympic_bar() {
        let l = plates_for(100.0, 20.0).unwrap();
        assert_eq!(l.per_side, vec![(25.0, 1), (15.0, 1)]);
        assert_eq!(l.leftover, 0.0);
    }

    #[test]
    fn bar_only() {
        let l = plates_for(20.0, 20.0).unwrap();
        assert!(l.per_side.is_empty());
    }

    #[test]
    fn fractional_load() {
        let l = plates_for(102.5, 20.0).unwrap();
        assert_eq!(l.per_side, vec![(25.0, 1), (15.0, 1), (1.25, 1)]);
        assert_eq!(l.leftover, 0.0);
    }

    #[test]
    fn unreachable_reports_leftover() {
        let l = plates_for(20.3, 20.0).unwrap();
        assert!(l.leftover > 0.0);
    }

    #[test]
    fn lighter_than_bar_is_error() {
        assert!(plates_for(15.0, 20.0).is_err());
    }
}
