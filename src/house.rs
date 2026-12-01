use crate::bulb::*;
use crate::geom::*;
use crate::palette::BulbColor;

pub struct House {
    pub id: u32,
    pub name: String,
    pub strings: Vec<BulbString>, // the house owns its strings
}

impl House {
    pub fn new(id: u32, name: &str, pattern: &[BulbColor]) -> House {
        let roof = BulbString::from_points("roofline", &along(&ROOF_PATH, 20), pattern);
        let eave = BulbString::from_points("eave", &along(&EAVE_PATH, 12), pattern);
        House { id, name: name.to_string(), strings: vec![roof, eave] }
    }
}

impl Illuminated for House {
    fn bulbs(&self) -> Vec<&Bulb> {
        self.strings.iter().flat_map(|s| s.bulbs.iter()).collect()
    }
}