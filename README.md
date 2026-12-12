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

To make it quicker to create new days I made a just recepie `newday DAY`, DAY must be something like 01 02 etc.., it auto registers in the mod.rs the day and creates the dayxx.rs file. To extract the example I made a python script at extract_example.py, it uses uv and needs ollama running with gemma4:e2b.

## performance

| day | part | time |
|---|---|---|
| 01 | 1 | 63.401µs   |
| 01 | 2 | 54.046µs   |
| 02 | 1 | 12.96µs    |
| 02 | 2 | 20.401µs   |
| 03 | 1 | 242.849µs  |
| 03 | 2 | 169.57387ms |
| 04 | 1 | 599.824µs  |
| 04 | 2 | 951.23µs   |
| 05 | 1 | 15.421µs   |
| 05 | 2 | 362.048µs  |
| 06 | 1 | 1.000522ms |
| 07 | 1 | 238.794µs  |
| 09 | 1 | 2.042588ms |
| 11 | 1 | 19.689µs   |
| 11 | 2 | 14.533234ms |
