# Advent of code projects

## Progress

★★ = both parts, ★ = part 1 only.

| Year | Language | ★★ | ★ only |
|------|----------|----|--------|
| 2023 | Python | 1, 2, 7, 8 | 3, 4, 5, 6 |
| 2024 | Python | 1–15, 17, 18 | 16, 19, 21 |
| 2025 | C++ | 1–6, 9 | 7, 8, 10 |
| 2026 | Rust | 1, 2, 5 | 3, 7, 8, 10, 11 |

## Make day script
`make_day` creates `<year>/day<day>/`, fetches your input with curl into `input.txt` (needs your session cookie in `~/.aoc_session`, since every user gets a different input), saves the example from the puzzle page into `input_small.txt` (the first code block on the page; skipped if the file already has text), and writes `part1`/`part2` from a C++ or Rust template (existing files are never overwritten). It then commits, pushes and opens part 1 in `$EDITOR` (nvim if unset).

Source it so the `cd` into the new directory sticks. The language defaults to `cpp`:

    . ./make_day <year> <day> [cpp|rust]
    . ./make_day 2025 1
    . ./make_day 2026 1 rust

Rust days get a `Cargo.toml` with `part1` and `part2` as two binaries: `cargo run --bin part1`.

## Get inputs on another machine
Inputs are gitignored, so after pulling on another machine run `get_day_input`. It uses the same `~/.aoc_session` cookie and skips days that already have an `input.txt`.

    ./get_day_input              # today
    ./get_day_input 2026 2
    ./get_day_input all          # every day folder missing input.txt

For Powershell (not updated yet):

    .\make_day_ps.ps1 <day>
