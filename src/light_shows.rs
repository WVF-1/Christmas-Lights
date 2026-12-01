#![allow(dead_code)]

use crate::bulb::*;
use crate::draw::*;
use crate::house::House;
use crate::palette::*;
use crate::scene::*;
use plotters::prelude::*;
use crate::shows::*;
use crate::tree::Tree;

pub fn run() {
    std::fs::create_dir_all("out").unwrap();

    let house = House::new(1, "Maple Lane 1", &[BulbColor::Red, BulbColor::WarmWhite, BulbColor::PineGreen]);
    let tree = Tree::new(13.4, 0.0, 9.0, 2.6, &[BulbColor::SoftPink, BulbColor::BabyBlue, BulbColor::WarmWhite], 40);

    // Trait objects: a Vec of different show types, all used through the same interface.
    let lineup: Vec<(Box<dyn LightShow>, Vec<u32>, &str, &str)> = vec![
        (Box::new(Twinkle), vec![0, 1, 2, 3, 4], "Twinkle Show Frames", "out/04_twinkle_show_frames.png"),
        (Box::new(Chase), vec![0, 1, 2, 3, 4], "Chase Show Frames", "out/05_chase_show_frames.png"),
        (Box::new(Fade), vec![0, 2, 4, 6, 8], "Fade Show Frames", "out/06_fade_show_frames.png"),
    ];

    for (show, ts, title_text, path) in &lineup {
        filmstrip(show.as_ref(), ts, title_text, path, &house, &tree);
        println!("{:<8} -> {}", show.name(), path);
    }

    // The Shimmer show is defined for Notebook 3's street; peek at its numbers here.
    let tree_colors: Vec<BulbColor> = tree.bulbs().iter().map(|b| b.color).collect();
    let peak = frames(&Shimmer, &tree_colors, &[0, 20])
        .iter()
        .map(|f| f.iter().cloned().fold(0.0f32, f32::max))
        .collect::<Vec<_>>();
    println!("Shimmer peak brightness at t=0 and t=20: {:?}", peak);
}

fn filmstrip(show: &dyn LightShow, ts: &[u32], text: &str, path: &str, house: &House, tree: &Tree) {
    let (w, h) = (1900u32, 330u32);
    let root = BitMapBackend::new(path, (w, h)).into_drawing_area();
    root.fill(&NIGHT).unwrap();
    title(&root, text);

    let (_, strip) = root.split_vertically(62);
    let panels = strip.split_evenly((1, ts.len()));

    let house_colors: Vec<BulbColor> = house.bulbs().iter().map(|b| b.color).collect();
    let tree_colors: Vec<BulbColor> = tree.bulbs().iter().map(|b| b.color).collect();
    let house_frames = frames(show, &house_colors, ts);
    let tree_frames = frames(show, &tree_colors, ts);

    for (k, panel) in panels.iter().enumerate() {
        let (pw, ph) = panel.dim_in_pixel();
        let xf = Xform { ox: 40.0, oy: 48.0, s: (pw as f32 - 80.0) / 16.6, h: ph as i32 };
        draw_house(panel, &xf, house, &house_frames[k], 4);
        draw_tree(panel, &xf, tree, &tree_frames[k], 4);
        label(panel, &format!("frame {}", ts[k]), (pw as i32 / 2 - 40, ph as i32 - 34), 20, SILVER);
    }
    root.present().unwrap();
}