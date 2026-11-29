# season-sim

A fast Monte Carlo football league season simulator written in Rust. It estimates final table standings, expected points, average placement, title odds, European qualification spots, and relegation probabilities by simulating the remainder of a league season thousands of times.

## How It Works

1. **Empirical Scoreline Distribution** — Builds a probability distribution of exact match scorelines (`home_goals:away_goals`) from historical match data (`results_distribution.csv`).
2. **League State Initialization** — Loads the list of teams (`teams_*.csv`), matches already played (`results_*.csv`), and remaining fixtures (`fixtures_*.csv`).
3. **Monte Carlo Simulation** — Runs `N` full-season iterations (`100,000` by default):
   - Samples scorelines for every remaining fixture using the empirical distribution.
   - Awards standard league points (`3` for a win, `1` for a draw, `0` for a loss) and applies any configured point deductions.
   - Sorts the final league table by points and goal difference.
4. **Aggregated Projections** — Computes expected values across all simulations and outputs them both to the terminal and to `results.csv`.

## Tracked Metrics

For each club, the simulator calculates:
- **Expected Points** & **Goal Difference** (`goals_for`, `goals_against`)
- **Average Final Placement**
- **Champion** probability
- **Top 2 / Top 4 / Top 5** finish probabilities (`%`)
- **Relegation** probability (`%`, positions 16 and below)

## Included Datasets

The repository comes with ready-to-run CSV datasets inside `monte_carlo/`:
- **PKO BP Ekstraklasa** (`teams_ekstraklasa.csv`, `results_ekstraklasa.csv`, `fixtures_ekstraklasa.csv`)
- **Premier League** (`teams_premier_league.csv`, `results_premier_league.csv`, `fixtures_premier_league.csv`)
- **Historical Scoreline Sample** (`results_distribution.csv` — ~900 matches used to model score probabilities)

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (uses Rust 2024 edition)

### Running the Simulation

```bash
cd monte_carlo
cargo run --release
```

> **Tip:** Running with `--release` significantly speeds up the `100,000` simulation iterations.

### Switching Leagues or Simulation Count

To switch between Ekstraklasa, Premier League, or your own custom CSV files, edit the file paths and `N` constant at the top of `monte_carlo/src/main.rs`:

```rust
let result_path: String = "results_ekstraklasa.csv".to_string();
let result_distribution_path: String = "results_distribution.csv".to_string();
let fixtures_path: String = "fixtures_ekstraklasa.csv".to_string();
let teams_path: String = "teams_ekstraklasa.csv".to_string();
const N: i32 = 100000;
```

## CSV Input Formats

| File | Columns |
| :--- | :--- |
| `teams_*.csv` | `team_name` |
| `fixtures_*.csv` | `home_team,away_team` |
| `results_*.csv` / `results_distribution.csv` | `home_team,away_team,home_goals,away_goals` |

Simulation results are automatically exported to `monte_carlo/results.csv`.

## Project Structure

```text
monte_carlo/
├── Cargo.toml
├── src/
│   ├── main.rs          # Simulation loop, table sorting, and console summary
│   ├── functions.rs     # Score distribution builder, RNG match sampler, points logic
│   ├── struct_file.rs   # Data models (Team, Fixture, Result, FinalResults)
│   ├── csv_reader.rs    # CSV parsers for teams, fixtures, and match results
│   └── csv_writer.rs    # Exports aggregated probabilities to results.csv
└── *.csv                # League datasets and output files
```
