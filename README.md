# Advent of code 2025

these are my [advent of code](https://adventofcode.com/2026) solutions for 2026 in Rust.

The syntax to run it is

```bash
cargo r -r -q --  01[:1|:2][,02[:1|:2] ...] 
```

if no part is provided both are run.

To make it quicker to create the performance table there is a justfile with a command `table`, it needs a list of days to create the table like

```bash
just table 01 02

```

## performance

| day | part | time |
|---|---|---|
| 01 | 1 | 63.401µs   |
| 01 | 2 | 54.046µs   |
| 02 | 1 | 12.96µs    |
| 02 | 2 | 20.401µs   |
| 04 | 1 | 599.824µs  |
| 04 | 2 | 951.23µs   |
