#[derive(Debug)]
struct BulbString { label: String, bulbs: Vec<u32> }
struct House { name: String, strings: Vec<BulbString> }
fn main() {
    let spare = BulbString { label: "spare".to_string(), bulbs: vec![0; 10] };
    let mut oak = House { name: "Oak Street".to_string(), strings: Vec::new() };
    let mut elm = House { name: "Elm Street".to_string(), strings: Vec::new() };
    oak.strings.push(spare); // spare moves into Oak Street.
    elm.strings.push(spare); // Intentional compiler error: use after move.
    println!("{} and {}", oak.name, elm.name);
}
