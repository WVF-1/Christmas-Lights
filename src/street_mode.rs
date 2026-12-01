#![allow(dead_code)]

use crate::bench;
use crate::draw::*;
use crate::palette::*;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use crate::street::*;

const SEED: u64 = 2026;
const FRAMES: u32 = 600;

pub fn run() {
    build();
}

fn build() {
    let (specs, share) = make_street(SEED);
    let n_trees = specs.iter().filter(|s| s.has_tree).count();
    let aos = build_aos(&specs, SEED);
    let mut soa = StreetSoA::from_aos(&aos);
    let shows = all_shows();
    let show_of: Vec<u8> = specs.iter().map(|s| s.show).collect();

    println!("{} houses, {} with trees ({:.0}% drawn from 25-50%)", N_HOUSES, n_trees, share * 100.0);
    println!("{} bulbs in total", soa.len());
    for (k, s) in shows.iter().enumerate() {
        println!("  {:<8} runs on {} houses", s.name(), specs.iter().filter(|h| h.show as usize == k).count());
    }

    // Light the street at frame 17. Burned-out bulbs come back as Err values we collect.
    let failures = light_street(&mut soa, &shows, &show_of, 17);
    println!("{} bulbs burned out; the street kept running", failures.len());

    fig_street(&specs, &soa, n_trees);
    fig_burnouts(&failures);

    let rows = bench::layout_benchmark(&aos, &shows, &show_of);
    fig_layouts(&rows);

    let (single, par, checksum) = bench::frames_benchmark(&soa, &shows, &show_of, FRAMES);
    println!("{} frames x {} bulbs: 1 thread {:.2} ms, rayon ({} threads) {:.2} ms", FRAMES, soa.len(), single, rayon::current_num_threads(), par);
    std::fs::write(
        "out/rust_timing.txt",
        format!("single_ms {single}\nrayon_ms {par}\nchecksum {checksum}\nthreads {}\nframes {FRAMES}\n", rayon::current_num_threads()),
    )
    .unwrap();

    // Hand the street to Python as a CSV so both languages light the same bulbs.
    let mut csv = String::from("house_id,idx,count,color,burned,show,is_tree\n");
    for k in 0..soa.len() {
        csv += &format!(
            "{},{},{},{},{},{},{}\n",
            soa.house_id[k], soa.idx[k], soa.count[k], soa.color[k],
            soa.burned[k] as u8, show_of[soa.house_id[k] as usize], soa.is_tree[k] as u8
        );
    }
    std::fs::write("out/street.csv", csv).unwrap();
}

