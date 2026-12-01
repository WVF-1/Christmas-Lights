use crate::palette::BulbColor;

/// A single bulb: where it sits, what color it is, and whether it is on.
#[derive(Clone, Copy, Debug)]
pub struct Bulb {
    pub x: f32,
    pub y: f32,
    pub color: BulbColor,
    pub on: bool,
}

/// A string of bulbs. It OWNS its bulbs: when the string is dropped, so are they.
#[derive(Clone, Debug)]
pub struct BulbString {
    pub label: String,
    pub bulbs: Vec<Bulb>,
}

impl BulbString {
    /// Place one bulb at each point, cycling through `pattern` for the colors.
    pub fn from_points(label: &str, pts: &[(f32, f32)], pattern: &[BulbColor]) -> BulbString {
        let bulbs = pts
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| Bulb { x, y, color: pattern[i % pattern.len()], on: true })
            .collect();
        BulbString { label: label.to_string(), bulbs }
    }

    pub fn len(&self) -> usize {
        self.bulbs.len()
    }
}

/// Anything that can be lit up. Houses and trees both implement it.
pub trait Illuminated {
    fn bulbs(&self) -> Vec<&Bulb>;

    // A default method: implementors get this for free.
    fn bulb_count(&self) -> usize {
        self.bulbs().len()
    }
}