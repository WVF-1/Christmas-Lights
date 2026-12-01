use crate::bulb::*;
use crate::geom::*;
use crate::palette::BulbColor;

pub struct Tree {
    pub cx: f32,
    pub y0: f32,
    pub height: f32,
    pub half_w: f32,
    pub garland: BulbString,
    pub star: Bulb,
}

impl Tree {
    pub fn new(cx: f32, y0: f32, height: f32, half_w: f32, pattern: &[BulbColor], n: usize) -> Tree {
        let pts = spiral(cx, y0, height, half_w, n, 3.0);
        let garland = BulbString::from_points("garland", &pts, pattern);
        let star = Bulb { x: cx, y: y0 + height + 0.2, color: BulbColor::Gold, on: true };
        Tree { cx, y0, height, half_w, garland, star }
    }
}

impl Illuminated for Tree {
    fn bulbs(&self) -> Vec<&Bulb> {
        let mut all: Vec<&Bulb> = self.garland.bulbs.iter().collect();
        all.push(&self.star); // the star is always the last bulb
        all
    }
}