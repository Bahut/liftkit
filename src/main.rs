use liftkit::error::{Error, Result};
use liftkit::formulas::{self, Activity, Sex};
use liftkit::{log, plates};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

const HELP: &str = "\
liftkit - tiny toolkit for lifters (no dependencies)

USAGE:
  liftkit <command> [options]

COMMANDS:
  bodyfat  --sex m|f --height CM --waist CM --neck CM [--hip CM]   US Navy body-fat estimate
  1rm      --weight KG --reps N                                    Estimated one-rep max
  tdee     --sex m|f --weight KG --height CM --age Y --activity L  Daily calories (Mifflin-St Jeor)
  plates   --target KG [--bar KG]                                  Which plates to load (default bar 20)
  plan     --weight KG --reps N [--max-reps N] [--step KG]         Next session weight (progressive overload)
  log add  <exercise> <weight> <reps>                              Save a set
  log list [exercise]                                              Show saved sets
  log pr                                                           Best estimated 1RM per exercise
  help | version

ENV:
  LIFTKIT_FILE   path of the log file (default: ./liftkit.csv)

EXAMPLES:
  liftkit bodyfat --sex m --height 175 --waist 85 --neck 38
  liftkit plates --target 102.5
  liftkit log add squat 100 5
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}\n\nRun `liftkit help` for usage.");
            ExitCode::from(2)
        }
    }
}

/// Parse `--key value` pairs; everything else is a positional argument.
fn parse_flags(args: &[String]) -> (HashMap<String, String>, Vec<String>) {
    let mut flags = HashMap::new();
    let mut pos = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(key) = args[i].strip_prefix("--") {
            if i + 1 < args.len() {
                flags.insert(key.to_string(), args[i + 1].clone());
                i += 2;
                continue;
            }
        }
        pos.push(args[i].clone());
        i += 1;
    }
    (flags, pos)
}

fn req<T: FromStr>(flags: &HashMap<String, String>, key: &'static str) -> Result<T> {
    let raw = flags.get(key).ok_or(Error::Missing(key))?;
    raw.parse::<T>().map_err(|_| Error::Invalid {
        what: key,
        value: raw.clone(),
    })
}

fn opt<T: FromStr>(flags: &HashMap<String, String>, key: &'static str) -> Result<Option<T>> {
    match flags.get(key) {
        None => Ok(None),
        Some(raw) => raw.parse::<T>().map(Some).map_err(|_| Error::Invalid {
            what: key,
            value: raw.clone(),
        }),
    }
}

