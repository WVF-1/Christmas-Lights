use crate::palette::BulbColor;
use std::f32::consts::TAU;

/// A tiny integer hash. The same arithmetic is repeated in Python in Notebook 3, so both
/// languages "randomly" twinkle in exactly the same way.
pub fn hash16(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 12;
    h & 0xFFFF
}

/// A light show answers one question: how bright is bulb `i` (of `n`) at frame `t`?
/// `Sync` means shows are safe to share across threads (we need that for rayon later).
pub trait LightShow: Sync {
    fn name(&self) -> &'static str;
    fn brightness(&self, i: usize, n: usize, c: BulbColor, t: u32) -> f32;
}

pub struct Twinkle;
pub struct Chase;
pub struct Fade;
pub struct Shimmer;

impl LightShow for Twinkle {
    fn name(&self) -> &'static str {
        "Twinkle"
    }
    fn brightness(&self, i: usize, _n: usize, c: BulbColor, t: u32) -> f32 {
        // `match` on the color enum: the compiler checks that every color is handled.
        let chance: u32 = match c {
            BulbColor::Gold => 52428,      // ~80% of frames bright
            BulbColor::WarmWhite => 39321, // ~60%
            BulbColor::Red | BulbColor::PineGreen | BulbColor::SoftPink | BulbColor::BabyBlue => 32768, // ~50%
        };
        if hash16(i as u32, t) < chance {
            1.0
        } else {
            0.25
        }
    }
}

impl LightShow for Chase {
    fn name(&self) -> &'static str {
        "Chase"
    }
    fn brightness(&self, i: usize, _n: usize, _c: BulbColor, t: u32) -> f32 {
        if (i as u32 + t) % 3 == 0 {
            1.0
        } else {
            0.15
        }
    }
}

impl LightShow for Fade {
    fn name(&self) -> &'static str {
        "Fade"
    }
    fn brightness(&self, i: usize, n: usize, _c: BulbColor, t: u32) -> f32 {
        let phase = t as f32 / 8.0 + i as f32 / n as f32;
        0.1 + 0.9 * (0.5 + 0.5 * (phase * TAU).sin())
    }
}

impl LightShow for Shimmer {
    fn name(&self) -> &'static str {
        "Shimmer"
    }
    fn brightness(&self, i: usize, n: usize, _c: BulbColor, t: u32) -> f32 {
        // A bright band that travels along the string (up the garland, on a tree).
        let pos = (t % 40) as f32 / 40.0;
        let d = i as f32 / n as f32 - pos;
        0.15 + 0.85 * (-(d * d) / 0.01).exp()
    }
}

/// Every frame of a show, built with iterator chains instead of hand-written loops.
pub fn frames(show: &dyn LightShow, colors: &[BulbColor], ts: &[u32]) -> Vec<Vec<f32>> {
    let n = colors.len();
    ts.iter()
        .map(|&t| colors.iter().enumerate().map(|(i, &c)| show.brightness(i, n, c, t)).collect())
        .collect()
}