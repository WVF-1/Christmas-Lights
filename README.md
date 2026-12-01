# Christmas Lights Month: Project 1

**Building Data Together**

A standalone Rust project that carries the three notebook lessons into one Cargo package. It keeps the project outline, learning goals, seeded street, Plotters drawing code, and the original ten required PNG figures. The source is grouped by the same lesson sequence: one house and tree, light shows, then the whole street.

## Requirements

- Rust and Cargo (edition 2021)
- A system font: DejaVu Sans (preferred; it matches the original Linux notebook setup) or Arial
- Python 3, used only for the original loop-based timing comparison in figure 10

## Run

From this project directory:

```sh
cargo run --release -- all
python scripts/python_challenger.py
cargo run --release -- chart
```

The first command writes figures 01-09 and the timing input files to `out/`. The Python helper reads the same generated street CSV and writes its timing. The final Cargo command writes figure 10. Run `cargo run --release -- house`, `shows`, or `street` to rerun an individual lesson's outputs.

## Lesson outline

1. **One House and Its Tree**: structs, the six-color enum, geometry, `Illuminated`, ownership and borrowing, and three figures.
2. **Light Shows**: the `LightShow` trait, trait objects, color matching, iterator-built frames, and three five-frame filmstrips for Twinkle, Chase, and Fade. Shimmer is included for trees and the street.
3. **The Whole Street**: 30 houses, a seeded 25-50% tree share, seeded shows and burnouts, `Result`, AoS versus SoA benchmarks, Rayon, the Python comparison, and four figures.

## Figures

| # | Output | Title |
|---|---|---|
| 1 | `out/01_roofline_bulb_layout.png` | Roofline Bulb Layout |
| 2 | `out/02_holiday_bulb_palette.png` | Holiday Bulb Palette |
| 3 | `out/03_tree_light_spiral.png` | Tree Light Spiral |
| 4 | `out/04_twinkle_show_frames.png` | Twinkle Show Frames |
| 5 | `out/05_chase_show_frames.png` | Chase Show Frames |
| 6 | `out/06_fade_show_frames.png` | Fade Show Frames |
| 7 | `out/07_street_at_night.png` | Street at Night |
| 8 | `out/08_burnouts_by_house.png` | Burnouts by House |
| 9 | `out/09_soa_vs_aos_speed.png` | SoA vs AoS Speed |
| 10 | `out/10_rust_vs_python_speed.png` | Rust vs Python Speed |

`lessons/ownership_bad.rs` is an intentional use-after-move example; compile it directly with `rustc` to see the compiler error. `lessons/ownership_ok.rs` demonstrates borrowing and cloning and compiles with `rustc`.

The benchmark figures depend on the machine running them, so their bar/line values and the figure 10 speed ratios will vary. The seeded street layout and lights remain reproducible. Run commands from the project directory so relative paths resolve to `out/`.