fn log_path() -> PathBuf {
    std::env::var("LIFTKIT_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("liftkit.csv"))
}

fn run(args: &[String]) -> Result<String> {
    let Some((cmd, rest)) = args.split_first() else {
        return Ok(HELP.to_string());
    };
    let (flags, pos) = parse_flags(rest);

    match cmd.as_str() {
        "help" | "--help" | "-h" => Ok(HELP.to_string()),
        "version" | "--version" | "-V" => Ok(format!("liftkit {}", env!("CARGO_PKG_VERSION"))),

        "bodyfat" => {
            let sex: Sex = req(&flags, "sex")?;
            let bf = formulas::navy_body_fat(
                sex,
                req(&flags, "height")?,
                req(&flags, "waist")?,
                req(&flags, "neck")?,
                opt(&flags, "hip")?,
            )?;
            Ok(format!("Estimated body fat: {bf:.1}%"))
        }

        "1rm" => {
            let weight: f64 = req(&flags, "weight")?;
            let reps: u32 = req(&flags, "reps")?;
            let (e, b) = formulas::one_rep_max(weight, reps)?;
            let mut out = format!(
                "Epley:   {e:.1} kg\nBrzycki: {b:.1} kg\nAverage: {:.1} kg\n\n",
                (e + b) / 2.0
            );
            out.push_str("Training percentages of the average:\n");
            for pct in [95, 90, 85, 80, 75, 70] {
                out.push_str(&format!(
                    "  {pct}%  {:.1} kg\n",
                    (e + b) / 2.0 * pct as f64 / 100.0
                ));
            }
            Ok(out.trim_end().to_string())
        }

        "tdee" => {
            let sex: Sex = req(&flags, "sex")?;
            let weight: f64 = req(&flags, "weight")?;
            let height: f64 = req(&flags, "height")?;
            let age: u32 = req(&flags, "age")?;
            let act: Activity = req(&flags, "activity")?;
            let t = formulas::tdee(sex, weight, height, age, act);
            Ok(format!(
                "BMR:         {:.0} kcal\nMaintenance: {:.0} kcal\nCut (-500):  {:.0} kcal\nBulk (+300): {:.0} kcal",
                formulas::bmr(sex, weight, height, age),
                t,
                t - 500.0,
                t + 300.0
            ))
        }

        "plates" => {
            let target: f64 = req(&flags, "target")?;
            let bar: f64 = opt(&flags, "bar")?.unwrap_or(20.0);
            let load = plates::plates_for(target, bar)?;
            if load.per_side.is_empty() {
                return Ok(format!("Just the {bar} kg bar."));
            }
            let parts: Vec<String> = load
                .per_side
                .iter()
                .map(|(p, n)| format!("{n} x {p} kg"))
                .collect();
            let mut out = format!("Per side: {}", parts.join(" + "));
            if load.leftover > 0.0 {
                out.push_str(&format!(
                    "\nCannot match {:.2} kg with the plates available.",
                    load.leftover
                ));
            }
            Ok(out)
        }

        "plan" => {
            let weight: f64 = req(&flags, "weight")?;
            let reps: u32 = req(&flags, "reps")?;
            let max_reps: u32 = opt(&flags, "max-reps")?.unwrap_or(12);
            let step: f64 = opt(&flags, "step")?.unwrap_or(2.5);
            let next = formulas::next_weight(weight, reps, max_reps, step);
            if next > weight {
                Ok(format!(
                    "You hit {reps}/{max_reps} reps. Next session: {next} kg (+{step} kg)."
                ))
            } else {
                Ok(format!(
                    "{reps}/{max_reps} reps. Stay at {weight} kg until you reach {max_reps} reps."
                ))
            }
        }

        "log" => {
            let path = log_path();
            match pos.first().map(String::as_str) {
                Some("add") => {
                    if pos.len() != 4 {
                        return Err(Error::Usage(
                            "usage: liftkit log add <exercise> <weight> <reps>".into(),
                        ));
                    }
                    let weight: f64 = pos[2].parse().map_err(|_| Error::Invalid {
                        what: "weight",
                        value: pos[2].clone(),
                    })?;
                    let reps: u32 = pos[3].parse().map_err(|_| Error::Invalid {
                        what: "reps",
                        value: pos[3].clone(),
                    })?;
                    let est = formulas::est_1rm(weight, reps)?;
                    let entry = log::Entry {
                        ts: log::now(),
                        exercise: pos[1].clone(),
                        weight,
                        reps,
                    };
                    log::append(&path, &entry)?;
                    Ok(format!(
                        "Saved: {} {weight} kg x {reps} (est. 1RM {est} kg)",
                        pos[1]
                    ))
                }
                Some("list") => {
                    let filter = pos.get(1).map(|s| s.to_lowercase());
                    let entries = log::load(&path)?;
                    let lines: Vec<String> = entries
                        .iter()
                        .filter(|e| {
                            filter
                                .as_ref()
                                .is_none_or(|f| &e.exercise.to_lowercase() == f)
                        })
                        .map(|e| format!("{:<14} {:>7.1} kg x {}", e.exercise, e.weight, e.reps))
                        .collect();
                    if lines.is_empty() {
                        Ok("No sets logged yet.".into())
                    } else {
                        Ok(lines.join("\n"))
                    }
                }
                Some("pr") => {
                    let prs = log::personal_records(&log::load(&path)?);
                    if prs.is_empty() {
                        return Ok("No sets logged yet.".into());
                    }
                    Ok(prs
                        .iter()
                        .map(|(ex, v)| format!("{ex:<14} {v:>7.1} kg (est. 1RM)"))
                        .collect::<Vec<_>>()
                        .join("\n"))
                }
                _ => Err(Error::Usage("usage: liftkit log <add|list|pr>".into())),
            }
        }

        other => Err(Error::Usage(format!("unknown command '{other}'"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn flags_and_positionals() {
        let (f, p) = parse_flags(&s(&["add", "squat", "--bar", "15", "100"]));
        assert_eq!(f["bar"], "15");
        assert_eq!(p, vec!["add", "squat", "100"]);
    }

    #[test]
    fn plates_command() {
        let out = run(&s(&["plates", "--target", "100"])).unwrap();
        assert!(out.contains("1 x 25 kg"));
    }

    #[test]
    fn missing_flag_is_reported() {
        assert_eq!(
            run(&s(&["1rm", "--weight", "80"])),
            Err(Error::Missing("reps"))
        );
    }

    #[test]
    fn unknown_command() {
        assert!(matches!(run(&s(&["nope"])), Err(Error::Usage(_))));
    }

    #[test]
    fn plan_progression() {
        let out = run(&s(&["plan", "--weight", "60", "--reps", "12"])).unwrap();
        assert!(out.contains("62.5"));
    }
}
