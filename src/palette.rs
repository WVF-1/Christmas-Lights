use plotters::prelude::RGBColor;

// The month's palette. Night navy is the canvas; everything else glows on it.
pub const NIGHT: RGBColor = RGBColor(11, 21, 48);
pub const PINE: RGBColor = RGBColor(30, 91, 58);
pub const CANDY_RED: RGBColor = RGBColor(200, 16, 46);
pub const WARM: RGBColor = RGBColor(255, 233, 184);
pub const PINK: RGBColor = RGBColor(244, 182, 200);
pub const BABY_BLUE: RGBColor = RGBColor(167, 211, 242);
pub const GOLD: RGBColor = RGBColor(242, 182, 50);
pub const SILVER: RGBColor = RGBColor(217, 228, 236);
pub const CRANBERRY: RGBColor = RGBColor(142, 27, 58);

// Pine green is too dark to read as a *lit* bulb on navy, so lit green bulbs use a lighter tint.
const PINE_LIT: RGBColor = RGBColor(63, 174, 106);

/// Every bulb color is one variant of this enum. A bulb can only ever be one of these six.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulbColor {
    Red,
    WarmWhite,
    PineGreen,
    SoftPink,
    BabyBlue,
    Gold,
}

impl BulbColor {
    pub const ALL: [BulbColor; 6] = [
        BulbColor::Red,
        BulbColor::WarmWhite,
        BulbColor::PineGreen,
        BulbColor::SoftPink,
        BulbColor::BabyBlue,
        BulbColor::Gold,
    ];

    pub fn rgb(self) -> RGBColor {
        match self {
            BulbColor::Red => CANDY_RED,
            BulbColor::WarmWhite => WARM,
            BulbColor::PineGreen => PINE_LIT,
            BulbColor::SoftPink => PINK,
            BulbColor::BabyBlue => BABY_BLUE,
            BulbColor::Gold => GOLD,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BulbColor::Red => "Red",
            BulbColor::WarmWhite => "Warm white",
            BulbColor::PineGreen => "Pine green",
            BulbColor::SoftPink => "Soft pink",
            BulbColor::BabyBlue => "Baby blue",
            BulbColor::Gold => "Gold",
        }
    }

    /// Compact numeric code, used later when colors are stored in a Vec<u8>.
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(c: u8) -> BulbColor {
        BulbColor::ALL[(c as usize) % 6]
    }
}