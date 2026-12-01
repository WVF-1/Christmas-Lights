#[derive(Debug, Clone)]
struct BulbString { label: String, bulbs: Vec<u32> }
struct House { name: String, strings: Vec<BulbString> }
fn count_bulbs(s: &BulbString) -> usize { s.bulbs.len() }
fn main() {
    let spare = BulbString { label: "spare".to_string(), bulbs: vec![0; 10] };
    let mut oak = House { name: "Oak Street".to_string(), strings: Vec::new() };
    let mut elm = House { name: "Elm Street".to_string(), strings: Vec::new() };
    println!("spare has {} bulbs (borrowed, not moved)", count_bulbs(&spare));
    println!("spare still ours: label = {}", spare.label);
    elm.strings.push(spare.clone());
    oak.strings.push(spare);
    println!("{} owns {} string(s); {} owns {} string(s)", oak.name, oak.strings.len(), elm.name, elm.strings.len());
}
