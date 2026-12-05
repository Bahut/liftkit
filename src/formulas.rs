//! Pure math: no I/O, easy to test.

use crate::error::{Error, Result};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sex {
    Male,
    Female,
}

impl FromStr for Sex {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "m" | "male" | "pria" => Ok(Sex::Male),
            "f" | "female" | "wanita" => Ok(Sex::Female),
            _ => Err(Error::Invalid {
                what: "sex (use m or f)",
                value: s.into(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Activity {
    Sedentary,
    Light,
    Moderate,
    Active,
    VeryActive,
}

impl Activity {
    pub fn factor(self) -> f64 {
        match self {
            Activity::Sedentary => 1.2,
            Activity::Light => 1.375,
            Activity::Moderate => 1.55,
            Activity::Active => 1.725,
            Activity::VeryActive => 1.9,
        }
    }
}

impl FromStr for Activity {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "sedentary" => Ok(Activity::Sedentary),
            "light" => Ok(Activity::Light),
            "moderate" => Ok(Activity::Moderate),
            "active" => Ok(Activity::Active),
            "very" | "veryactive" => Ok(Activity::VeryActive),
            _ => Err(Error::Invalid {
                what: "activity (sedentary|light|moderate|active|very)",
                value: s.into(),
            }),
        }
    }
}

/// US Navy body-fat estimate. All lengths in centimetres. `hip` is required for women.
pub fn navy_body_fat(
    sex: Sex,
    height: f64,
    waist: f64,
    neck: f64,
    hip: Option<f64>,
) -> Result<f64> {
    if height <= 0.0 || waist <= 0.0 || neck <= 0.0 {
        return Err(Error::Invalid {
            what: "measurement (must be > 0)",
            value: "0".into(),
        });
    }
    let bf = match sex {
        Sex::Male => {
            let d = waist - neck;
            if d <= 0.0 {
                return Err(Error::Invalid {
                    what: "waist (must be larger than neck)",
                    value: waist.to_string(),
                });
            }
            495.0 / (1.0324 - 0.19077 * d.log10() + 0.15456 * height.log10()) - 450.0
        }
        Sex::Female => {
            let hip = hip.ok_or(Error::Missing("hip"))?;
            let d = waist + hip - neck;
            if d <= 0.0 {
                return Err(Error::Invalid {
                    what: "measurements",
                    value: d.to_string(),
                });
            }
            495.0 / (1.29579 - 0.35004 * d.log10() + 0.22100 * height.log10()) - 450.0
        }
    };
    Ok(bf.clamp(2.0, 60.0))
}

/// Estimated one-rep max. Returns (epley, brzycki).
pub fn one_rep_max(weight: f64, reps: u32) -> Result<(f64, f64)> {
    if weight <= 0.0 {
        return Err(Error::Invalid {
            what: "weight",
            value: weight.to_string(),
        });
    }
    if reps == 0 || reps > 30 {
        return Err(Error::Invalid {
            what: "reps (1-30)",
            value: reps.to_string(),
        });
    }
    let epley = weight * (1.0 + reps as f64 / 30.0);
    let brzycki = weight * 36.0 / (37.0 - reps as f64);
    Ok((epley, brzycki))
}

/// Average of both formulas, rounded to 0.1.
pub fn est_1rm(weight: f64, reps: u32) -> Result<f64> {
    let (e, b) = one_rep_max(weight, reps)?;
    Ok(((e + b) / 2.0 * 10.0).round() / 10.0)
}

/// Mifflin-St Jeor basal metabolic rate (kcal/day).
pub fn bmr(sex: Sex, weight: f64, height: f64, age: u32) -> f64 {
    let base = 10.0 * weight + 6.25 * height - 5.0 * age as f64;
    match sex {
        Sex::Male => base + 5.0,
        Sex::Female => base - 161.0,
    }
}

pub fn tdee(sex: Sex, weight: f64, height: f64, age: u32, activity: Activity) -> f64 {
    bmr(sex, weight, height, age) * activity.factor()
}

/// Progressive overload: if you hit the top of the rep range, add weight, else keep it.
pub fn next_weight(weight: f64, reps_done: u32, max_reps: u32, step: f64) -> f64 {
    if reps_done >= max_reps {
        weight + step
    } else {
        weight
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn navy_male_reasonable() {
        let bf = navy_body_fat(Sex::Male, 175.0, 85.0, 38.0, None).unwrap();
        assert!(bf > 10.0 && bf < 25.0, "got {bf}");
    }

    #[test]
    fn navy_female_needs_hip() {
        assert_eq!(
            navy_body_fat(Sex::Female, 165.0, 72.0, 32.0, None),
            Err(Error::Missing("hip"))
        );
        assert!(navy_body_fat(Sex::Female, 165.0, 72.0, 32.0, Some(98.0)).is_ok());
    }

    #[test]
    fn navy_rejects_waist_smaller_than_neck() {
        assert!(navy_body_fat(Sex::Male, 175.0, 35.0, 40.0, None).is_err());
    }

    #[test]
    fn one_rm_single_rep_is_weight_ish() {
        let (e, b) = one_rep_max(100.0, 1).unwrap();
        assert!(close(e, 103.3, 0.1));
        assert!(close(b, 100.0, 0.01));
    }

    #[test]
    fn one_rm_rejects_bad_reps() {
        assert!(one_rep_max(100.0, 0).is_err());
        assert!(one_rep_max(100.0, 31).is_err());
    }

    #[test]
    fn tdee_mifflin() {
        // 80kg, 175cm, 25y male: 10*80 + 6.25*175 - 125 + 5 = 1773.75
        assert!(close(bmr(Sex::Male, 80.0, 175.0, 25), 1773.75, 0.01));
        assert!(close(
            tdee(Sex::Male, 80.0, 175.0, 25, Activity::Moderate),
            1773.75 * 1.55,
            0.01
        ));
    }

    #[test]
    fn overload() {
        assert_eq!(next_weight(60.0, 12, 12, 2.5), 62.5);
        assert_eq!(next_weight(60.0, 10, 12, 2.5), 60.0);
    }

    #[test]
    fn parse_enums() {
        assert_eq!("M".parse::<Sex>().unwrap(), Sex::Male);
        assert!("x".parse::<Sex>().is_err());
        assert_eq!("very".parse::<Activity>().unwrap(), Activity::VeryActive);
    }
}
