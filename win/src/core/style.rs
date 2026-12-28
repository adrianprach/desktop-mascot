use serde::{Deserialize, Serialize};

use crate::core::mesh::{rgb, V3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Hair {
    Original,
    Blazer,
    Buns,
    Bob,
    Ponytail,
    Pixie,
    Rounded,
    NeatBob,
    Lob,
    Layered,
    Long,
    Hime,
    Waves,
    Curls,
    Mullet,
    Wolf,
    Wild,
    Crop,
    Tousled,
    Spiky,
    ShoulderTail,
    Swept,
}

impl Hair {
    pub fn cropped(self) -> bool {
        matches!(
            self,
            Hair::Crop | Hair::Tousled | Hair::Spiky | Hair::ShoulderTail | Hair::Swept
        )
    }
    pub fn designed(self) -> bool {
        matches!(
            self,
            Hair::Original | Hair::Blazer | Hair::Buns | Hair::Bob | Hair::Ponytail
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fringe {
    Original,
    Blunt,
    Short,
    Wispy,
    Curtain,
    Side,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tied {
    Original,
    High,
    Low,
    Side,
    Twins,
    LowTwins,
    Braids,
    SideBraid,
    Bun,
    LowBun,
    Buns,
    LowBuns,
    HalfTail,
    HalfBun,
    HalfTwins,
    Ribbon,
    Twist,
    Crown,
}

impl Tied {
    pub fn half(self) -> bool {
        matches!(
            self,
            Tied::HalfTail
                | Tied::HalfBun
                | Tied::HalfTwins
                | Tied::Ribbon
                | Tied::Twist
                | Tied::Crown
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HairColour {
    Ash,
    Red,
    Lilac,
    Rose,
    Sand,
    Black,
    Brown,
    Honey,
    Pink,
    Blue,
    Mint,
    Silver,
    Apricot,
    Gold,
    White,
}

impl HairColour {
    /// Middle, shade and light.
    pub fn tones(self) -> (V3, V3, V3) {
        match self {
            HairColour::Ash => (rgb(96.0, 92.0, 85.0), rgb(66.0, 62.0, 59.0), rgb(142.0, 138.0, 131.0)),
            HairColour::Red => (rgb(130.0, 70.0, 77.0), rgb(90.0, 46.0, 55.0), rgb(188.0, 128.0, 128.0)),
            HairColour::Lilac => (rgb(140.0, 122.0, 146.0), rgb(98.0, 84.0, 106.0), rgb(184.0, 166.0, 196.0)),
            HairColour::Rose => (rgb(160.0, 134.0, 136.0), rgb(116.0, 94.0, 98.0), rgb(206.0, 184.0, 182.0)),
            HairColour::Sand => (rgb(196.0, 184.0, 156.0), rgb(142.0, 130.0, 108.0), rgb(228.0, 220.0, 198.0)),
            HairColour::Black => (rgb(58.0, 56.0, 64.0), rgb(38.0, 36.0, 44.0), rgb(112.0, 110.0, 126.0)),
            HairColour::Brown => (rgb(112.0, 84.0, 68.0), rgb(76.0, 55.0, 46.0), rgb(166.0, 134.0, 112.0)),
            HairColour::Honey => (rgb(200.0, 162.0, 104.0), rgb(146.0, 110.0, 70.0), rgb(236.0, 208.0, 156.0)),
            HairColour::Pink => (rgb(206.0, 142.0, 158.0), rgb(152.0, 96.0, 114.0), rgb(240.0, 194.0, 204.0)),
            HairColour::Blue => (rgb(92.0, 116.0, 152.0), rgb(62.0, 78.0, 110.0), rgb(150.0, 176.0, 208.0)),
            HairColour::Mint => (rgb(122.0, 166.0, 156.0), rgb(82.0, 118.0, 114.0), rgb(178.0, 214.0, 204.0)),
            HairColour::Apricot => (rgb(204.0, 128.0, 92.0), rgb(148.0, 82.0, 62.0), rgb(240.0, 180.0, 142.0)),
            HairColour::Gold => (rgb(222.0, 188.0, 104.0), rgb(172.0, 130.0, 70.0), rgb(250.0, 228.0, 160.0)),
            HairColour::White => (rgb(206.0, 214.0, 226.0), rgb(146.0, 158.0, 182.0), rgb(242.0, 245.0, 250.0)),
            HairColour::Silver => (rgb(190.0, 190.0, 198.0), rgb(136.0, 136.0, 150.0), rgb(228.0, 228.0, 234.0)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EyeShape {
    Calm,
    Sleepy,
    Bright,
    Sharp,
    Gentle,
    Sly,
    Dots,
}

#[derive(Clone, Copy, Debug)]
pub struct EyeForm {
    pub droop: f32,
    pub tilt: f32,
    pub tall: f32,
    pub iris: f32,
    pub tired: f32,
}

impl EyeShape {
    pub fn form(self) -> EyeForm {
        match self {
            EyeShape::Calm => EyeForm { droop: 0.0, tilt: 0.0, tall: 0.0, iris: 1.0, tired: 1.0 },
            EyeShape::Sleepy => EyeForm { droop: 0.26, tilt: 0.0, tall: 0.0, iris: 1.0, tired: 1.0 },
            EyeShape::Bright => EyeForm { droop: 0.0, tilt: 0.0010, tall: 0.0062, iris: 1.18, tired: 0.15 },
            EyeShape::Sharp => EyeForm { droop: 0.14, tilt: 0.0090, tall: 0.0006, iris: 0.90, tired: 0.45 },
            EyeShape::Sly => EyeForm { droop: 0.36, tilt: 0.0040, tall: 0.0010, iris: 1.02, tired: 0.15 },
            EyeShape::Dots => EyeForm { droop: 0.0, tilt: 0.0, tall: 0.0, iris: 1.0, tired: 0.0 },
            EyeShape::Gentle => EyeForm { droop: 0.06, tilt: -0.0062, tall: 0.0022, iris: 1.08, tired: 0.30 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EyeColour {
    Slate,
    Stone,
    Plum,
    Dusk,
    Moss,
    Blue,
    Green,
    Amber,
    Violet,
    Red,
}

impl EyeColour {
    /// From the bottom of the iris up, then its rim (in 0..255 sRGB matching Swift).
    pub fn tones(self) -> ([[f32; 3]; 3], [f32; 3]) {
        let shades = |c: [f32; 3]| {
            (
                [
                    c,
                    [c[0] * 0.76, c[1] * 0.76, c[2] * 0.76],
                    [c[0] * 0.52, c[1] * 0.52, c[2] * 0.52],
                ],
                [c[0] * 0.24 + 18.0, c[1] * 0.24 + 18.0, c[2] * 0.24 + 18.0],
            )
        };
        match self {
            EyeColour::Slate => ([[112.0, 120.0, 137.0], [88.0, 95.0, 111.0], [64.0, 67.0, 80.0]], [44.0, 42.0, 52.0]),
            EyeColour::Stone => ([[134.0, 130.0, 120.0], [104.0, 100.0, 93.0], [72.0, 68.0, 66.0]], [48.0, 42.0, 44.0]),
            EyeColour::Plum => ([[126.0, 116.0, 130.0], [97.0, 88.0, 100.0], [66.0, 60.0, 72.0]], [46.0, 40.0, 50.0]),
            EyeColour::Dusk => ([[134.0, 128.0, 128.0], [104.0, 98.0, 100.0], [72.0, 66.0, 70.0]], [48.0, 42.0, 46.0]),
            EyeColour::Moss => ([[128.0, 132.0, 118.0], [98.0, 102.0, 91.0], [66.0, 68.0, 64.0]], [44.0, 44.0, 42.0]),
            EyeColour::Blue => shades([92.0, 144.0, 196.0]),
            EyeColour::Green => shades([98.0, 160.0, 122.0]),
            EyeColour::Amber => shades([200.0, 146.0, 78.0]),
            EyeColour::Violet => shades([148.0, 118.0, 192.0]),
            EyeColour::Red => shades([190.0, 86.0, 88.0]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Brows {
    Level,
    Soft,
    Raised,
    Stern,
}

impl Brows {
    pub fn lift(self) -> f32 {
        match self {
            Brows::Level => 0.0,
            Brows::Soft => 0.0012,
            Brows::Raised => 0.0025,
            Brows::Stern => -0.0016,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mouth {
    Flat,
    Small,
    Smile,
    Cat,
    Smirk,
    Grin,
    Frown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Top {
    #[serde(rename = "original")]
    Sailor,
    Blazer,
    #[serde(rename = "buns")]
    Cardigan,
    #[serde(rename = "bob")]
    Scarf,
    #[serde(rename = "ponytail")]
    Vest,
    Tee,
    Jersey,
    Shirt,
    Sweater,
    Hoodie,
    Bomber,
    Track,
    Duffle,
    Trench,
    Pinafore,
    Slipped,
    Officer,
    Caped,
    Longcoat,
}

pub const SAILOR_SHAPE: [(f32, f32, f32, f32); 8] = [
    (0.538, 0.082, 0.078, 0.078),
    (0.548, 0.088, 0.085, 0.085),
    (0.59, 0.085, 0.083, 0.081),
    (0.63, 0.088, 0.081, 0.078),
    (0.67, 0.092, 0.074, 0.072),
    (0.70, 0.086, 0.063, 0.065),
    (0.722, 0.062, 0.050, 0.054),
    (0.735, 0.032, 0.035, 0.039),
];

impl Top {
    pub const ALL: [Top; 19] = [
        Top::Sailor,
        Top::Blazer,
        Top::Cardigan,
        Top::Scarf,
        Top::Vest,
        Top::Tee,
        Top::Jersey,
        Top::Shirt,
        Top::Sweater,
        Top::Hoodie,
        Top::Bomber,
        Top::Track,
        Top::Duffle,
        Top::Trench,
        Top::Pinafore,
        Top::Slipped,
        Top::Officer,
        Top::Caped,
        Top::Longcoat,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Top::Sailor => "Sailor, Ribbon",
            Top::Blazer => "Blazer and Hoodie",
            Top::Cardigan => "Cardigan",
            Top::Scarf => "Sailor, Neckerchief",
            Top::Vest => "Sweater Vest",
            Top::Tee => "T-Shirt",
            Top::Jersey => "Long Sleeves",
            Top::Shirt => "Shirt and Ribbon",
            Top::Sweater => "Roll-Neck Sweater",
            Top::Hoodie => "Hoodie",
            Top::Bomber => "Bomber Jacket",
            Top::Track => "Track Jacket",
            Top::Duffle => "Duffle Coat",
            Top::Trench => "Trench Coat",
            Top::Pinafore => "Pinafore Dress",
            Top::Slipped => "Blazer and Slipping Coat",
            Top::Officer => "Officer Coat",
            Top::Caped => "Uniform and Cape",
            Top::Longcoat => "Long Open Coat",
        }
    }
    pub fn long_top(self) -> bool {
        !matches!(self, Top::Sailor | Top::Scarf)
    }
    pub fn coat(self) -> bool {
        matches!(self, Top::Duffle | Top::Trench | Top::Pinafore) || self.open()
    }
    pub fn open(self) -> bool {
        self.length().is_some()
    }
    pub fn length(self) -> Option<f32> {
        match self {
            Top::Slipped => Some(0.80),
            Top::Officer => Some(0.56),
            Top::Caped => Some(0.60),
            Top::Longcoat => Some(0.95),
            _ => None,
        }
    }
    pub fn short_sleeves(self) -> bool {
        matches!(self, Top::Tee | Top::Shirt)
    }
    pub fn puff(self) -> f32 {
        match self {
            Top::Cardigan | Top::Hoodie => 1.10,
            Top::Bomber | Top::Sweater | Top::Duffle => 1.16,
            Top::Vest
            | Top::Track
            | Top::Trench
            | Top::Pinafore
            | Top::Slipped
            | Top::Officer
            | Top::Caped
            | Top::Longcoat => 1.06,
            _ => 1.0,
        }
    }
    pub fn cloth(self) -> V3 {
        match self {
            Top::Sailor => rgb(51.0, 52.0, 57.0),
            Top::Blazer => rgb(52.0, 54.0, 61.0),
            Top::Cardigan => rgb(142.0, 132.0, 123.0),
            Top::Scarf => rgb(55.0, 57.0, 63.0),
            Top::Vest => rgb(124.0, 117.0, 109.0),
            Top::Tee => rgb(74.0, 76.0, 82.0),
            Top::Jersey | Top::Shirt | Top::Pinafore => rgb(220.0, 215.0, 206.0),
            Top::Sweater => rgb(186.0, 164.0, 136.0),
            Top::Hoodie => rgb(134.0, 134.0, 138.0),
            Top::Bomber => rgb(92.0, 98.0, 70.0),
            Top::Track => rgb(54.0, 68.0, 112.0),
            Top::Duffle => rgb(158.0, 114.0, 74.0),
            Top::Trench => rgb(186.0, 160.0, 122.0),
            Top::Slipped => rgb(66.0, 59.0, 55.0),
            Top::Officer => rgb(44.0, 54.0, 78.0),
            Top::Caped => rgb(42.0, 40.0, 46.0),
            Top::Longcoat => rgb(70.0, 67.0, 58.0),
        }
    }
    pub fn cuff(self) -> V3 {
        match self {
            Top::Sailor => rgb(40.0, 40.0, 45.0),
            Top::Blazer => rgb(98.0, 95.0, 94.0),
            Top::Cardigan => rgb(130.0, 120.0, 112.0),
            Top::Scarf => rgb(46.0, 47.0, 53.0),
            Top::Vest => rgb(196.0, 190.0, 181.0),
            _ => self.cloth() * 0.86,
        }
    }
    pub fn rows(self) -> Vec<(f32, f32, f32, f32)> {
        let shape = self.shape();
        if self != Top::Officer {
            return shape;
        }
        // Close rows for the pale band round the hem (see `openCoat`).
        let a = shape[1];
        let b = shape[2];
        let mut out = Vec::with_capacity(shape.len() + 4);
        out.push(shape[0]);
        out.push(a);
        for y in [0.2165f32, 0.2175, 0.2265, 0.2275] {
            let t = (y - a.0) / (b.0 - a.0);
            out.push((
                y,
                crate::core::mesh::mix(a.1, b.1, t),
                crate::core::mesh::mix(a.2, b.2, t),
                crate::core::mesh::mix(a.3, b.3, t),
            ));
        }
        out.extend_from_slice(&shape[2..]);
        out
    }

    pub fn shape(self) -> Vec<(f32, f32, f32, f32)> {
        let shoulders: [(f32, f32, f32, f32); 3] = [
            (0.70, 0.088, 0.057, 0.076),
            (0.722, 0.063, 0.043, 0.062),
            (0.735, 0.032, 0.032, 0.042),
        ];
        let chest: Vec<(f32, f32, f32, f32)> = [
            (0.53, 0.111, 0.104, 0.102),
            (0.59, 0.101, 0.096, 0.094),
            (0.63, 0.099, 0.084, 0.092),
            (0.67, 0.096, 0.071, 0.086),
        ]
        .into_iter()
        .chain(shoulders)
        .collect();
        let plain = |y: f32, w: f32| {
            let mut v = vec![
                (y, w - 0.004, w - 0.014, w - 0.014),
                (y + 0.004, w, w - 0.010, w - 0.010),
                (0.47, crate::core::mesh::mix(0.120, w, 0.3), 0.114, 0.113),
            ];
            v.extend_from_slice(&chest);
            v
        };
        let gathered = |y: f32, w: f32| {
            let mut v = vec![
                (y, w - 0.010, w - 0.021, w - 0.021),
                (y + 0.004, w - 0.006, w - 0.017, w - 0.017),
                (y + 0.034, w - 0.006, w - 0.017, w - 0.017),
                (y + 0.048, w, w - 0.011, w - 0.011),
                (0.48, w - 0.008, w - 0.018, w - 0.018),
            ];
            v.extend_from_slice(&chest);
            v
        };
        match self {
            Top::Sailor | Top::Scarf => SAILOR_SHAPE.to_vec(),
            Top::Blazer => {
                let mut v = vec![
                    (0.403, 0.130, 0.119, 0.119),
                    (0.408, 0.134, 0.123, 0.123),
                    (0.46, 0.121, 0.112, 0.112),
                    (0.52, 0.104, 0.099, 0.097),
                    (0.59, 0.097, 0.092, 0.090),
                    (0.63, 0.096, 0.082, 0.089),
                    (0.67, 0.095, 0.070, 0.083),
                ];
                v.extend_from_slice(&shoulders);
                v
            }
            Top::Cardigan => {
                let mut v = vec![
                    (0.366, 0.128, 0.117, 0.117),
                    (0.370, 0.132, 0.121, 0.121),
                    (0.402, 0.132, 0.121, 0.121),
                    (0.414, 0.138, 0.127, 0.127),
                    (0.47, 0.129, 0.119, 0.119),
                    (0.53, 0.112, 0.105, 0.103),
                    (0.59, 0.102, 0.096, 0.094),
                    (0.63, 0.099, 0.084, 0.093),
                    (0.67, 0.096, 0.071, 0.086),
                ];
                v.extend_from_slice(&shoulders);
                v
            }
            Top::Vest => {
                let mut v = vec![
                    (0.386, 0.127, 0.116, 0.116),
                    (0.390, 0.131, 0.120, 0.120),
                    (0.420, 0.129, 0.118, 0.118),
                    (0.432, 0.134, 0.123, 0.123),
                    (0.48, 0.124, 0.115, 0.115),
                    (0.53, 0.109, 0.103, 0.101),
                    (0.59, 0.100, 0.095, 0.093),
                    (0.63, 0.098, 0.083, 0.091),
                    (0.67, 0.096, 0.070, 0.085),
                ];
                v.extend_from_slice(&shoulders);
                v
            }
            Top::Tee | Top::Jersey => {
                let mut v = plain(0.390, 0.132);
                v.truncate(v.len() - 2);
                v.push((0.717, 0.066, 0.046, 0.064));
                v.push((0.7245, 0.047, 0.040, 0.050));
                v
            }
            Top::Shirt => plain(0.410, 0.129),
            Top::Pinafore => {
                let mut v = vec![
                    (0.196, 0.152, 0.140, 0.140),
                    (0.201, 0.156, 0.144, 0.144),
                    (0.33, 0.141, 0.130, 0.130),
                    (0.42, 0.126, 0.117, 0.117),
                    (0.48, 0.113, 0.106, 0.105),
                    (0.53, 0.104, 0.098, 0.096),
                ];
                v.extend_from_slice(&chest[1..]);
                v
            }
            Top::Sweater => gathered(0.385, 0.139),
            Top::Hoodie => gathered(0.370, 0.140),
            Top::Bomber => gathered(0.400, 0.142),
            Top::Track => gathered(0.392, 0.136),
            Top::Duffle
            | Top::Trench
            | Top::Slipped
            | Top::Officer
            | Top::Caped
            | Top::Longcoat => {
                let mut v = vec![
                    (0.196, 0.148, 0.136, 0.136),
                    (0.201, 0.152, 0.140, 0.140),
                    (0.33, 0.143, 0.132, 0.132),
                    (0.42, 0.133, 0.123, 0.123),
                    (0.48, 0.121, 0.113, 0.112),
                ];
                v.extend_from_slice(&chest);
                v
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Bottom {
    Skirt,
    Trousers,
    Shorts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pattern {
    Plain,
    Stripes,
    Plaid,
    Check,
    Dots,
    Camo,
    Quilted,
}

impl Pattern {
    pub fn on(self, base: V3, u: f32, v: f32) -> V3 {
        let wrap = |x: f32, by: f32| {
            let r = x / by;
            r - r.floor()
        };
        let band = |x: f32, by: f32, at: f32, wide: f32, soft: f32| {
            let d = (wrap(x, by) - at).abs();
            1.0 - crate::core::mesh::smooth(wide * 0.5, wide * 0.5 + soft, d.min(1.0 - d))
        };
        let pale = (base.x + base.y + base.z) / 3.0 > 0.55;
        let other = if pale {
            base * V3::new(0.40, 0.44, 0.58)
        } else {
            base + (V3::new(0.88, 0.85, 0.80) - base) * 0.78
        };
        match self {
            Pattern::Plain => base,
            Pattern::Stripes => base + (other - base) * band(v, 0.027, 0.5, 0.38, 0.08),
            Pattern::Plaid => {
                let mut c = base
                    * (1.0 - 0.34 * band(u, 0.048, 0.5, 0.42, 0.06))
                    * (1.0 - 0.34 * band(v, 0.048, 0.5, 0.42, 0.06));
                c += (other - c)
                    * 0.38
                    * band(u, 0.048, 0.02, 0.05, 0.05).max(band(v, 0.048, 0.02, 0.05, 0.05));
                c
            }
            Pattern::Check => {
                base * (1.0 - 0.24 * band(u, 0.022, 0.5, 0.42, 0.10))
                    * (1.0 - 0.24 * band(v, 0.022, 0.5, 0.42, 0.10))
            }
            Pattern::Dots => {
                let row = (v / 0.028).floor();
                let x = wrap(u + if row.rem_euclid(2.0) == 0.0 { 0.0 } else { 0.014 }, 0.028) - 0.5;
                let y = wrap(v, 0.028) - 0.5;
                base + (other - base) * (1.0 - crate::core::mesh::smooth(0.18, 0.28, (x * x + y * y).sqrt()))
            }
            Pattern::Camo => {
                let a = (u * 62.0 + 1.7 * (v * 71.0).sin()).sin()
                    + (v * 88.0 + 1.4 * (u * 53.0 + 1.0).sin()).sin();
                let b = (u * 77.0 - 2.0 + 1.5 * (v * 49.0 + 2.0).sin()).sin()
                    + (v * 64.0 + 1.8 * (u * 85.0).sin()).sin();
                if a > 0.7 {
                    base * 0.58
                } else if b > 0.75 {
                    base * V3::new(1.34, 1.24, 1.06)
                } else if a < -1.1 {
                    base * V3::new(0.86, 0.74, 0.62)
                } else {
                    base
                }
            }
            Pattern::Quilted => {
                base * (1.0
                    - 0.36
                        * band(u + v, 0.034, 0.5, 0.05, 0.09)
                            .max(band(u - v, 0.034, 0.5, 0.05, 0.09)))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClothColour {
    Original,
    Charcoal,
    Black,
    Navy,
    Blue,
    Sky,
    Green,
    Olive,
    Mustard,
    Camel,
    Brown,
    Wine,
    Red,
    Pink,
    Lilac,
    Grey,
    Cream,
    White,
}

impl ClothColour {
    pub fn tone(self) -> Option<V3> {
        match self {
            ClothColour::Original => None,
            ClothColour::Charcoal => Some(rgb(55.0, 57.0, 63.0)),
            ClothColour::Navy => Some(rgb(50.0, 60.0, 88.0)),
            ClothColour::Grey => Some(rgb(124.0, 124.0, 130.0)),
            ClothColour::Cream => Some(rgb(204.0, 194.0, 176.0)),
            ClothColour::Brown => Some(rgb(112.0, 86.0, 70.0)),
            ClothColour::Wine => Some(rgb(112.0, 52.0, 62.0)),
            ClothColour::Green => Some(rgb(66.0, 92.0, 78.0)),
            ClothColour::Lilac => Some(rgb(150.0, 136.0, 166.0)),
            ClothColour::Black => Some(rgb(42.0, 40.0, 46.0)),
            ClothColour::Blue => Some(rgb(82.0, 112.0, 150.0)),
            ClothColour::Sky => Some(rgb(142.0, 182.0, 196.0)),
            ClothColour::Olive => Some(rgb(98.0, 104.0, 74.0)),
            ClothColour::Mustard => Some(rgb(212.0, 166.0, 62.0)),
            ClothColour::Camel => Some(rgb(170.0, 128.0, 88.0)),
            ClothColour::Red => Some(rgb(150.0, 52.0, 54.0)),
            ClothColour::Pink => Some(rgb(206.0, 162.0, 170.0)),
            ClothColour::White => Some(rgb(224.0, 220.0, 212.0)),
        }
    }
    pub fn dot(self) -> V3 {
        self.tone().unwrap_or_else(|| rgb(55.0, 57.0, 63.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Legwear {
    Tights,
    Loose,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LegColour {
    Umber,
    Charcoal,
    Black,
    Navy,
    Wine,
    Grey,
    Cream,
    White,
}

impl LegColour {
    pub fn dot(self) -> V3 {
        match self {
            LegColour::Umber => rgb(70.0, 61.0, 58.0),
            LegColour::Charcoal => rgb(60.0, 62.0, 65.0),
            LegColour::Black => rgb(46.0, 44.0, 48.0),
            LegColour::Navy => rgb(50.0, 58.0, 82.0),
            LegColour::Wine => rgb(104.0, 54.0, 62.0),
            LegColour::Grey => rgb(150.0, 144.0, 137.0),
            LegColour::Cream => rgb(190.0, 184.0, 176.0),
            LegColour::White => rgb(222.0, 218.0, 212.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shoes {
    Loafers,
    Canvas,
    Boots,
    Laced,
    Strapped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShoeColour {
    Espresso,
    Brown,
    Tan,
    Plum,
    Black,
    Navy,
    Red,
    White,
}

impl ShoeColour {
    pub fn dot(self) -> V3 {
        match self {
            ShoeColour::Espresso => rgb(62.0, 55.0, 51.0),
            ShoeColour::Brown => rgb(72.0, 59.0, 54.0),
            ShoeColour::Tan => rgb(86.0, 70.0, 61.0),
            ShoeColour::Plum => rgb(98.0, 88.0, 87.0),
            ShoeColour::Black => rgb(42.0, 40.0, 44.0),
            ShoeColour::Navy => rgb(54.0, 64.0, 92.0),
            ShoeColour::Red => rgb(134.0, 54.0, 60.0),
            ShoeColour::White => rgb(206.0, 202.0, 196.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Headwear {
    None,
    Beanie,
    Cap,
    Beret,
    Witch,
    Headband,
    Bow,
    Clip,
}

impl Headwear {
    pub fn covers(self) -> bool {
        matches!(self, Headwear::Beanie | Headwear::Cap | Headwear::Beret | Headwear::Witch)
    }
    pub fn tall(self) -> f32 {
        match self {
            Headwear::Beanie => 0.07,
            Headwear::Witch => 0.21,
            Headwear::Beret | Headwear::Bow => 0.045,
            Headwear::Cap => 0.025,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Gender {
    Female,
    Male,
    Companion,
}

impl Gender {
    pub const ALL: [Gender; 3] = [Gender::Female, Gender::Male, Gender::Companion];
    pub fn label(self) -> &'static str {
        match self {
            Gender::Female => "Female",
            Gender::Male => "Male",
            Gender::Companion => "Companion",
        }
    }
    pub fn they(self) -> &'static str {
        if self == Gender::Female { "she" } else { "he" }
    }
    pub fn them(self) -> &'static str {
        if self == Gender::Female { "her" } else { "him" }
    }
    pub fn their(self) -> &'static str {
        if self == Gender::Female { "her" } else { "his" }
    }
    pub fn they_cap(self) -> &'static str {
        if self == Gender::Female { "She" } else { "He" }
    }
    pub fn them_cap(self) -> &'static str {
        if self == Gender::Female { "Her" } else { "Him" }
    }
    pub fn their_cap(self) -> &'static str {
        if self == Gender::Female { "Her" } else { "His" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Height {
    Short,
    Medium,
    Tall,
}

impl Height {
    pub const ALL: [Height; 3] = [Height::Short, Height::Medium, Height::Tall];
    pub fn label(self) -> &'static str {
        match self {
            Height::Short => "Short",
            Height::Medium => "Medium",
            Height::Tall => "Tall",
        }
    }
    pub fn scale(self) -> f32 {
        match self {
            Height::Short => 0.95,
            Height::Medium => 1.0,
            Height::Tall => 1.05,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Look {
    Original,
    Blazer,
    Buns,
    Bob,
    Ponytail,
    Pip,
    Mira,
    Rei,
    Sora,
    Zephyr,
    Kaelen,
    Bram,
}

#[derive(Clone, Copy, Debug)]
pub struct Lines {
    pub hello: &'static [&'static str],
    pub idle: &'static [&'static str],
    pub pat: &'static [&'static str],
    pub poke: &'static [&'static str],
    pub held: &'static [&'static str],
    pub landed: &'static [&'static str],
    pub woken: &'static [&'static str],
    pub sulk: &'static [&'static str],
    pub sit: &'static [&'static str],
    pub chair: &'static [&'static str],
    pub yawned: &'static [&'static str],
    pub danced: &'static [&'static str],
}

fn hex_rgb(hex: u32) -> V3 {
    rgb(((hex >> 16) & 0xff) as f32, ((hex >> 8) & 0xff) as f32, (hex & 0xff) as f32)
}

impl Look {
    pub const ALL: [Look; 12] = [
        Look::Original,
        Look::Blazer,
        Look::Buns,
        Look::Bob,
        Look::Ponytail,
        Look::Pip,
        Look::Mira,
        Look::Rei,
        Look::Sora,
        Look::Zephyr,
        Look::Kaelen,
        Look::Bram,
    ];
    pub const PEOPLE: [Look; 11] = [
        Look::Original,
        Look::Blazer,
        Look::Buns,
        Look::Bob,
        Look::Ponytail,
        Look::Pip,
        Look::Mira,
        Look::Rei,
        Look::Sora,
        Look::Zephyr,
        Look::Kaelen,
    ];

    pub fn raw(self) -> &'static str {
        match self {
            Look::Original => "original",
            Look::Blazer => "blazer",
            Look::Buns => "buns",
            Look::Bob => "bob",
            Look::Ponytail => "ponytail",
            Look::Pip => "pip",
            Look::Mira => "mira",
            Look::Rei => "rei",
            Look::Sora => "sora",
            Look::Zephyr => "zephyr",
            Look::Kaelen => "kaelen",
            Look::Bram => "bram",
        }
    }

    pub fn from_raw(s: &str) -> Option<Look> {
        Self::ALL.into_iter().find(|l| l.raw() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Look::Original => "Noa",
            Look::Blazer => "Remy",
            Look::Buns => "Plum",
            Look::Bob => "Juno",
            Look::Ponytail => "Tess",
            Look::Pip => "Pip",
            Look::Mira => "Mira",
            Look::Rei => "Rei",
            Look::Sora => "Sora",
            Look::Zephyr => "Zephyr",
            Look::Kaelen => "Kaelen",
            Look::Bram => "Bram",
        }
    }

    pub fn gender(self) -> Gender {
        match self {
            Look::Bram => Gender::Companion,
            Look::Rei | Look::Sora | Look::Zephyr | Look::Kaelen => Gender::Male,
            _ => Gender::Female,
        }
    }

    pub fn temper(self) -> &'static str {
        match self {
            Look::Original => "Drowsy",
            Look::Blazer => "Cool",
            Look::Buns => "Cosy",
            Look::Bob => "Lively",
            Look::Ponytail => "Strict",
            Look::Pip => "Cheeky",
            Look::Mira => "Smug",
            Look::Rei => "Quiet",
            Look::Sora => "Unbothered",
            Look::Zephyr => "Dramatic",
            Look::Kaelen => "Cynical",
            Look::Bram => "Gentle",
        }
    }

    /// Wall and floor sRGB colors behind each character in Welcome/Settings.
    pub fn room(self) -> (V3, V3) {
        match self {
            Look::Original => (hex_rgb(0xc3ccd6), hex_rgb(0xa63446)),
            Look::Blazer => (hex_rgb(0xd9c2b4), hex_rgb(0x44596e)),
            Look::Buns => (hex_rgb(0xcdd3b4), hex_rgb(0x6d5480)),
            Look::Bob => (hex_rgb(0xb9d0cf), hex_rgb(0x8a4a58)),
            Look::Ponytail => (hex_rgb(0xc9bfd6), hex_rgb(0x5d6244)),
            Look::Pip => (hex_rgb(0xe6cf94), hex_rgb(0x2f6148)),
            Look::Mira => (hex_rgb(0xa9c6d6), hex_rgb(0x6a4c8c)),
            Look::Rei => (hex_rgb(0xd9c2b4), hex_rgb(0x44596e)),
            Look::Sora => (hex_rgb(0xa9c6d6), hex_rgb(0x6a4c8c)),
            Look::Zephyr => (hex_rgb(0xb9d0cf), hex_rgb(0x8a4a58)),
            Look::Kaelen => (hex_rgb(0xe6cf94), hex_rgb(0x2f6148)),
            Look::Bram => (hex_rgb(0xd6cfae), hex_rgb(0x4f6b3f)),
        }
    }

    pub fn style(self) -> Style {
        let mut s = Style::sailor();
        s.tufts = false;
        s.nature = self;
        match self {
            Look::Original => {
                s.hair = Hair::Original;
                s.tufts = true;
                s.hair_colour = HairColour::Ash;
                s.eyes = EyeShape::Calm;
                s.eye_colour = EyeColour::Slate;
                s.brows = Brows::Level;
                s.mouth = Mouth::Flat;
                s.top = Top::Pinafore;
                s.top_colour = ClothColour::White;
                s.legs = Legwear::Tights;
                s.leg_colour = LegColour::Umber;
                s.shoes = Shoes::Canvas;
                s.shoe_colour = ShoeColour::Espresso;
                s.height = Height::Short;
            }
            Look::Blazer => {
                s.hair = Hair::Blazer;
                s.hair_colour = HairColour::Red;
                s.eyes = EyeShape::Sleepy;
                s.eye_colour = EyeColour::Stone;
                s.brows = Brows::Raised;
                s.mouth = Mouth::Smirk;
                s.top = Top::Blazer;
                s.legs = Legwear::Tights;
                s.leg_colour = LegColour::Umber;
                s.shoes = Shoes::Loafers;
                s.shoe_colour = ShoeColour::Brown;
            }
            Look::Buns => {
                s.hair = Hair::Buns;
                s.hair_colour = HairColour::Lilac;
                s.eyes = EyeShape::Calm;
                s.eye_colour = EyeColour::Plum;
                s.brows = Brows::Soft;
                s.mouth = Mouth::Small;
                s.top = Top::Cardigan;
                s.legs = Legwear::Loose;
                s.leg_colour = LegColour::Grey;
                s.bandage = true;
                s.shoes = Shoes::Canvas;
                s.shoe_colour = ShoeColour::Plum;
                s.height = Height::Short;
            }
            Look::Bob => {
                s.hair = Hair::Bob;
                s.hair_colour = HairColour::Rose;
                s.eyes = EyeShape::Sleepy;
                s.eye_colour = EyeColour::Dusk;
                s.brows = Brows::Raised;
                s.mouth = Mouth::Grin;
                s.plaster = true;
                s.top = Top::Scarf;
                s.worn_hem = true;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Loafers;
                s.shoe_colour = ShoeColour::Tan;
                s.height = Height::Short;
            }
            Look::Ponytail => {
                s.hair = Hair::Ponytail;
                s.hair_colour = HairColour::Sand;
                s.eyes = EyeShape::Sleepy;
                s.eye_colour = EyeColour::Moss;
                s.brows = Brows::Stern;
                s.mouth = Mouth::Frown;
                s.top = Top::Vest;
                s.legs = Legwear::Loose;
                s.leg_colour = LegColour::Cream;
                s.shoes = Shoes::Loafers;
                s.shoe_colour = ShoeColour::Brown;
            }
            Look::Pip => {
                s.hair = Hair::Curls;
                s.fringe = Fringe::Side;
                s.hair_colour = HairColour::Apricot;
                s.eyes = EyeShape::Sly;
                s.eye_colour = EyeColour::Green;
                s.brows = Brows::Raised;
                s.mouth = Mouth::Smirk;
                s.top = Top::Bomber;
                s.top_colour = ClothColour::Green;
                s.skirt_colour = ClothColour::Navy;
                s.bottom_pattern = Pattern::Plaid;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Cream;
                s.shoes = Shoes::Canvas;
                s.shoe_colour = ShoeColour::Red;
                s.headwear = Headwear::Clip;
                s.extra_colour = ClothColour::Red;
                s.height = Height::Short;
            }
            Look::Mira => {
                s.hair = Hair::Mullet;
                s.fringe = Fringe::Side;
                s.hair_colour = HairColour::Gold;
                s.eyes = EyeShape::Sharp;
                s.eye_colour = EyeColour::Violet;
                s.brows = Brows::Level;
                s.mouth = Mouth::Smirk;
                s.top = Top::Vest;
                s.top_colour = ClothColour::Sky;
                s.legs = Legwear::Tights;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Boots;
                s.shoe_colour = ShoeColour::Plum;
                s.height = Height::Short;
            }
            Look::Rei => {
                s.hair = Hair::Tousled;
                s.fringe = Fringe::Wispy;
                s.hair_colour = HairColour::Black;
                s.eyes = EyeShape::Sharp;
                s.eye_colour = EyeColour::Stone;
                s.brows = Brows::Level;
                s.mouth = Mouth::Flat;
                s.top = Top::Slipped;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Black;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Laced;
                s.shoe_colour = ShoeColour::Tan;
                s.gender = Gender::Male;
            }
            Look::Sora => {
                s.hair = Hair::ShoulderTail;
                s.fringe = Fringe::Curtain;
                s.hair_colour = HairColour::White;
                s.eyes = EyeShape::Gentle;
                s.eye_colour = EyeColour::Green;
                s.brows = Brows::Level;
                s.mouth = Mouth::Smile;
                s.top = Top::Officer;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Grey;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Loafers;
                s.shoe_colour = ShoeColour::Espresso;
                s.glasses = true;
                s.gender = Gender::Male;
            }
            Look::Zephyr => {
                s.hair = Hair::Spiky;
                s.fringe = Fringe::Side;
                s.hair_colour = HairColour::Silver;
                s.eyes = EyeShape::Sharp;
                s.eye_colour = EyeColour::Red;
                s.brows = Brows::Stern;
                s.mouth = Mouth::Smirk;
                s.top = Top::Caped;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Black;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Strapped;
                s.shoe_colour = ShoeColour::Black;
                s.gloves = true;
                s.gender = Gender::Male;
            }
            Look::Kaelen => {
                s.hair = Hair::Swept;
                s.fringe = Fringe::Back;
                s.hair_colour = HairColour::Black;
                s.eyes = EyeShape::Sly;
                s.eye_colour = EyeColour::Amber;
                s.brows = Brows::Raised;
                s.mouth = Mouth::Smirk;
                s.top = Top::Longcoat;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Black;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Charcoal;
                s.shoes = Shoes::Strapped;
                s.shoe_colour = ShoeColour::Black;
                s.glasses = true;
                s.shades = true;
                s.gloves = true;
                s.gender = Gender::Male;
            }
            Look::Bram => {
                s.hair = Hair::Crop;
                s.hair_colour = HairColour::Brown;
                s.eyes = EyeShape::Dots;
                s.eye_colour = EyeColour::Stone;
                s.brows = Brows::Soft;
                s.mouth = Mouth::Cat;
                s.top = Top::Tee;
                s.skirt_colour = ClothColour::Original;
                s.legs = Legwear::Short;
                s.leg_colour = LegColour::Umber;
                s.shoes = Shoes::Boots;
                s.shoe_colour = ShoeColour::Brown;
                s.extra_colour = ClothColour::Mustard;
                s.gender = Gender::Companion;
            }
        }
        s
    }

    pub fn lines(self) -> Lines {
        match self {
            Look::Original => Lines {
                hello: &["...Oh. You're here.", "...Hi."],
                idle: &["...", "It's quiet. I like it.", "Drink some water. I guess.", "Is it bedtime yet?"],
                pat: &["...That's okay, actually.", "...Don't stop."],
                poke: &["...What.", "I felt that."],
                held: &["Ah. Up we go.", "...Put me somewhere nice."],
                landed: &["...Ow.", "Still alive."],
                woken: &["...Five more minutes.", "I was only blinking."],
                sulk: &["...I'm not looking at you."],
                sit: &["...My legs are tired.", "I'll just sit here."],
                chair: &["...A chair. Good.", "...Better than the floor."],
                yawned: &["...Excuse me.", "I'm awake. Mostly."],
                danced: &["...Nobody saw that.", "That's all you get."],
            },
            Look::Blazer => Lines {
                hello: &["Heh. Back already?", "Yo. Slept as badly as me?"],
                idle: &["Still working? Respect.", "Saved your file yet? Heh.", "I run on two hours and spite.", "Stretch. You're folding in half."],
                pat: &["Heh. Fine, I'll allow it.", "Mind the hood."],
                poke: &["Hey, the blazer's new.", "Bold move."],
                held: &["Whoa, free ride!", "Higher. Come on."],
                landed: &["Ten out of ten.", "Meant to do that."],
                woken: &["Resting my eyes. Obviously.", "Huh? Who? What?"],
                sulk: &["Nope. Talk to the hood."],
                sit: &["Break time. Doctor's orders.", "Floor's comfy. Try it."],
                chair: &["Best seat in the house.", "Don't mind me. Heh."],
                yawned: &["Heh. Contagious, right?", "Coffee. Now."],
                danced: &["Still got it.", "Tip jar's over there."],
            },
            Look::Buns => Lines {
                hello: &["Oh, it's you. Good.", "I was here first."],
                idle: &["This cardigan has seen things.", "We could take a break. A long one.", "Snack time?", "My knee's fine. Thanks for asking."],
                pat: &["Watch the buns!", "...Okay, a little more."],
                poke: &["Hey!", "I'm soft, not a button."],
                held: &["Wah! My shoes!", "Where are we going?"],
                landed: &["Oof. Good thing it's a big sweater.", "Bouncy."],
                woken: &["Mm... is it lunch?", "I wasn't drooling."],
                sulk: &["Hmph. Admire my buns from behind."],
                sit: &["Break. A long one.", "This spot is mine now."],
                chair: &["This chair knows me.", "Ahh. Cushion."],
                yawned: &["Mm... nap o'clock.", "That was a big one."],
                danced: &["Did the buns stay on?", "Okay, snack time."],
            },
            Look::Bob => Lines {
                hello: &["Hehe. Found you!", "You should see the other guy."],
                idle: &["I cut my own hair. Can you tell?", "Hehehe.", "Let's go on an adventure!", "Bandages are basically stickers."],
                pat: &["Hehe! Again!", "Careful, I'm a bit crumpled."],
                poke: &["Poke war? Poke war!", "Hehe, missed the bruise."],
                held: &["WHEEE!", "Throw me! Throw me!"],
                landed: &["Again! Again!", "Nothing broken! Probably."],
                woken: &["I'm up! What'd I miss?", "Dreamt I was winning."],
                sulk: &["Okay, truce! Truce!"],
                sit: &["Pit stop!", "Sitting is hard. Hehe."],
                chair: &["Feet off the floor! Hehe.", "Spinny chair next time!"],
                yawned: &["Not tired! Nope!", "Hehe, I saw your tonsils too."],
                danced: &["Encore! Encore!", "Did you see the spin?!"],
            },
            Look::Pip => Lines {
                hello: &["Ta-da! Missed me?", "Aha. Just who I needed."],
                idle: &["I have a plan. It's mostly snacks.", "Guess what I hid. Go on.", "You look like someone who needs a break.", "I'm not up to anything. Why?"],
                pat: &["Yes, yes. Well earned.", "Mind the clips!"],
                poke: &["Ooh, brave.", "I'm writing that down."],
                held: &["My carriage has arrived!", "Onward! To the snacks!"],
                landed: &["A perfect landing. Naturally.", "All part of the plan."],
                woken: &["I was scheming. Eyes closed.", "Who told you I was asleep?"],
                sulk: &["Fine. No secret for you."],
                sit: &["Secret meeting. Floor level.", "Come closer. I have an idea."],
                chair: &["My throne. Obviously.", "The meeting may begin."],
                yawned: &["Plotting is tiring.", "That was a decoy yawn."],
                danced: &["Applause goes here.", "Rehearsed it for minutes."],
            },
            Look::Mira => Lines {
                hello: &["There you are. I was winning without you.", "Good. My audience is here."],
                idle: &["I'd help, but then you'd learn nothing.", "That's one way to do it.", "I already know how this ends.", "Not bad. I said not bad."],
                pat: &["Acceptable. Continue.", "Mind the hair. It took effort."],
                poke: &["One point to you. One.", "Bold. Wrong, but bold."],
                held: &["Careful. Priceless cargo.", "Finally, a proper view."],
                landed: &["Graceful. You may say it.", "The floor lost."],
                woken: &["I was letting you catch up.", "Hm? Did I win?"],
                sulk: &["You've lost speaking privileges."],
                sit: &["I'll judge from down here.", "Even I take breaks."],
                chair: &["The best seat. Naturally.", "This will do."],
                yawned: &["Winning is exhausting.", "Perfect form, even then."],
                danced: &["You're welcome.", "Try to keep up next time."],
            },
            Look::Rei => Lines {
                hello: &["Oh. Hey.", "You're here. Okay."],
                idle: &["I finished that in my head already.", "Mm. Don't mind me.", "You missed a comma. Somewhere.", "The coat's fine. It lives like this."],
                pat: &["...You're messing up the mess.", "Mm. Okay."],
                poke: &["I'm awake. Technically.", "Yes?"],
                held: &["This is new.", "I weigh less than I look."],
                landed: &["Calculated.", "The coat broke my fall."],
                woken: &["I was solving something.", "Did I miss anything? No?"],
                sulk: &["I'll be over here. Thinking."],
                sit: &["Floor's good for thinking.", "Five minutes. Maybe ten."],
                chair: &["A chair. Efficient.", "Good. Now I can think."],
                yawned: &["Late night. Good book.", "Sleep is a rumour."],
                danced: &["That was statistics.", "Please forget that."],
            },
            Look::Sora => Lines {
                hello: &["Ah. Right on time.", "Good to see you. Shall we?"],
                idle: &["No rush. It will get done.", "Tea would be nice about now.", "Everything's in order.", "You worry more than the work does."],
                pat: &["How kind. Mind the ribbon.", "You may."],
                poke: &["Did you need something?", "Precise. Well aimed."],
                held: &["Lovely view, thank you.", "Do take your time."],
                landed: &["Not a button out of place.", "Quite all right."],
                woken: &["Good morning. Or evening.", "I was resting my glasses."],
                sulk: &["I'll wait until you're finished."],
                sit: &["The floor has its charms.", "Join me, if you like."],
                chair: &["Much obliged.", "Now this is civilised."],
                yawned: &["Pardon me.", "How unlike me."],
                danced: &["One keeps in practice.", "Thank you, thank you."],
            },
            Look::Zephyr => Lines {
                hello: &["At last. The shadows whispered of you.", "You summoned me. Wisely."],
                idle: &["The cape stays on.", "Darkness gathers. Or it's lunchtime.", "I sense a great task. Yours.", "Even the night saves its files."],
                pat: &["You dare... continue.", "None may touch the hair. Except you."],
                poke: &["Who strikes at me?!", "A worthy attack."],
                held: &["I ascend!", "Behold! Flight!"],
                landed: &["The ground trembles.", "I meant to descend."],
                woken: &["I dreamt of thrones.", "Who disturbs the darkness?"],
                sulk: &["I turn my cape on you."],
                sit: &["I rest. The realm may wait.", "A humble throne. It will do."],
                chair: &["At last, my throne.", "Kneel. Or don't. It's fine."],
                yawned: &["Even shadows tire.", "A yawn from the abyss."],
                danced: &["The prophecy is complete.", "Tell the bards."],
            },
            Look::Kaelen => Lines {
                hello: &["Back again. Figures.", "You. Good. I guess."],
                idle: &["Deadlines. They always find you.", "I've seen worse code. Not often.", "Coffee's cold. So's the world.", "Trust no one. Back up your files."],
                pat: &["...Tell anyone and I deny it.", "Watch the shades."],
                poke: &["Careful, kid.", "I've been poked by worse."],
                held: &["I'm too old for this.", "Easy. The coat's vintage."],
                landed: &["Had worse landings.", "My knees heard that."],
                woken: &["I was watching. Eyes closed.", "One eye was open. Probably."],
                sulk: &["Not my case."],
                sit: &["My knees thank you.", "Long day. They all are."],
                chair: &["About time.", "Best thing that's happened all day."],
                yawned: &["Been up since Tuesday.", "Coffee stopped working."],
                danced: &["That never happened.", "Cost me my good knee."],
            },
            Look::Bram => Lines {
                hello: &["Oh! Hello. You smell like tea.", "There you are. I kept your spot warm."],
                idle: &["A leaf fell. I saw it.", "My mushrooms say hi.", "No hurry. Moss takes years.", "Is that rain? No? All right."],
                pat: &["Mmm. Right on the moss.", "That's the spot."],
                poke: &["Oof. Squishy, isn't it?", "Boop yourself."],
                held: &["Oh! I'm a bird.", "Mind the mushrooms!"],
                landed: &["Soft landing. I brought my own.", "Thump. That was me."],
                woken: &["Is it spring?", "Mm. I dreamt of honey."],
                sulk: &["I'm a rock now. A mossy one."],
                sit: &["Down we go. Oof.", "The ground is nice here."],
                chair: &["This stump is older than us.", "Stump! My favourite."],
                yawned: &["That was a winter yawn.", "Hibernation called."],
                danced: &["Did the forest see?", "My leaves are dizzy."],
            },
            Look::Ponytail => Lines {
                hello: &["You're late.", "Hmph. Finally."],
                idle: &["Sit up straight.", "Focus. I'm watching.", "That tab isn't work.", "...You're doing fine. Don't make it weird."],
                pat: &["H-hey. My hair.", "...Tch. Fine."],
                poke: &["Excuse me?", "Do that again. I dare you."],
                held: &["Put me DOWN.", "This is undignified."],
                landed: &["Unbelievable.", "We're not discussing that."],
                woken: &["I was thinking. Deeply.", "You saw nothing."],
                sulk: &["We're done here."],
                sit: &["I'm supervising.", "Good posture. Take notes."],
                chair: &["Back straight. Like this.", "Finally, a proper chair."],
                yawned: &["I did not yawn.", "Your work is boring me."],
                danced: &["Tell no one.", "That was exercise."],
            },
        }
    }
}

/// Exact Swift `Codable` field names (`camelCase`), defaulting missing fields from `Style::sailor()`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Style {
    pub hair: Hair,
    pub fringe: Fringe,
    pub tied: Tied,
    pub tufts: bool,
    pub hair_colour: HairColour,
    pub eyes: EyeShape,
    pub eye_colour: EyeColour,
    pub brows: Brows,
    pub mouth: Mouth,
    pub plaster: bool,
    pub top: Top,
    pub top_colour: ClothColour,
    pub top_pattern: Pattern,
    pub bottom: Bottom,
    pub skirt_colour: ClothColour,
    pub bottom_pattern: Pattern,
    pub worn_hem: bool,
    pub legs: Legwear,
    pub leg_colour: LegColour,
    pub bandage: bool,
    pub shoes: Shoes,
    pub shoe_colour: ShoeColour,
    pub headwear: Headwear,
    pub glasses: bool,
    pub shades: bool,
    pub gloves: bool,
    pub scarf: bool,
    pub apron: bool,
    pub extra_colour: ClothColour,
    pub gender: Gender,
    pub height: Height,
    pub nature: Look,
}

impl Default for Style {
    fn default() -> Self {
        Self::sailor()
    }
}

impl Style {
    /// Noa as in `art/original-smooth.webp` (`Style.sailor` in Swift).
    pub fn sailor() -> Self {
        Self {
            hair: Hair::Original,
            fringe: Fringe::Original,
            tied: Tied::Original,
            tufts: true,
            hair_colour: HairColour::Ash,
            eyes: EyeShape::Calm,
            eye_colour: EyeColour::Slate,
            brows: Brows::Level,
            mouth: Mouth::Flat,
            plaster: false,
            top: Top::Sailor,
            top_colour: ClothColour::Original,
            top_pattern: Pattern::Plain,
            bottom: Bottom::Skirt,
            skirt_colour: ClothColour::Charcoal,
            bottom_pattern: Pattern::Plain,
            worn_hem: false,
            legs: Legwear::Tights,
            leg_colour: LegColour::Umber,
            bandage: false,
            shoes: Shoes::Loafers,
            shoe_colour: ShoeColour::Espresso,
            headwear: Headwear::None,
            glasses: false,
            shades: false,
            gloves: false,
            scarf: false,
            apron: false,
            extra_colour: ClothColour::Wine,
            gender: Gender::Female,
            height: Height::Medium,
            nature: Look::Original,
        }
    }

    pub fn tie(&self) -> Tied {
        if !self.headwear.covers() {
            return self.tied;
        }
        match self.tied {
            Tied::High => Tied::Low,
            Tied::Twins => Tied::LowTwins,
            Tied::Bun => Tied::LowBun,
            Tied::Buns => Tied::LowBuns,
            Tied::HalfTail | Tied::HalfBun | Tied::HalfTwins | Tied::Crown => Tied::Ribbon,
            other => other,
        }
    }

    pub fn gathered(&self) -> bool {
        let tie = self.tie();
        if tie == Tied::Original {
            matches!(self.hair, Hair::Buns | Hair::Ponytail)
        } else {
            !tie.half()
        }
    }

    /// The parts that need her built again. A new face, height or nature does not.
    pub fn build_key(&self) -> Style {
        if self.gender == Gender::Companion {
            let mut s = self.nature.style();
            s.top_colour = self.top_colour;
            s.skirt_colour = self.skirt_colour;
            s.scarf = self.scarf;
            if self.scarf {
                s.extra_colour = self.extra_colour;
            }
            return s;
        }
        let mut s = self.clone();
        s.eyes = EyeShape::Calm;
        s.eye_colour = EyeColour::Slate;
        s.brows = Brows::Level;
        s.mouth = Mouth::Flat;
        s.height = Height::Medium;
        s.nature = Look::Original;
        s.plaster = self.plaster && self.legs != Legwear::Tights;
        s
    }

    /// Three colours that tell it apart in a list.
    pub fn dots(&self) -> [V3; 3] {
        if self.gender == Gender::Companion {
            [
                self.top_colour.tone().unwrap_or_else(|| rgb(150.0, 104.0, 72.0)),
                self.skirt_colour.tone().unwrap_or_else(|| rgb(124.0, 146.0, 78.0)),
                if self.scarf {
                    self.extra_colour.dot()
                } else {
                    rgb(192.0, 82.0, 66.0)
                },
            ]
        } else {
            [
                self.hair_colour.dot(),
                self.top_colour.tone().unwrap_or_else(|| self.top.cloth()),
                self.eye_colour.dot(),
            ]
        }
    }

    /// Top of the head in body heights, matching `Room.swift`.
    pub fn crown(&self) -> f32 {
        if self.gender == Gender::Companion {
            0.88 * self.height.scale()
        } else {
            0.95 * self.height.scale() + self.headwear.tall()
        }
    }

    /// Ensures a creature keeps to its own ways and a person to a person's.
    pub fn sanitize_nature(&mut self) {
        if (self.gender == Gender::Companion) != (self.nature.gender() == Gender::Companion) {
            self.nature = if self.gender == Gender::Companion {
                Look::Bram
            } else {
                Look::Original
            };
        }
    }

    /// Deserialize from JSON using `Style::sailor()` defaults + companion-nature validation.
    pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
        let mut s: Style = serde_json::from_str(json)?;
        // Swift sets `tufts = read(.tufts, hair == .original)`.
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
            if v.get("tufts").is_none() {
                s.tufts = s.hair == Hair::Original;
            }
        }
        s.sanitize_nature();
        Ok(s)
    }

    /// Random style keeping the requested gender.
    pub fn surprise(gender: Gender) -> Style {
        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        seed ^= COUNTER
            .fetch_add(0x9e37_79b9_7f4a_7c15, std::sync::atomic::Ordering::Relaxed)
            .rotate_left(17);
        let mut next = || -> u64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let pick = |rng: &mut dyn FnMut() -> u64, n: usize| (rng() as usize) % n;
        let coin = |rng: &mut dyn FnMut() -> u64| (rng() & 1) == 0;
        let one_in = |rng: &mut dyn FnMut() -> u64, n: u64| (rng() % n) == 0;

        if gender == Gender::Companion {
            let companions: Vec<Look> = Look::ALL
                .into_iter()
                .filter(|l| l.gender() == Gender::Companion)
                .collect();
            let mut s = companions[pick(&mut next, companions.len())].style();
            s.top_colour = ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())];
            s.skirt_colour = ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())];
            s.scarf = coin(&mut next);
            s.extra_colour = ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())];
            s.height = Height::ALL[pick(&mut next, Height::ALL.len())];
            return s;
        }
        let who_list: Vec<Look> = Look::ALL
            .into_iter()
            .filter(|l| l.gender() == gender)
            .collect();
        let bottom = if gender == Gender::Male {
            [Bottom::Trousers, Bottom::Trousers, Bottom::Shorts][pick(&mut next, 3)]
        } else {
            Bottom::ALL[pick(&mut next, Bottom::ALL.len())]
        };
        Style {
            hair: Hair::ALL[pick(&mut next, Hair::ALL.len())],
            fringe: if coin(&mut next) {
                Fringe::ALL[pick(&mut next, Fringe::ALL.len())]
            } else {
                Fringe::Original
            },
            tied: if coin(&mut next) {
                Tied::ALL[pick(&mut next, Tied::ALL.len())]
            } else {
                Tied::Original
            },
            tufts: coin(&mut next),
            hair_colour: HairColour::ALL[pick(&mut next, HairColour::ALL.len())],
            eyes: EyeShape::ALL[pick(&mut next, EyeShape::ALL.len())],
            eye_colour: EyeColour::ALL[pick(&mut next, EyeColour::ALL.len())],
            brows: Brows::ALL[pick(&mut next, Brows::ALL.len())],
            mouth: Mouth::ALL[pick(&mut next, Mouth::ALL.len())],
            plaster: one_in(&mut next, 5),
            top: Top::ALL[pick(&mut next, Top::ALL.len())],
            top_colour: ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())],
            top_pattern: if one_in(&mut next, 3) {
                Pattern::ALL[pick(&mut next, Pattern::ALL.len())]
            } else {
                Pattern::Plain
            },
            bottom,
            skirt_colour: ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())],
            bottom_pattern: if one_in(&mut next, 4) {
                Pattern::ALL[pick(&mut next, Pattern::ALL.len())]
            } else {
                Pattern::Plain
            },
            worn_hem: one_in(&mut next, 5),
            legs: Legwear::ALL[pick(&mut next, Legwear::ALL.len())],
            leg_colour: LegColour::ALL[pick(&mut next, LegColour::ALL.len())],
            bandage: one_in(&mut next, 5),
            shoes: Shoes::ALL[pick(&mut next, Shoes::ALL.len())],
            shoe_colour: ShoeColour::ALL[pick(&mut next, ShoeColour::ALL.len())],
            headwear: if coin(&mut next) {
                Headwear::ALL[pick(&mut next, Headwear::ALL.len())]
            } else {
                Headwear::None
            },
            glasses: one_in(&mut next, 4),
            shades: one_in(&mut next, 4),
            gloves: one_in(&mut next, 5),
            scarf: one_in(&mut next, 5),
            apron: one_in(&mut next, 8),
            extra_colour: ClothColour::ALL[pick(&mut next, ClothColour::ALL.len())],
            gender,
            height: Height::ALL[pick(&mut next, Height::ALL.len())],
            nature: who_list[pick(&mut next, who_list.len())],
        }
    }
}

impl Hair {
    pub const ALL: [Hair; 22] = [
        Hair::Original,
        Hair::Blazer,
        Hair::Buns,
        Hair::Bob,
        Hair::Ponytail,
        Hair::Pixie,
        Hair::Rounded,
        Hair::NeatBob,
        Hair::Lob,
        Hair::Layered,
        Hair::Long,
        Hair::Hime,
        Hair::Waves,
        Hair::Curls,
        Hair::Mullet,
        Hair::Wolf,
        Hair::Wild,
        Hair::Crop,
        Hair::Tousled,
        Hair::Spiky,
        Hair::ShoulderTail,
        Hair::Swept,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Hair::Original => "Long, Layered",
            Hair::Blazer => "Long Shag",
            Hair::Buns => "Space Buns",
            Hair::Bob => "Choppy Bob",
            Hair::Ponytail => "Side Ponytail",
            Hair::Pixie => "Pixie",
            Hair::Rounded => "Rounded",
            Hair::NeatBob => "Neat Bob",
            Hair::Lob => "Lob",
            Hair::Layered => "Layered",
            Hair::Long => "Long",
            Hair::Hime => "Hime Cut",
            Hair::Waves => "Waves",
            Hair::Curls => "Curls",
            Hair::Mullet => "Mullet",
            Hair::Wolf => "Wolf Cut",
            Hair::Wild => "Wild",
            Hair::Crop => "Crop",
            Hair::Tousled => "Tousled",
            Hair::Spiky => "Spiky",
            Hair::ShoulderTail => "Shoulder Tail",
            Hair::Swept => "Swept Back",
        }
    }
}

impl Fringe {
    pub const ALL: [Fringe; 7] = [
        Fringe::Original,
        Fringe::Blunt,
        Fringe::Short,
        Fringe::Wispy,
        Fringe::Curtain,
        Fringe::Side,
        Fringe::Back,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Fringe::Original => "As designed",
            Fringe::Blunt => "Blunt",
            Fringe::Short => "Short",
            Fringe::Wispy => "Wispy",
            Fringe::Curtain => "Curtain",
            Fringe::Side => "Side",
            Fringe::Back => "Back",
        }
    }
}

impl Tied {
    pub const ALL: [Tied; 18] = [
        Tied::Original,
        Tied::High,
        Tied::Low,
        Tied::Side,
        Tied::Twins,
        Tied::LowTwins,
        Tied::Braids,
        Tied::SideBraid,
        Tied::Bun,
        Tied::LowBun,
        Tied::Buns,
        Tied::LowBuns,
        Tied::HalfTail,
        Tied::HalfBun,
        Tied::HalfTwins,
        Tied::Ribbon,
        Tied::Twist,
        Tied::Crown,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Tied::Original => "As designed",
            Tied::High => "High Ponytail",
            Tied::Low => "Low Ponytail",
            Tied::Side => "Side Ponytail",
            Tied::Twins => "Twin Tails",
            Tied::LowTwins => "Low Twin Tails",
            Tied::Braids => "Braids",
            Tied::SideBraid => "Side Braid",
            Tied::Bun => "Bun",
            Tied::LowBun => "Low Bun",
            Tied::Buns => "Twin Buns",
            Tied::LowBuns => "Low Twin Buns",
            Tied::HalfTail => "Half Up",
            Tied::HalfBun => "Half Bun",
            Tied::HalfTwins => "Half Twin Tails",
            Tied::Ribbon => "Ribbon",
            Tied::Twist => "Twist",
            Tied::Crown => "Crown Braid",
        }
    }
}

impl HairColour {
    pub const ALL: [HairColour; 15] = [
        HairColour::Ash,
        HairColour::Red,
        HairColour::Lilac,
        HairColour::Rose,
        HairColour::Sand,
        HairColour::Black,
        HairColour::Brown,
        HairColour::Honey,
        HairColour::Pink,
        HairColour::Blue,
        HairColour::Mint,
        HairColour::Silver,
        HairColour::Apricot,
        HairColour::Gold,
        HairColour::White,
    ];
    pub fn label(self) -> &'static str {
        match self {
            HairColour::Ash => "Ash",
            HairColour::Red => "Red",
            HairColour::Lilac => "Lilac",
            HairColour::Rose => "Rose",
            HairColour::Sand => "Sand",
            HairColour::Black => "Black",
            HairColour::Brown => "Brown",
            HairColour::Honey => "Honey",
            HairColour::Pink => "Pink",
            HairColour::Blue => "Blue",
            HairColour::Mint => "Mint",
            HairColour::Silver => "Silver",
            HairColour::Apricot => "Apricot",
            HairColour::Gold => "Gold",
            HairColour::White => "White",
        }
    }
    pub fn dot(self) -> V3 {
        self.tones().0
    }
}

impl EyeShape {
    pub const ALL: [EyeShape; 7] = [
        EyeShape::Calm,
        EyeShape::Sleepy,
        EyeShape::Bright,
        EyeShape::Sharp,
        EyeShape::Gentle,
        EyeShape::Sly,
        EyeShape::Dots,
    ];
    pub fn label(self) -> &'static str {
        match self {
            EyeShape::Calm => "Calm",
            EyeShape::Sleepy => "Sleepy",
            EyeShape::Bright => "Bright",
            EyeShape::Sharp => "Sharp",
            EyeShape::Gentle => "Gentle",
            EyeShape::Sly => "Sly",
            EyeShape::Dots => "Dots",
        }
    }
}

impl EyeColour {
    pub const ALL: [EyeColour; 10] = [
        EyeColour::Slate,
        EyeColour::Stone,
        EyeColour::Plum,
        EyeColour::Dusk,
        EyeColour::Moss,
        EyeColour::Blue,
        EyeColour::Green,
        EyeColour::Amber,
        EyeColour::Violet,
        EyeColour::Red,
    ];
    pub fn label(self) -> &'static str {
        match self {
            EyeColour::Slate => "Slate",
            EyeColour::Stone => "Stone",
            EyeColour::Plum => "Plum",
            EyeColour::Dusk => "Dusk",
            EyeColour::Moss => "Moss",
            EyeColour::Blue => "Blue",
            EyeColour::Green => "Green",
            EyeColour::Amber => "Amber",
            EyeColour::Violet => "Violet",
            EyeColour::Red => "Red",
        }
    }
    pub fn dot(self) -> V3 {
        let c = self.tones().0[0];
        V3::new(c[0], c[1], c[2]) / 255.0
    }
}

impl Brows {
    pub const ALL: [Brows; 4] = [Brows::Level, Brows::Soft, Brows::Raised, Brows::Stern];
    pub fn label(self) -> &'static str {
        match self {
            Brows::Level => "Level",
            Brows::Soft => "Soft",
            Brows::Raised => "Raised",
            Brows::Stern => "Stern",
        }
    }
}

impl Mouth {
    pub const ALL: [Mouth; 7] = [
        Mouth::Flat,
        Mouth::Small,
        Mouth::Smile,
        Mouth::Cat,
        Mouth::Smirk,
        Mouth::Grin,
        Mouth::Frown,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Mouth::Flat => "Flat",
            Mouth::Small => "Small",
            Mouth::Smile => "Smile",
            Mouth::Cat => "Cat",
            Mouth::Smirk => "Smirk",
            Mouth::Grin => "Grin",
            Mouth::Frown => "Frown",
        }
    }
}

impl Bottom {
    pub const ALL: [Bottom; 3] = [Bottom::Skirt, Bottom::Trousers, Bottom::Shorts];
    pub fn label(self) -> &'static str {
        match self {
            Bottom::Skirt => "Pleated Skirt",
            Bottom::Trousers => "Trousers",
            Bottom::Shorts => "Shorts",
        }
    }
}

impl Pattern {
    pub const ALL: [Pattern; 7] = [
        Pattern::Plain,
        Pattern::Stripes,
        Pattern::Plaid,
        Pattern::Check,
        Pattern::Dots,
        Pattern::Camo,
        Pattern::Quilted,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Pattern::Plain => "Plain",
            Pattern::Stripes => "Stripes",
            Pattern::Plaid => "Plaid",
            Pattern::Check => "Check",
            Pattern::Dots => "Dots",
            Pattern::Camo => "Camo",
            Pattern::Quilted => "Quilted",
        }
    }
}

impl ClothColour {
    pub const ALL: [ClothColour; 18] = [
        ClothColour::Original,
        ClothColour::Charcoal,
        ClothColour::Black,
        ClothColour::Navy,
        ClothColour::Blue,
        ClothColour::Sky,
        ClothColour::Green,
        ClothColour::Olive,
        ClothColour::Mustard,
        ClothColour::Camel,
        ClothColour::Brown,
        ClothColour::Wine,
        ClothColour::Red,
        ClothColour::Pink,
        ClothColour::Lilac,
        ClothColour::Grey,
        ClothColour::Cream,
        ClothColour::White,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ClothColour::Original => "As designed",
            ClothColour::Charcoal => "Charcoal",
            ClothColour::Black => "Black",
            ClothColour::Navy => "Navy",
            ClothColour::Blue => "Blue",
            ClothColour::Sky => "Sky",
            ClothColour::Green => "Green",
            ClothColour::Olive => "Olive",
            ClothColour::Mustard => "Mustard",
            ClothColour::Camel => "Camel",
            ClothColour::Brown => "Brown",
            ClothColour::Wine => "Wine",
            ClothColour::Red => "Red",
            ClothColour::Pink => "Pink",
            ClothColour::Lilac => "Lilac",
            ClothColour::Grey => "Grey",
            ClothColour::Cream => "Cream",
            ClothColour::White => "White",
        }
    }
}

impl Legwear {
    pub const ALL: [Legwear; 3] = [Legwear::Tights, Legwear::Loose, Legwear::Short];
    pub fn label(self) -> &'static str {
        match self {
            Legwear::Tights => "Tights",
            Legwear::Loose => "Loose Socks",
            Legwear::Short => "Short Socks",
        }
    }
}

impl LegColour {
    pub const ALL: [LegColour; 8] = [
        LegColour::Umber,
        LegColour::Charcoal,
        LegColour::Black,
        LegColour::Navy,
        LegColour::Wine,
        LegColour::Grey,
        LegColour::Cream,
        LegColour::White,
    ];
    pub fn label(self) -> &'static str {
        match self {
            LegColour::Umber => "Umber",
            LegColour::Charcoal => "Charcoal",
            LegColour::Black => "Black",
            LegColour::Navy => "Navy",
            LegColour::Wine => "Wine",
            LegColour::Grey => "Grey",
            LegColour::Cream => "Cream",
            LegColour::White => "White",
        }
    }
}

impl Shoes {
    pub const ALL: [Shoes; 5] = [
        Shoes::Loafers,
        Shoes::Canvas,
        Shoes::Boots,
        Shoes::Laced,
        Shoes::Strapped,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Shoes::Loafers => "Loafers",
            Shoes::Canvas => "Canvas Shoes",
            Shoes::Boots => "Boots",
            Shoes::Laced => "Laced Boots",
            Shoes::Strapped => "Strapped Boots",
        }
    }
}

impl ShoeColour {
    pub const ALL: [ShoeColour; 8] = [
        ShoeColour::Espresso,
        ShoeColour::Brown,
        ShoeColour::Tan,
        ShoeColour::Plum,
        ShoeColour::Black,
        ShoeColour::Navy,
        ShoeColour::Red,
        ShoeColour::White,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ShoeColour::Espresso => "Espresso",
            ShoeColour::Brown => "Brown",
            ShoeColour::Tan => "Tan",
            ShoeColour::Plum => "Plum",
            ShoeColour::Black => "Black",
            ShoeColour::Navy => "Navy",
            ShoeColour::Red => "Red",
            ShoeColour::White => "White",
        }
    }
}

impl Headwear {
    pub const ALL: [Headwear; 8] = [
        Headwear::None,
        Headwear::Beanie,
        Headwear::Cap,
        Headwear::Beret,
        Headwear::Witch,
        Headwear::Headband,
        Headwear::Bow,
        Headwear::Clip,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Headwear::None => "None",
            Headwear::Beanie => "Beanie",
            Headwear::Cap => "Cap",
            Headwear::Beret => "Beret",
            Headwear::Witch => "Witch Hat",
            Headwear::Headband => "Headband",
            Headwear::Bow => "Bow",
            Headwear::Clip => "Clips and Ribbon",
        }
    }
}

/// A look with a name. The starting ones are always there; the rest are the user's own.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub style: Style,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct ClosetFile {
    #[serde(default)]
    worn: Option<Style>,
    #[serde(default)]
    presets: Vec<Preset>,
    #[serde(default)]
    mira_herself: bool,
}

/// Returns the default app data directory (`%APPDATA%\openwaifu`).
pub fn app_data_dir() -> std::path::PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        std::path::PathBuf::from(appdata).join("openwaifu")
    } else if let Some(home) = std::env::var_os("USERPROFILE") {
        std::path::PathBuf::from(home).join("AppData").join("Roaming").join("openwaifu")
    } else {
        std::path::PathBuf::from(".")
    }
}

/// Saved looks, kept in `%APPDATA%\openwaifu\closet.json` (port of `Closet` in `Style.swift`).
pub struct Closet {
    path: std::path::PathBuf,
    saved: Vec<Preset>,
    worn: Style,
    mira_herself: bool,
}

impl Closet {
    pub fn starters() -> Vec<Preset> {
        let mut list: Vec<Preset> = Look::ALL
            .into_iter()
            .map(|l| Preset {
                name: l.label().to_string(),
                style: l.style(),
            })
            .collect();
        let make = |name: &str, look: Look, f: &dyn Fn(&mut Style)| {
            let mut s = look.style();
            s.worn_hem = false;
            s.bandage = false;
            f(&mut s);
            Preset {
                name: name.to_string(),
                style: s,
            }
        };
        list.extend([
            make("Lazy Sunday", Look::Bob, &|s| {
                s.top = Top::Hoodie;
                s.top_colour = ClothColour::Sky;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Grey;
                s.shoes = Shoes::Canvas;
            }),
            make("Winter Walk", Look::Original, &|s| {
                s.top = Top::Duffle;
                s.top_colour = ClothColour::Original;
                s.scarf = true;
                s.headwear = Headwear::Beanie;
                s.extra_colour = ClothColour::Wine;
                s.shoes = Shoes::Boots;
            }),
            make("Rainy Trench", Look::Blazer, &|s| {
                s.top = Top::Trench;
                s.top_colour = ClothColour::Original;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Charcoal;
                s.headwear = Headwear::Beret;
                s.extra_colour = ClothColour::Wine;
            }),
            make("Gym Class", Look::Ponytail, &|s| {
                s.top = Top::Track;
                s.top_colour = ClothColour::Original;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Navy;
                s.shoes = Shoes::Canvas;
            }),
            make("Corner Café", Look::Buns, &|s| {
                s.top = Top::Shirt;
                s.top_colour = ClothColour::Original;
                s.apron = true;
                s.extra_colour = ClothColour::Green;
                s.skirt_colour = ClothColour::Brown;
            }),
            make("Seaside", Look::Bob, &|s| {
                s.top = Top::Tee;
                s.top_colour = ClothColour::White;
                s.top_pattern = Pattern::Stripes;
                s.bottom = Bottom::Shorts;
                s.skirt_colour = ClothColour::Navy;
                s.headwear = Headwear::Cap;
                s.extra_colour = ClothColour::Red;
                s.legs = Legwear::Short;
                s.shoes = Shoes::Canvas;
            }),
            make("Library Day", Look::Ponytail, &|s| {
                s.top = Top::Sweater;
                s.top_colour = ClothColour::Original;
                s.skirt_colour = ClothColour::Wine;
                s.bottom_pattern = Pattern::Plaid;
                s.glasses = true;
            }),
            make("Little Witch", Look::Original, &|s| {
                s.top = Top::Pinafore;
                s.top_colour = ClothColour::Original;
                s.skirt_colour = ClothColour::Black;
                s.headwear = Headwear::Witch;
                s.extra_colour = ClothColour::Black;
                s.shoes = Shoes::Boots;
            }),
            make("Pyjamas", Look::Buns, &|s| {
                s.top = Top::Jersey;
                s.top_colour = ClothColour::Pink;
                s.top_pattern = Pattern::Dots;
                s.bottom = Bottom::Trousers;
                s.skirt_colour = ClothColour::Pink;
                s.bottom_pattern = Pattern::Dots;
            }),
        ]);
        list
    }

    pub fn load_default() -> Self {
        Self::load(&app_data_dir())
    }

    pub fn load(dir: &std::path::Path) -> Self {
        let path = dir.join("closet.json");
        let mut saved = Vec::new();
        let mut worn = Look::Original.style();
        let mut mira_herself = false;
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                mira_herself = val
                    .get("mira_herself")
                    .or_else(|| val.get("miraHerself"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                // Read one preset at a time, so one that no longer fits does not lose the others.
                if let Some(arr) = val.get("presets").and_then(|v| v.as_array()) {
                    for entry in arr {
                        if let Ok(mut p) = serde_json::from_value::<Preset>(entry.clone()) {
                            p.style.sanitize_nature();
                            saved.push(p);
                        }
                    }
                }
                if let Some(w_val) = val.get("worn") {
                    if let Ok(mut s) = serde_json::from_value::<Style>(w_val.clone()) {
                        s.sanitize_nature();
                        if !mira_herself {
                            mira_herself = true;
                            let mut own = s.clone();
                            own.nature = Look::Mira;
                            if s.nature == Look::Pip && own == Look::Mira.style() {
                                s = own;
                            }
                        }
                        worn = s;
                    }
                }
            }
        }
        Self {
            path,
            saved,
            worn,
            mira_herself,
        }
    }

    pub fn saved(&self) -> &[Preset] {
        &self.saved
    }

    pub fn all(&self) -> Vec<Preset> {
        let mut list = Self::starters();
        list.extend(self.saved.iter().cloned());
        list
    }

    pub fn is_starter(p: &Preset) -> bool {
        Self::starters().iter().any(|s| s == p)
    }

    pub fn worn(&self) -> &Style {
        &self.worn
    }

    pub fn set_worn(&mut self, style: Style) {
        self.worn = style;
        self.persist();
    }

    pub fn save(&mut self, name: &str, style: Style) -> bool {
        let name = name.trim();
        if name.is_empty()
            || Self::starters()
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(name))
        {
            return false;
        }
        if let Some(existing) = self
            .saved
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(name))
        {
            *existing = Preset {
                name: name.to_string(),
                style,
            };
        } else {
            self.saved.push(Preset {
                name: name.to_string(),
                style,
            });
        }
        self.persist();
        true
    }

    pub fn remove(&mut self, name: &str) {
        self.saved.retain(|p| !p.name.eq_ignore_ascii_case(name));
        self.persist();
    }

    fn persist(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let data = ClosetFile {
            worn: Some(self.worn.clone()),
            presets: self.saved.clone(),
            mira_herself: self.mira_herself,
        };
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = std::fs::write(&self.path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sailor_roundtrips_with_swift_raw_names() {
        let s = Style::sailor();
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"hair\":\"original\""));
        assert!(json.contains("\"top\":\"original\""));
        assert!(json.contains("\"hairColour\":\"ash\""));
        assert!(json.contains("\"legColour\":\"umber\""));
        assert!(json.contains("\"shoeColour\":\"espresso\""));
        let decoded: Style = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, s);
    }

    #[test]
    fn partial_json_defaults_missing_fields_from_sailor() {
        let decoded: Style = serde_json::from_str(r#"{"hair":"original"}"#).unwrap();
        assert_eq!(decoded, Style::sailor());
    }

    #[test]
    fn closet_starters_and_build_keys_match_swift() {
        assert_eq!(Closet::starters().len(), 12 + 9);
        assert_eq!(Look::PEOPLE.len(), 11);
        assert_eq!(Top::ALL.len(), 19);
        assert_eq!(Top::Officer.rows().len(), Top::Officer.shape().len() + 4);
        assert_eq!(Look::Original.style().top, Top::Pinafore);
        assert_eq!(Look::Original.label(), "Noa");
        assert_eq!(Look::Bram.gender(), Gender::Companion);
        let mut bram = Look::Bram.style();
        let key1 = bram.build_key();
        bram.hair = Hair::Buns;
        bram.top = Top::Hoodie;
        assert_eq!(bram.build_key(), key1, "human clothes do not rebuild Bram");
        bram.scarf = true;
        assert_ne!(bram.build_key(), key1, "scarf rebuilds Bram");
        for _ in 0..20 {
            let s = Style::surprise(Gender::Companion);
            assert_eq!(s.gender, Gender::Companion);
            assert_eq!(s.nature.gender(), Gender::Companion);
        }
        let mixed = Style::from_json_str(&serde_json::to_string(&{
            let mut x = Look::Pip.style();
            x.gender = Gender::Companion;
            x
        }).unwrap()).unwrap();
        assert_eq!(mixed.nature, Look::Bram);
    }
}
