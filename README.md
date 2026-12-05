<h1 align="center">🏋️ liftkit</h1>
<p align="center">
  <img src="https://img.shields.io/badge/Rust-DEA584?style=for-the-badge&logo=rust&logoColor=black" />
  <img src="https://img.shields.io/badge/dependencies-0-B6FF3B?style=for-the-badge" />
  <img src="https://img.shields.io/badge/tests-22_passing-3DDC84?style=for-the-badge" />
  <img src="https://img.shields.io/badge/license-MIT-blue?style=for-the-badge" />
</p>
<p align="center">
  <a href="https://github.com/Bahut/liftkit/actions/workflows/ci.yml"><img src="https://github.com/Bahut/liftkit/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
</p>
<p align="center">A tiny, <b>zero-dependency</b> command-line toolkit for lifters: body fat, one-rep max, daily calories, plate math, progressive overload and a simple workout log.</p>

I built this while learning Rust, as the command-line sibling of my fitness app [FitApp](https://github.com/Bahut/fitapp). It sticks to the standard library on purpose, so every line shows how Rust itself works.

## Install

```bash
git clone https://github.com/Bahut/liftkit
cd liftkit
cargo install --path .
```

## Usage

```text
$ liftkit bodyfat --sex m --height 175 --waist 85 --neck 38
Estimated body fat: 16.9%

$ liftkit 1rm --weight 80 --reps 8
Epley:   101.3 kg
Brzycki: 99.3 kg
Average: 100.3 kg
  90%  90.3 kg  ...

$ liftkit tdee --sex m --weight 80 --height 175 --age 25 --activity moderate
BMR:         1774 kcal
Maintenance: 2749 kcal
Cut (-500):  2249 kcal
Bulk (+300): 3049 kcal

$ liftkit plates --target 102.5
Per side: 1 x 25 kg + 1 x 15 kg + 1 x 1.25 kg

$ liftkit plan --weight 60 --reps 12
You hit 12/12 reps. Next session: 62.5 kg (+2.5 kg).

$ liftkit log add squat 100 5
Saved: squat 100 kg x 5 (est. 1RM 114.6 kg)
$ liftkit log pr
squat            114.6 kg (est. 1RM)
```

| Command | What it does |
|---|---|
| `bodyfat` | US Navy body-fat estimate (women also need `--hip`) |
| `1rm` | Epley and Brzycki one-rep max plus training percentages |
| `tdee` | Mifflin-St Jeor BMR and maintenance, cut and bulk calories |
| `plates` | Greedy plate calculator for a barbell (`--bar` defaults to 20 kg) |
| `plan` | Progressive overload: add weight when you hit the top of the rep range |
| `log add/list/pr` | CSV workout log; set `LIFTKIT_FILE` to choose where it lives |

## What this project practises

- **Modules and a library crate** (`lib.rs`) shared by a thin binary (`main.rs`).
- **Custom error type** implementing `Display` and `std::error::Error`, with `Result` and the `?` operator everywhere.
- **`FromStr` and enums** for parsing `Sex` and `Activity` from the command line.
- **Pure functions** for the math, so they are trivial to unit test.
- **Iterators and `BTreeMap`** for personal records, `Option` and pattern matching for arguments.
- **File I/O** with `OpenOptions` and the standard library only.
- **22 unit tests**, `clippy` with `-D warnings`, `rustfmt`, and a GitHub Actions CI pipeline.

## Project layout

```text
src/
  main.rs      CLI: argument parsing and output
  lib.rs       exposes the modules
  formulas.rs  body fat, 1RM, TDEE, overload (pure math)
  plates.rs    barbell plate calculator
  log.rs       CSV-backed workout log
  error.rs     error type
```

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Ideas for next steps

- [ ] Subcommand parsing with `clap` and JSON output with `serde`
- [ ] Imperial units (lb, in)
- [ ] Charts of estimated 1RM over time in the terminal
- [ ] A shared Rust core compiled to WebAssembly for the Cloudflare Worker behind FitApp

## Disclaimer

Body-fat and calorie numbers are estimates for tracking trends, not medical advice.

## License

MIT
