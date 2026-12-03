# Advent of Code 2026 (Rust)

Write your solution in `src/days/dayNN.rs` (fill in `part1` / `part2`), then:

| Command | What it does |
| --- | --- |
| `cargo d 3` | Run day 3 on `inputs/day03.txt` |
| `cargo d 3 e` | Run day 3 on the `EXAMPLE` string in `src/days/day03.rs` |
| `cargo d all` | Run every day that has an input file |
| `cargo test day03` | Run day 3's tests |
| `cargo run -- 3` | Debug build (slower, better for stepping through) |

`part1` / `part2` can return anything printable: a number, a `String`, etc.

## Inputs

Paste your input into `inputs/dayNN.txt` (e.g. `inputs/day03.txt`). Or let it download
automatically: copy the `session` cookie from adventofcode.com (browser dev tools →
Application → Cookies) into a file named `.session` in this folder. Both are
git-ignored, since AoC asks that inputs stay private.

## Helpers (`src/utils.rs`, already imported in every day)

- `ints(s)`: every integer in a string, negatives included
- `grid(s)`: input as `Vec<Vec<char>>`, indexed `grid[row][col]`
- `DIRS4`, `DIRS8`, `step(r, c, dir, rows, cols)`: grid neighbours
- `HashMap`, `HashSet`, `VecDeque`, `BinaryHeap`, `Reverse`, … from std

Release builds still panic on integer overflow, so a too-small integer type fails loudly.

## Zed

Open the folder with `zed .`. With a day file open:

| Shortcut | Task |
| --- | --- |
| `cmd-alt-r` | Run this day on your input |
| `cmd-alt-e` | Run this day on `EXAMPLE` |
| `cmd-alt-u` | Run this day's tests |

The same tasks are in `task: spawn` (`alt-shift-t`). Tests also get a ▶ button in
the gutter. rust-analyzer shows clippy hints as you type and formats on save.