fn fig_street(specs: &[HouseSpec], soa: &StreetSoA, n_trees: usize) {
    let (w, h) = (2400u32, 640u32);
    let root = BitMapBackend::new("out/07_street_at_night.png", (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, "Street at Night");
    label(&root, &format!("{} houses, {} trees, {} bulbs", N_HOUSES, n_trees, soa.len()), (36, 70), 22, SILVER);

    let xf_for = |id: u32| {
        let (row, col) = (id as usize / 15, id as usize % 15);
        let ground_from_top = if row == 0 { 300 } else { 560 };
        Xform { ox: 30.0 + col as f32 * 158.0, oy: (h as i32 - ground_from_top) as f32, s: 10.0, h: h as i32 }
    };
    for row_y in [300, 560] {
        root.draw(&Rectangle::new([(0, row_y), (w as i32, row_y + 6)], SILVER.mix(0.14).filled())).unwrap();
    }
    for s in specs {
        let xf = xf_for(s.id);
        house_body(&root, &xf);
        if s.has_tree {
            tree_body(&root, &xf, TREE_CX, 0.0, 9.0, 2.6);
        }
        let (px, py) = xf.px(5.0, 0.0);
        label(&root, &format!("{}", s.id + 1), (px - 6, py + 12), 15, SILVER);
    }
    for k in 0..soa.len() {
        let xf = xf_for(soa.house_id[k]);
        let r = if soa.is_tree[k] && soa.idx[k] == soa.count[k] - 1 { 4 } else { 2 };
        glow(&root, xf.px(soa.x[k], soa.y[k]), BulbColor::from_code(soa.color[k]).rgb(), soa.brightness[k], r);
    }
    root.present().unwrap();
}

fn fig_burnouts(failures: &[BulbError]) {
    let mut counts = vec![0u32; N_HOUSES];
    for BulbError::BurnedOut { house, .. } in failures {
        counts[*house as usize] += 1;
    }
    let top = *counts.iter().max().unwrap() + 1;
    let root = BitMapBackend::new("out/08_burnouts_by_house.png", (1400, 640)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    let mut chart = ChartBuilder::on(&root)
        .caption("Burnouts by House", TextStyle::from(("sans-serif", 38).into_font().style(FontStyle::Bold)).color(&WARM))
        .margin(28)
        .x_label_area_size(50)
        .y_label_area_size(70)
        .build_cartesian_2d((0u32..N_HOUSES as u32).into_segmented(), 0u32..top)
        .unwrap();
    chart
        .configure_mesh()
        .disable_x_mesh()
        .axis_style(&SILVER)
        .light_line_style(&SILVER.mix(0.08))
        .bold_line_style(&SILVER.mix(0.16))
        .label_style(("sans-serif", 18).into_font().color(&SILVER))
        .axis_desc_style(("sans-serif", 22).into_font().color(&SILVER))
        .x_desc("house number")
        .y_desc("burned-out bulbs")
        .x_label_formatter(&|v| match v {
            SegmentValue::CenterOf(x) => format!("{}", x + 1),
            _ => String::new(),
        })
        .draw()
        .unwrap();
    chart
        .draw_series(Histogram::vertical(&chart).style(CRANBERRY.filled()).margin(5).data(counts.iter().enumerate().map(|(i, &c)| (i as u32, c))))
        .unwrap();
    root.present().unwrap();
}

fn fig_layouts(rows: &[bench::BenchRow]) {
    let (w, h) = (1800u32, 760u32);
    let root = BitMapBackend::new("out/09_soa_vs_aos_speed.png", (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, "SoA vs AoS Speed");
    let (_, body) = root.split_vertically(90);
    let (left, right) = body.split_horizontally(w / 2);

    let panels = [
        (&left, "One-field pass", rows.iter().map(|r| (r.n as f64, r.lit_aos)).collect::<Vec<_>>(), rows.iter().map(|r| (r.n as f64, r.lit_soa)).collect::<Vec<_>>()),
        (&right, "Many-field pass", rows.iter().map(|r| (r.n as f64, r.upd_aos)).collect::<Vec<_>>(), rows.iter().map(|r| (r.n as f64, r.upd_soa)).collect::<Vec<_>>()),
    ];
    for (area, caption, aos, soa) in panels {
        let top = aos.iter().chain(soa.iter()).map(|p| p.1).fold(0.0, f64::max) * 1.2;
        let mut chart = ChartBuilder::on(area)
            .caption(caption, TextStyle::from(("sans-serif", 28).into_font()).color(&WARM))
            .margin(24)
            .x_label_area_size(55)
            .y_label_area_size(80)
            .build_cartesian_2d((700f64..6_000_000f64).log_scale(), 0f64..top)
            .unwrap();
        chart
            .configure_mesh()
            .axis_style(&SILVER)
            .light_line_style(&SILVER.mix(0.06))
            .bold_line_style(&SILVER.mix(0.14))
            .label_style(("sans-serif", 17).into_font().color(&SILVER))
            .axis_desc_style(("sans-serif", 20).into_font().color(&SILVER))
            .x_desc("bulbs on the street")
            .y_desc("ns per bulb")
            .x_label_formatter(&|v| format!("{:.0e}", v))
            .draw()
            .unwrap();
        for (series, name, c) in [(&aos, "AoS", CANDY_RED), (&soa, "SoA", BABY_BLUE)] {
            chart
                .draw_series(LineSeries::new(series.iter().cloned(), c.stroke_width(4)))
                .unwrap()
                .label(name)
                .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 28, y)], c.stroke_width(4)));
            chart.draw_series(series.iter().map(|&p| Circle::new(p, 6, c.filled()))).unwrap();
        }
        chart
            .configure_series_labels()
            .position(SeriesLabelPosition::UpperLeft)
            .background_style(&NIGHT.mix(0.85))
            .border_style(&SILVER)
            .label_font(("sans-serif", 20).into_font().color(&WARM))
            .draw()
            .unwrap();
    }
    root.present().unwrap();
}

