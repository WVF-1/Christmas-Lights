use crate::geom::*;
use crate::palette::BulbColor;
use crate::shows::*;
use rand::prelude::*;

pub const N_HOUSES: usize = 30;
pub const TREE_CX: f32 = 12.8;

/// Everything we decide about a house before any bulb exists.
#[derive(Clone, Debug)]
pub struct HouseSpec {
    pub id: u32,
    pub age: u32,       // older strings burn out more
    pub has_tree: bool, // a tree stands beside 25-50% of houses
    pub show: u8,       // index into all_shows()
    pub pattern: Vec<BulbColor>,
}

pub fn all_shows() -> Vec<Box<dyn LightShow>> {
    vec![Box::new(Twinkle), Box::new(Chase), Box::new(Fade), Box::new(Shimmer)]
}

/// Seeded, so the same street appears every run.
pub fn make_street(seed: u64) -> (Vec<HouseSpec>, f32) {
    use BulbColor::*;
    let mut rng = StdRng::seed_from_u64(seed);
    let share: f32 = rng.gen_range(0.25..0.50);
    let n_trees = (share * N_HOUSES as f32).round() as usize;
    let mut ids: Vec<usize> = (0..N_HOUSES).collect();
    ids.shuffle(&mut rng);
    let treed = &ids[..n_trees];
    let patterns: [Vec<BulbColor>; 6] = [
        vec![Red, WarmWhite, PineGreen],
        vec![SoftPink, BabyBlue],
        vec![WarmWhite],
        vec![Red, Gold],
        vec![BabyBlue, WarmWhite],
        vec![Gold, PineGreen, Red],
    ];
    let specs = (0..N_HOUSES)
        .map(|i| HouseSpec {
            id: i as u32,
            age: rng.gen_range(1..=15),
            has_tree: treed.contains(&i),
            show: rng.gen_range(0..4),
            pattern: patterns[rng.gen_range(0..6)].clone(),
        })
        .collect();
    (specs, share)
}// ---------------------------------------------------------------------------
// Layout 1: ARRAY OF STRUCTS. One struct per bulb; the Vec holds whole bulbs.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct BulbAos {
    pub x: f32,
    pub y: f32,
    pub brightness: f32,
    pub house_id: u32,
    pub idx: u32,   // position within its string
    pub count: u32, // length of that string
    pub color: u8,
    pub is_tree: bool,
    pub burned: bool,
}

pub fn build_aos(specs: &[HouseSpec], seed: u64) -> Vec<BulbAos> {
    let mut rng = StdRng::seed_from_u64(seed ^ 0xB0B);
    let mut out = Vec::new();
    for s in specs {
        let p_burn = 0.01 + 0.004 * s.age as f32;
        // House: roofline then eave, treated as one 32-bulb string for the shows.
        let mut pts = along(&ROOF_PATH, 20);
        pts.extend(along(&EAVE_PATH, 12));
        let n = pts.len() as u32;
        for (i, &(x, y)) in pts.iter().enumerate() {
            out.push(BulbAos {
                x, y, brightness: 1.0, house_id: s.id, idx: i as u32, count: n,
                color: s.pattern[i % s.pattern.len()].code(),
                is_tree: false,
                burned: rng.gen::<f32>() < p_burn,
            });
        }
        if s.has_tree {
            let mut pts = spiral(TREE_CX, 0.0, 9.0, 2.6, 40, 3.0);
            pts.push((TREE_CX, 9.2)); // the star
            let n = pts.len() as u32;
            for (i, &(x, y)) in pts.iter().enumerate() {
                let color = if i == pts.len() - 1 { BulbColor::Gold } else { s.pattern[i % s.pattern.len()] };
                out.push(BulbAos {
                    x, y, brightness: 1.0, house_id: s.id, idx: i as u32, count: n,
                    color: color.code(),
                    is_tree: true,
                    burned: rng.gen::<f32>() < p_burn,
                });
            }
        }
    }
    out
}// ---------------------------------------------------------------------------
// Layout 2: STRUCTURE OF ARRAYS. One Vec per field; bulb k is index k in every Vec.
// ---------------------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct StreetSoA {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub brightness: Vec<f32>,
    pub house_id: Vec<u32>,
    pub idx: Vec<u32>,
    pub count: Vec<u32>,
    pub color: Vec<u8>,
    pub is_tree: Vec<bool>,
    pub burned: Vec<bool>,
}

