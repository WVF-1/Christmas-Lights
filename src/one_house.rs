#![allow(dead_code)]

use crate::bulb::*;
use crate::draw::*;
use crate::house::House;
use crate::palette::*;
use crate::scene::*;
use plotters::prelude::*;
use crate::tree::Tree;

pub fn run() {
    std::fs::create_dir_all("out").unwrap();

    let classic = [BulbColor::Red, BulbColor::WarmWhite, BulbColor::PineGreen];
    let house = House::new(1, "Maple Lane 1", &classic);
    let tree = Tree::new(0.0, 0.0, 9.0, 2.6, &[BulbColor::SoftPink, BulbColor::BabyBlue, BulbColor::WarmWhite], 40);

    // Traits at work: one function, two very different types.
    fn describe(name: &str, thing: &dyn Illuminated) {
        println!("{name:<14} -> {} bulbs", thing.bulb_count());
    }
    describe("house", &house);
    describe("tree", &tree);
    for s in &house.strings {
        println!("  string '{}' owns {} bulbs", s.label, s.len());
    }

    fig_roofline(&house);
    fig_palette();
    fig_tree(&tree);
    println!("saved 3 figures to out/");
}

fn fig_roofline(house: &House) {
    let (w, h) = (1000u32, 720u32);
    let root = BitMapBackend::new("out/01_roofline_bulb_layout.png", (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, "Roofline Bulb Layout");
    let xf = Xform { ox: 225.0, oy: 130.0, s: 55.0, h: h as i32 };
    let levels = on_levels(&house.bulbs());
    draw_house(&root, &xf, house, &levels, 5);
    label(&root, "20 roofline bulbs", (xf.px(5.0, 8.2).0 + 60, xf.px(5.0, 8.2).1 - 40), 22, WARM);
    label(&root, "12 eave bulbs", (40, xf.px(0.0, 4.6).1 - 12), 22, SILVER);
    label(&root, "32 bulbs, 2 strings, 1 owner", (32, 670), 22, SILVER);
    root.present().unwrap();
}

fn fig_palette() {
    let (w, h) = (1000u32, 520u32);
    let root = BitMapBackend::new("out/02_holiday_bulb_palette.png", (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, "Holiday Bulb Palette");
    label(&root, "enum BulbColor: six bulb variants", (32, 90), 22, SILVER);
    for (i, c) in BulbColor::ALL.iter().enumerate() {
        let x = 100 + 160 * i as i32;
        glow(&root, (x, 200), c.rgb(), 1.0, 28);
        label(&root, c.name(), (x - 55, 270), 20, WARM);
    }
    label(&root, "the rest of the scene", (32, 340), 22, SILVER);
    let rest = [
        ("Night navy", NIGHT),
        ("Pine green", PINE),
        ("Gold", GOLD),
        ("Icy silver", SILVER),
        ("Cranberry", CRANBERRY),
    ];
    for (i, (name, c)) in rest.iter().enumerate() {
        let x = 60 + 185 * i as i32;
        root.draw(&Rectangle::new([(x, 385), (x + 80, 445)], c.filled())).unwrap();
        root.draw(&Rectangle::new([(x, 385), (x + 80, 445)], WARM.mix(0.5).stroke_width(1))).unwrap();
        label(&root, name, (x, 455), 18, WARM);
    }
    root.present().unwrap();
}

fn fig_tree(tree: &Tree) {
    let (w, h) = (800u32, 900u32);
    let root = BitMapBackend::new("out/03_tree_light_spiral.png", (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, "Tree Light Spiral");
    let xf = Xform { ox: 400.0, oy: 120.0, s: 70.0, h: h as i32 };
    let levels = on_levels(&tree.bulbs());
    draw_tree(&root, &xf, tree, &levels, 6);
    label(&root, "40 garland bulbs + one gold star", (32, 850), 22, SILVER);
    root.present().unwrap();
}