fn read_kv(path: &str) -> std::collections::HashMap<String, f64> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("missing {path}; run the earlier cells first"))
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((it.next()?.to_string(), it.next()?.parse().ok()?))
        })
        .collect()
}

pub fn speed_chart() {
    let rust = read_kv("out/rust_timing.txt");
    let py = read_kv("out/python_timing.txt");
    let bars = [
        ("Python loop", py["python_ms"], GOLD),
        ("Rust, 1 thread", rust["single_ms"], BABY_BLUE),
        ("Rust, rayon", rust["rayon_ms"], PINK),
    ];
    let max = bars.iter().map(|b| b.1).fold(0.0, f64::max);
    let min = bars.iter().map(|b| b.1).fold(f64::MAX, f64::min);
    let lo = 10f64.powf((min.log10() - 1.0).floor());
    let hi = 10f64.powf((max.log10() + 0.8).ceil());

    let root = BitMapBackend::new("out/10_rust_vs_python_speed.png", (1300, 720)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    let mut chart = ChartBuilder::on(&root)
        .caption("Rust vs Python Speed", TextStyle::from(("sans-serif", 38).into_font().style(FontStyle::Bold)).color(&WARM))
        .margin(30)
        .x_label_area_size(20)
        .y_label_area_size(90)
        .build_cartesian_2d(0f64..3f64, (lo..hi).log_scale())
        .unwrap();
    chart
        .configure_mesh()
        .disable_x_mesh()
        .x_labels(0)
        .axis_style(&SILVER)
        .light_line_style(&SILVER.mix(0.06))
        .bold_line_style(&SILVER.mix(0.16))
        .label_style(("sans-serif", 18).into_font().color(&SILVER))
        .axis_desc_style(("sans-serif", 22).into_font().color(&SILVER))
        .y_desc("milliseconds, log scale")
        .draw()
        .unwrap();
    let py_ms = py["python_ms"];
    for (i, (name, ms, c)) in bars.iter().enumerate() {
        let x = i as f64;
        chart.draw_series(std::iter::once(Rectangle::new([(x + 0.12, lo), (x + 0.88, *ms)], c.filled()))).unwrap();
        let centered = |size: i32, col: &'static RGBColor| TextStyle::from(("sans-serif", size).into_font()).color(col).pos(Pos::new(HPos::Center, VPos::Bottom));
        chart.draw_series(std::iter::once(Text::new(format!("{:.1} ms", ms), (x + 0.5, ms * 1.5), centered(26, &WARM)))).unwrap();
        let note = if i == 0 { "baseline".to_string() } else { format!("{:.0}x faster", py_ms / ms) };
        chart.draw_series(std::iter::once(Text::new(note, (x + 0.5, ms * 1.12), centered(20, &SILVER)))).unwrap();
        chart.draw_series(std::iter::once(Text::new(name.to_string(), (x + 0.5, lo * 1.25), centered(24, &NIGHT)))).unwrap();
    }
    root.present().unwrap();
    println!(
        "Python {:.1} ms | Rust 1 thread {:.2} ms ({:.0}x) | Rust rayon {:.2} ms ({:.0}x)",
        py_ms, rust["single_ms"], py_ms / rust["single_ms"], rust["rayon_ms"], py_ms / rust["rayon_ms"]
    );
}