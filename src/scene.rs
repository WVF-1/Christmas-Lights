use crate::bulb::Illuminated;
use crate::draw::*;
use crate::house::House;
use crate::tree::Tree;

/// Draw a house; `b` holds one brightness per bulb, in the same order as `house.bulbs()`.
pub fn draw_house(area: &Area, xf: &Xform, house: &House, b: &[f32], r: i32) {
    house_body(area, xf);
    for (bulb, &br) in house.bulbs().iter().zip(b) {
        glow(area, xf.px(bulb.x, bulb.y), bulb.color.rgb(), br, r);
    }
}

pub fn draw_tree(area: &Area, xf: &Xform, tree: &Tree, b: &[f32], r: i32) {
    tree_body(area, xf, tree.cx, tree.y0, tree.height, tree.half_w);
    let bulbs = tree.bulbs();
    let last = bulbs.len() - 1;
    for (i, (bulb, &br)) in bulbs.iter().zip(b).enumerate() {
        let radius = if i == last { r * 2 } else { r };
        glow(area, xf.px(bulb.x, bulb.y), bulb.color.rgb(), br, radius);
    }
}

pub fn on_levels(items: &[&crate::bulb::Bulb]) -> Vec<f32> {
    items.iter().map(|b| if b.on { 1.0 } else { 0.0 }).collect()
}