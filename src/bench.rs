use crate::shows::LightShow;
use crate::street::*;
use rayon::prelude::*;
use std::hint::black_box;
use std::time::Instant;

pub struct BenchRow {
    pub n: usize,
    pub lit_aos: f64, // nanoseconds per bulb
    pub lit_soa: f64,
    pub upd_aos: f64,
    pub upd_soa: f64,
}

/// Best of three trials, reported as nanoseconds per bulb per pass.
fn ns_per_bulb<F: FnMut()>(n: usize, reps: usize, mut f: F) -> f64 {
    f(); // warm up
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t0 = Instant::now();
        for _ in 0..reps {
            f();
        }
        best = best.min(t0.elapsed().as_secs_f64() / reps as f64);
    }
    best * 1e9 / n as f64
}

pub fn layout_benchmark(base: &[BulbAos], shows: &[Box<dyn LightShow>], show_of: &[u8]) -> Vec<BenchRow> {
    let sizes = [1_000usize, 10_000, 100_000, 1_000_000, 4_000_000];
    sizes
        .iter()
        .map(|&n| {
            let mut aos = replicate(base, n);
            let mut soa = StreetSoA::from_aos(&aos);
            let reps = (20_000_000 / n).max(3);
            let lit_aos = ns_per_bulb(n, reps, || {
                black_box(count_lit_aos(black_box(&aos)));
            });
            let lit_soa = ns_per_bulb(n, reps, || {
                black_box(count_lit_soa(black_box(&soa)));
            });
            let upd_aos = ns_per_bulb(n, reps, || update_aos(&mut aos, shows, show_of, 7));
            let upd_soa = ns_per_bulb(n, reps, || update_soa(&mut soa, shows, show_of, 7));
            println!(
                "n={:>9}  lit pass: AoS {:.3} ns, SoA {:.3} ns | update pass: AoS {:.2} ns, SoA {:.2} ns",
                n, lit_aos, lit_soa, upd_aos, upd_soa
            );
            BenchRow { n, lit_aos, lit_soa, upd_aos, upd_soa }
        })
        .collect()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Compute `frames` frames of the whole street: one thread vs. rayon across frames.
/// Returns (single-thread ms, rayon ms, checksum).
pub fn frames_benchmark(soa: &StreetSoA, shows: &[Box<dyn LightShow>], show_of: &[u8], frames: u32) -> (f64, f64, f64) {
    let mut single = Vec::new();
    let mut parallel = Vec::new();
    let mut checksum = 0.0;
    for _ in 0..5 {
        let t0 = Instant::now();
        checksum = (0..frames).map(|t| frame_sum(soa, shows, show_of, t)).sum::<f64>();
        single.push(t0.elapsed().as_secs_f64() * 1e3);

        let t0 = Instant::now();
        let par = (0..frames).into_par_iter().map(|t| frame_sum(soa, shows, show_of, t)).sum::<f64>();
        parallel.push(t0.elapsed().as_secs_f64() * 1e3);
        assert!((par - checksum).abs() < 1e-6 * checksum.abs().max(1.0), "parallel result differs");
    }
    (median(single), median(parallel), checksum)
}