impl StreetSoA {
    pub fn from_aos(a: &[BulbAos]) -> StreetSoA {
        StreetSoA {
            x: a.iter().map(|b| b.x).collect(),
            y: a.iter().map(|b| b.y).collect(),
            brightness: a.iter().map(|b| b.brightness).collect(),
            house_id: a.iter().map(|b| b.house_id).collect(),
            idx: a.iter().map(|b| b.idx).collect(),
            count: a.iter().map(|b| b.count).collect(),
            color: a.iter().map(|b| b.color).collect(),
            is_tree: a.iter().map(|b| b.is_tree).collect(),
            burned: a.iter().map(|b| b.burned).collect(),
        }
    }
    pub fn len(&self) -> usize {
        self.brightness.len()
    }
}// ---------------------------------------------------------------------------
// Errors as values: a burned-out bulb is a Result::Err, not a crash.
// ---------------------------------------------------------------------------
#[derive(Debug, Clone)]
pub enum BulbError {
    BurnedOut { house: u32, idx: u32, on_tree: bool },
}

pub fn try_light(burned: bool, house: u32, idx: u32, on_tree: bool, level: f32) -> Result<f32, BulbError> {
    if burned {
        Err(BulbError::BurnedOut { house, idx, on_tree })
    } else {
        Ok(level)
    }
}

#[inline]
fn level(shows: &[Box<dyn LightShow>], show_of: &[u8], house: u32, idx: u32, count: u32, color: u8, t: u32) -> f32 {
    shows[show_of[house as usize] as usize].brightness(idx as usize, count as usize, BulbColor::from_code(color), t)
}

/// Light the whole street at frame `t`, collecting (not panicking on) burned-out bulbs.
pub fn light_street(s: &mut StreetSoA, shows: &[Box<dyn LightShow>], show_of: &[u8], t: u32) -> Vec<BulbError> {
    let mut failures = Vec::new();
    for k in 0..s.len() {
        let want = level(shows, show_of, s.house_id[k], s.idx[k], s.count[k], s.color[k], t);
        s.brightness[k] = match try_light(s.burned[k], s.house_id[k], s.idx[k], s.is_tree[k], want) {
            Ok(v) => v,
            Err(e) => {
                failures.push(e);
                0.0
            }
        };
    }
    failures
}// ---------------------------------------------------------------------------
// Two kernels, each written for both layouts, for the speed test.
// ---------------------------------------------------------------------------

/// Kernel A touches ONE field: how many bulbs are brightly lit?
pub fn count_lit_aos(bulbs: &[BulbAos]) -> usize {
    bulbs.iter().filter(|b| b.brightness > 0.5).count()
}
pub fn count_lit_soa(s: &StreetSoA) -> usize {
    s.brightness.iter().filter(|&&b| b > 0.5).count()
}

/// Kernel B touches SEVERAL fields: recompute every bulb's brightness.
pub fn update_aos(bulbs: &mut [BulbAos], shows: &[Box<dyn LightShow>], show_of: &[u8], t: u32) {
    for b in bulbs.iter_mut() {
        b.brightness = if b.burned { 0.0 } else { level(shows, show_of, b.house_id, b.idx, b.count, b.color, t) };
    }
}
pub fn update_soa(s: &mut StreetSoA, shows: &[Box<dyn LightShow>], show_of: &[u8], t: u32) {
    // Splitting the struct into separate borrows lets us write one Vec while reading others.
    let StreetSoA { brightness, house_id, idx, count, color, burned, .. } = s;
    for k in 0..brightness.len() {
        brightness[k] = if burned[k] { 0.0 } else { level(shows, show_of, house_id[k], idx[k], count[k], color[k], t) };
    }
}

/// Total light at one frame, accumulated in f64 so Python can check our answer.
pub fn frame_sum(s: &StreetSoA, shows: &[Box<dyn LightShow>], show_of: &[u8], t: u32) -> f64 {
    let mut sum = 0.0f64;
    for k in 0..s.len() {
        if !s.burned[k] {
            sum += level(shows, show_of, s.house_id[k], s.idx[k], s.count[k], s.color[k], t) as f64;
        }
    }
    sum
}

/// Repeat a street's bulbs until there are `n` of them (for scaling the benchmark).
pub fn replicate(base: &[BulbAos], n: usize) -> Vec<BulbAos> {
    base.iter().cycle().take(n).copied().collect()
}