use plotters::coord::Shift;
use plotters::prelude::*;
use plotters::style::{register_font, FontStyle};

use crate::palette::*;

pub type Area<'a> = DrawingArea<BitMapBackend<'a>, Shift>;

/// plotters needs a font file it can embed. DejaVu ships with most Linux images.
pub fn init_fonts() {
    let load = |paths: &[&str]| -> &'static [u8] {
        let bytes = paths.iter().find_map(|path| std::fs::read(path).ok())
            .unwrap_or_else(|| panic!("font file missing; install DejaVu Sans or Arial"));
        Box::leak(bytes.into_boxed_slice())
    };
    let regular = load(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:/Windows/Fonts/arial.ttf",
        "C:/Windows/Fonts/Arial.ttf",
    ]);
    let bold = load(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "C:/Windows/Fonts/arialbd.ttf",
        "C:/Windows/Fonts/Arial Bold.ttf",
    ]);
    register_font("sans-serif", FontStyle::Normal, regular).ok().unwrap();
    register_font("sans-serif", FontStyle::Bold, bold).ok().unwrap();
}

/// Maps "world" coordinates (y pointing up) to pixels (y pointing down).
#[derive(Clone, Copy)]
pub struct Xform {
    pub ox: f32, // pixel x of world x = 0
    pub oy: f32, // pixels above the bottom edge of world y = 0
    pub s: f32,  // pixels per world unit
    pub h: i32,  // pixel height of the drawing area
}

impl Xform {
    pub fn px(&self, x: f32, y: f32) -> (i32, i32) {
        ((self.ox + x * self.s) as i32, self.h - (self.oy + y * self.s) as i32)
    }
}

pub fn title(area: &Area, text: &str) {
    let style = TextStyle::from(("sans-serif", 38).into_font().style(FontStyle::Bold)).color(&WARM);
    area.draw(&Text::new(text.to_string(), (32, 20), style)).unwrap();
}

pub fn label(area: &Area, text: &str, at: (i32, i32), size: i32, color: RGBColor) {
    let style = TextStyle::from(("sans-serif", size).into_font()).color(&color);
    area.draw(&Text::new(text.to_string(), at, style)).unwrap();
}

/// One glowing bulb. `b` is brightness from 0 (dim) to 1 (full).
pub fn glow(area: &Area, p: (i32, i32), c: RGBColor, b: f32, r: i32) {
    let b = b.clamp(0.0, 1.0);
    if b > 0.3 {
        area.draw(&Circle::new(p, r * 3, c.mix(0.22 * b as f64).filled())).unwrap();
        area.draw(&Circle::new(p, r * 2, c.mix(0.40 * b as f64).filled())).unwrap();
    }
    area.draw(&Circle::new(p, r, c.mix(0.22 + 0.78 * b as f64).filled())).unwrap();
}

pub fn house_body(area: &Area, xf: &Xform) {
    let wall = RGBColor(26, 38, 74);
    let roof = RGBColor(19, 29, 60);
    area.draw(&Rectangle::new([xf.px(0.0, 0.0), xf.px(10.0, 5.0)], wall.filled())).unwrap();
    area.draw(&Polygon::new(vec![xf.px(-0.4, 5.0), xf.px(5.0, 8.2), xf.px(10.4, 5.0)], roof.filled()))
        .unwrap();
    area.draw(&Rectangle::new([xf.px(4.2, 0.0), xf.px(5.8, 2.9)], PINE.filled())).unwrap();
    for x in [1.2f32, 6.8] {
        area.draw(&Rectangle::new([xf.px(x, 1.9), xf.px(x + 2.0, 3.7)], GOLD.mix(0.32).filled()))
            .unwrap();
    }
}

pub fn tree_body(area: &Area, xf: &Xform, cx: f32, y0: f32, height: f32, half_w: f32) {
    let trunk = RGBColor(70, 48, 38);
    area.draw(&Rectangle::new([xf.px(cx - 0.35, y0), xf.px(cx + 0.35, y0 + 0.9)], trunk.filled()))
        .unwrap();
    let tiers = [(1.0f32, 0.0f32, 0.58f32), (0.76, 0.32, 0.82), (0.52, 0.58, 1.0)];
    for (w, from, to) in tiers {
        let pts = vec![
            xf.px(cx - half_w * w, y0 + 0.8 + (height - 0.8) * from),
            xf.px(cx, y0 + 0.8 + (height - 0.8) * to),
            xf.px(cx + half_w * w, y0 + 0.8 + (height - 0.8) * from),
        ];
        area.draw(&Polygon::new(pts, PINE.filled())).unwrap();
    }
}