use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat3, Quat, Vec2, Vec3};

use crate::core::body::{Body, BuiltMesh, DrawPart, MaterialKind, TexSlot};
use crate::core::creature::{joined, pop, turned, world_orientation, world_point};
use crate::core::face::Expression;
use crate::core::mesh::{Mesh, Ring, V3, ball, rgb, skin_rings, smooth};
use crate::core::pose::Pose;
use crate::core::press;
use crate::core::skin::SceneGraph;
use crate::core::style::Gender;

/// Small things she does when nobody asks anything of her. Those with a desk or a stretch in them happen on the chair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Habit {
    Sigh,
    Tilt,
    Twirl,
    Fiddle,
    Phone,
    Lean,
    Examine,
    Turn,
    Stare,
    Can,
    Shiver,
    Nails,
    Reach,
    Prop,
    Pen,
    Steeple,
    Trace,
    Rest,
    Paper,
    Study,
    Clock,
    Listen,
    Popcorn,
    // Only for companions.
    Scratch,
    Sniff,
    Water,
    Acorn,
}

/// One arm: swing, out, elbow, elbow out, then palm, lift, wrist and how closed the hand is.
pub type Arm = [f32; 8];

/// Solved so that each hand lands on its spot. Solve again rather than guess if arm lengths change.
#[rustfmt::skip]
pub static ARMS: [(&str, [Arm; 2]); 27] = [
    ("can", [[0.350, 0.402, 2.312, 1.475, 1.523, 0.270, 0.614, 1.400], [0.354, 0.397, 2.315, 1.508, 1.539, 0.320, 0.645, 1.400]]),
    ("examine", [[1.030, 0.404, 1.620, 0.543, 1.342, 0.015, -0.100, 2.000], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("fiddle", [[0.248, 0.431, 0.890, -1.569, -1.330, 1.000, -0.755, 2.200], [0.220, 0.469, 0.757, -1.628, -1.227, 1.000, -0.591, 2.200]]),
    ("nails", [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.354, 0.564, 1.833, -0.341, 0.958, 0.507, -0.487, 1.000]]),
    ("pen", [[1.141, 0.004, 1.435, -1.070, -1.243, 1.000, -1.000, 1.900], [1.183, 0.216, 0.271, -0.307, -1.524, 0.017, 0.291, 0.600]]),
    ("paper", [[0.299, 0.528, 1.122, -0.065, 0.405, 0.757, -0.666, 1.100], [0.277, 0.539, 1.169, -0.047, 0.605, 0.524, -0.722, 1.100]]),
    ("shut", [[0.468, 0.444, 0.976, -1.529, -0.986, 0.458, 0.235, 1.100], [0.462, 0.448, 0.984, -1.565, -1.007, 0.416, 0.235, 1.100]]),
    ("low", [[0.433, 0.467, 0.575, -0.186, 0.016, 0.747, -0.470, 1.100], [0.423, 0.467, 0.594, -0.200, 0.028, 0.730, -0.447, 1.100]]),
    ("clock", [[0.398, 0.400, 1.030, -1.710, -1.330, 0.447, 0.387, 1.000], [0.392, 0.384, 1.042, -1.727, -1.330, 0.431, 0.364, 1.000]]),
    ("study", [[1.293, 0.009, 0.170, -0.712, -1.137, -0.182, 0.197, 1.700], [1.181, 0.320, 0.297, -0.140, -1.326, -0.016, 0.290, 0.600]]),
    ("phone", [[0.429, 0.543, 1.097, -0.817, 0.132, 0.625, -0.795, 1.000], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("prop", [[1.395, -0.233, 2.396, 0.818, 0.690, 0.130, 0.263, 1.400], [1.286, 0.008, 0.063, -0.723, -1.700, 0.035, 0.232, 0.600]]),
    ("reach", [[-0.043, 2.801, 0.004, 0.661, -0.123, 0.028, 0.333, 0.800], [-0.036, 2.900, 0.000, 0.481, -0.113, 0.020, 0.367, 0.800]]),
    ("rest", [[1.014, 2.077, 0.752, 1.793, 1.019, 0.194, 0.131, 0.600], [1.010, 1.981, 2.304, -0.750, -1.556, -0.073, 0.172, 0.600]]),
    ("shiver", [[0.640, 0.151, 0.159, -1.663, -1.007, 0.063, 0.075, 1.000], [0.691, 0.117, 0.110, -1.444, -0.998, 0.097, 0.093, 1.000]]),
    ("sip", [[0.869, 0.297, 2.206, 0.748, 0.840, -0.114, 0.387, 1.400], [0.870, 0.324, 2.201, 0.692, 0.762, -0.171, 0.332, 1.400]]),
    ("steeple", [[1.218, 0.031, 1.358, -0.525, -0.888, 1.000, -0.897, 0.300], [1.268, -0.036, 0.577, -1.273, -1.256, 0.969, 0.414, 0.300]]),
    ("trace", [[1.093, 0.137, 0.392, -0.451, -1.623, -0.177, 0.111, 1.400], [1.091, 0.128, 0.355, -0.390, -1.601, -0.094, 0.187, 1.400]]),
    ("turn", [[0.332, 0.425, 0.676, -1.402, -1.026, 0.919, 0.080, 2.200], [0.339, 0.402, 0.703, -1.340, -0.787, 0.858, -0.359, 2.200]]),
    ("twirl", [[0.339, 0.580, 2.450, 0.057, 0.552, 0.360, 0.058, 2.600], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("ear", [[1.061, 0.941, 2.525, -0.375, -0.387, 0.460, 0.613, 0.700], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("tub", [[0.505, 0.826, 0.745, -1.490, -0.423, 0.387, 0.329, 1.100], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("dip", [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.915, 1.136, 1.471, -0.712, 0.272, -0.600, -0.621, 1.800]]),
    ("bite", [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.814, 0.828, 2.076, 0.333, 1.281, 0.409, -0.394, 1.800]]),
    ("nape", [[1.616, 0.660, 2.511, 0.227, -0.874, 0.078, 0.042, 0.700], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("bridge", [[1.010, 0.434, 2.268, 0.654, 1.559, 0.106, -0.015, 3.400], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
    ("wag", [[0.255, 0.471, 2.155, -0.064, -1.069, -0.088, 0.800, 3.600], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]]),
];

/// The thumb's two joints, folded over a fist.
pub const THUMB: [V3; 2] = [Vec3::new(0.8, 0.0, -0.3), Vec3::ZERO];

/// On for a while: rises over `soft` seconds from `a` and falls again from `b`.
pub fn during(time: f32, a: f32, b: f32, soft: f32) -> f32 {
    smooth(a, a + soft, time) * (1.0 - smooth(b, b + soft, time))
}

fn read_arm(t: &Pose, i: usize) -> Arm {
    [
        t.arm_swing[i],
        t.arm_out[i],
        t.elbow[i],
        t.elbow_out[i],
        t.palm[i],
        t.lift[i],
        t.wrist[i],
        t.curl[i],
    ]
}

fn write_arm(t: &mut Pose, i: usize, a: Arm) {
    t.arm_swing[i] = a[0];
    t.arm_out[i] = a[1];
    t.elbow[i] = a[2];
    t.elbow_out[i] = a[3];
    t.palm[i] = a[4];
    t.lift[i] = a[5];
    t.wrist[i] = a[6];
    t.curl[i] = a[7];
}

fn blend(a: Arm, b: Arm, k: f32) -> Arm {
    std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k)
}

fn take(t: &mut Pose, i: usize, name: &str) {
    if let Some(a) = Habit::arms(name) {
        write_arm(t, i, a[i]);
    }
}

fn take_mixed(t: &mut Pose, i: usize, name: &str, other: &str, k: f32) {
    if let (Some(a), Some(b)) = (Habit::arms(name), Habit::arms(other)) {
        write_arm(t, i, blend(a[i], b[i], k));
    }
}

fn both(t: &mut Pose, name: &str) {
    take(t, 0, name);
    take(t, 1, name);
}

impl Habit {
    pub const ALL: [Habit; 27] = [
        Habit::Sigh,
        Habit::Tilt,
        Habit::Twirl,
        Habit::Fiddle,
        Habit::Phone,
        Habit::Lean,
        Habit::Examine,
        Habit::Turn,
        Habit::Stare,
        Habit::Can,
        Habit::Shiver,
        Habit::Nails,
        Habit::Reach,
        Habit::Prop,
        Habit::Pen,
        Habit::Steeple,
        Habit::Trace,
        Habit::Rest,
        Habit::Paper,
        Habit::Study,
        Habit::Clock,
        Habit::Listen,
        Habit::Popcorn,
        Habit::Scratch,
        Habit::Sniff,
        Habit::Water,
        Habit::Acorn,
    ];
    /// The ones that come unasked, for whoever they suit. Listening and popcorn go with your music and films.
    pub const LITTLE: [Habit; 25] = [
        Habit::Sigh,
        Habit::Tilt,
        Habit::Twirl,
        Habit::Fiddle,
        Habit::Phone,
        Habit::Lean,
        Habit::Examine,
        Habit::Turn,
        Habit::Stare,
        Habit::Can,
        Habit::Shiver,
        Habit::Nails,
        Habit::Reach,
        Habit::Prop,
        Habit::Pen,
        Habit::Steeple,
        Habit::Trace,
        Habit::Rest,
        Habit::Paper,
        Habit::Study,
        Habit::Clock,
        Habit::Scratch,
        Habit::Sniff,
        Habit::Water,
        Habit::Acorn,
    ];

    /// The raw value it has in Swift.
    pub fn as_str(self) -> &'static str {
        match self {
            Habit::Sigh => "sigh",
            Habit::Tilt => "tilt",
            Habit::Twirl => "twirl",
            Habit::Fiddle => "fiddle",
            Habit::Phone => "phone",
            Habit::Lean => "lean",
            Habit::Examine => "examine",
            Habit::Turn => "turn",
            Habit::Stare => "stare",
            Habit::Can => "can",
            Habit::Shiver => "shiver",
            Habit::Nails => "nails",
            Habit::Reach => "reach",
            Habit::Prop => "prop",
            Habit::Pen => "pen",
            Habit::Steeple => "steeple",
            Habit::Trace => "trace",
            Habit::Rest => "rest",
            Habit::Paper => "paper",
            Habit::Study => "study",
            Habit::Clock => "clock",
            Habit::Listen => "listen",
            Habit::Popcorn => "popcorn",
            Habit::Scratch => "scratch",
            Habit::Sniff => "sniff",
            Habit::Water => "water",
            Habit::Acorn => "acorn",
        }
    }

    fn wild(self) -> bool {
        matches!(
            self,
            Habit::Scratch | Habit::Sniff | Habit::Water | Habit::Acorn
        )
    }

    /// Twirling hair and checking nails are only offered to the women. A companion has paws, so it does its own.
    pub fn suits(self, who: Gender) -> bool {
        match who {
            Gender::Companion => {
                self.wild()
                    || matches!(
                        self,
                        Habit::Sigh
                            | Habit::Tilt
                            | Habit::Stare
                            | Habit::Shiver
                            | Habit::Study
                            | Habit::Clock
                            | Habit::Listen
                            | Habit::Popcorn
                    )
            }
            Gender::Female => !self.wild(),
            Gender::Male => !self.wild() && !matches!(self, Habit::Twirl | Habit::Nails),
        }
    }

    pub fn label(self, who: Gender) -> &'static str {
        let her = who == Gender::Female;
        let paws = who == Gender::Companion;
        let pick = |a: &'static str, b: &'static str| if her { a } else { b };
        match self {
            Habit::Sigh => "Sigh",
            Habit::Tilt => pick("Tilt Her Head", "Tilt His Head"),
            Habit::Twirl => pick("Twirl Her Hair", "Twirl His Hair"),
            Habit::Fiddle if who == Gender::Male => "Straighten His Collar",
            Habit::Fiddle => "Fiddle with Her Bow",
            Habit::Phone => pick("Look at Her Phone", "Look at His Phone"),
            Habit::Lean => "Lean In",
            Habit::Examine => "Examine a Marble",
            Habit::Turn => "Turn a Marble Over",
            Habit::Stare => "Zone Out",
            Habit::Can => "Have a Warm Drink",
            Habit::Shiver if paws => "Shake Himself",
            Habit::Shiver => "Shiver",
            Habit::Nails => pick("Check Her Nails", "Check His Nails"),
            Habit::Reach => "Stretch on the Chair",
            Habit::Prop => pick("Rest Her Chin", "Rest His Chin"),
            Habit::Pen => "Tap a Pen",
            Habit::Steeple => pick("Press Her Fingertips", "Press His Fingertips"),
            Habit::Trace => "Trace the Desk",
            Habit::Rest => "Slump on the Desk",
            Habit::Paper => "Read the Newspaper",
            Habit::Study if paws => "Read a Book",
            Habit::Study => "Study",
            Habit::Clock => "Show the Clock",
            Habit::Listen if paws => "Drum on His Belly",
            Habit::Listen => "Listen to Music",
            Habit::Popcorn if paws => "Eat Honey",
            Habit::Popcorn => "Eat Popcorn",
            Habit::Scratch => "Scratch an Ear",
            Habit::Sniff => "Sniff the Air",
            Habit::Water => "Water His Moss",
            Habit::Acorn => "Find an Acorn",
        }
    }

    pub fn seated(self) -> bool {
        self.desk() || matches!(self, Habit::Reach | Habit::Paper | Habit::Popcorn)
    }

    pub fn desk(self) -> bool {
        matches!(
            self,
            Habit::Prop | Habit::Pen | Habit::Steeple | Habit::Trace | Habit::Rest | Habit::Study
        )
    }

    /// How many seconds it takes.
    pub fn length(self) -> f32 {
        match self {
            Habit::Sigh => 4.2,
            Habit::Tilt | Habit::Lean => 4.5,
            Habit::Reach => 4.0,
            Habit::Paper => 18.0,
            Habit::Study => 24.0,
            Habit::Listen => 12.0,
            Habit::Popcorn => 16.0,
            Habit::Phone | Habit::Rest | Habit::Prop => 11.0,
            Habit::Stare | Habit::Can | Habit::Pen => 9.0,
            _ => 7.0,
        }
    }

    pub fn arms(name: &str) -> Option<&'static [Arm; 2]> {
        ARMS.iter().find(|a| a.0 == name).map(|a| &a.1)
    }

    /// Her pose and face `time` seconds into it.
    pub fn shape(self, t: &mut Pose, e: &mut Expression, time: f32, clock: f32, peek: f32) {
        let during = |a: f32, b: f32, soft: f32| during(time, a, b, soft);
        if !matches!(self, Habit::Tilt | Habit::Lean | Habit::Clock) {
            t.head_yaw = 0.0;
            t.head_pitch = 0.0;
            t.yaw *= 0.4;
            e.gaze = [0.0, 0.0];
        }
        match self {
            Habit::Sigh => {
                // A breath in, then everything drops.
                let full = during(0.1, 1.1, 0.5);
                let out = smooth(1.2, 1.9, time) * (1.0 - smooth(3.3, 4.1, time));
                t.lean += -0.05 * full + 0.15 * out;
                t.head_pitch = -0.10 * full + 0.28 * out;
                t.arm_out += Vec2::splat(0.05 * full);
                t.arm_swing += Vec2::splat(0.16 * out);
                e.mouth = if out > 0.3 && time < 2.7 { 0.35 } else { 0.0 };
                e.lid = if out > 0.3 && time < 3.0 { 0.8 } else { 0.0 };
                e.gaze = [0.0, -0.5];
            }
            Habit::Tilt => {
                let on = during(0.0, 3.9, 0.35);
                t.head_roll = 0.30 * on;
                t.lean += 0.03 * on;
                t.roll += 0.02 * on;
            }
            Habit::Twirl => {
                take(t, 0, "twirl");
                t.point[0] = 1.0;
                t.wrist[0] += (clock * 4.2).sin() * 0.22;
                t.lift[0] += (clock * 4.2).cos() * 0.20;
                t.head_roll = -0.09;
                t.head_pitch = 0.03;
                t.yaw = 0.12;
                e.gaze = [0.75, 0.5];
            }
            Habit::Fiddle => {
                both(t, "fiddle");
                let tug = (clock * 3.4).sin() * 0.05 * during(0.8, 6.0, 0.5);
                t.elbow += Vec2::new(tug, -tug);
                t.wrist += Vec2::splat(tug) * 1.6;
                t.point = Vec2::splat(0.4);
                t.head_pitch = 0.26;
                e.gaze = [0.0, -1.0];
            }
            Habit::Phone => {
                take(t, 0, "phone");
                let flick = (clock * 1.7).sin().max(0.0).powi(6);
                t.lift[0] += flick * 0.05;
                t.head_pitch = 0.20 + flick * 0.01;
                t.head_yaw = -0.16;
                t.head_roll = -0.04;
                e.gaze = [-0.5, -1.0];
            }
            Habit::Scratch | Habit::Sniff | Habit::Water | Habit::Acorn => {} // see bram.rs
            Habit::Lean => {
                let on = during(0.0, 3.8, 0.45);
                t.arm_swing = Vec2::splat(-0.433);
                t.arm_out = Vec2::splat(-0.020);
                t.elbow = Vec2::splat(-0.090);
                t.elbow_out = Vec2::splat(-0.796);
                t.wrist = Vec2::new(0.55, 0.75);
                t.curl = Vec2::splat(1.5);
                t.lean = 0.46 * on;
                t.head_pitch = -0.12 * on;
                t.head_roll = 0.12 * on;
                t.yaw += 0.38 * on;
                t.head_yaw -= 0.22 * on;
                e.wide = 0.25;
            }
            Habit::Examine => {
                take(t, 0, "examine");
                t.point[0] = 0.3;
                t.wrist[0] += (clock * 1.6).sin() * 0.10;
                t.lean += 0.08;
                t.head_pitch = 0.02;
                t.head_yaw = -0.20;
                t.head_roll = -0.08;
                e.gaze = [-0.75, 0.25];
                e.lid = 0.35;
            }
            Habit::Turn => {
                both(t, "turn");
                let s = (clock * 2.6).sin() * 0.07;
                t.wrist += Vec2::new(s, -s);
                t.lift += Vec2::splat(s);
                t.point = Vec2::splat(0.3);
                t.head_pitch = 0.24;
                e.gaze = [0.0, -1.0];
            }
            Habit::Stare => {
                // Nobody home, and then a little start.
                t.head_roll = 0.02;
                t.head_pitch = 0.02;
                t.yaw = 0.0;
                e.gaze = [0.0, 0.25];
                e.mouth = if time > 2.5 && time < 7.6 { 0.1 } else { 0.0 };
                e.wide = if time > 7.6 && time < 8.3 { 1.0 } else { 0.0 };
            }
            Habit::Can => {
                let sip = during(2.4, 4.4, 0.7);
                take_mixed(t, 0, "can", "sip", sip);
                take_mixed(t, 1, "can", "sip", sip);
                t.head_pitch = 0.14 - 0.20 * sip;
                e.gaze = [0.0, -0.75];
                e.lid = if sip > 0.6 { 1.0 } else { 0.0 };
                e.happy = time > 5.4 && time < 7.4;
                e.smile = if time > 5.2 { 0.8 } else { 0.0 };
            }
            Habit::Shiver => {
                both(t, "shiver");
                let shake = during(0.4, 6.0, 0.5);
                t.roll = (clock * 41.0).sin() * 0.007 * shake;
                t.lean = 0.12;
                t.head_pitch = 0.20;
                t.head_roll = (clock * 37.0).sin() * 0.012 * shake;
                t.thigh = Vec2::ZERO;
                t.knee = Vec2::splat(0.06);
                t.tilt = 0.0;
                e.lid = if time % 3.0 < 1.4 { 1.0 } else { 0.0 };
                e.gaze = [0.0, -0.5];
            }
            Habit::Nails => {
                take(t, 1, "nails");
                t.point[1] = 0.6;
                t.wrist[1] += (clock * 1.5).sin() * 0.12;
                t.head_yaw = 0.30;
                t.head_pitch = 0.10;
                t.head_roll = 0.05;
                t.lean -= 0.02;
                e.gaze = [0.75, -0.5];
            }
            Habit::Reach => {
                let up = during(0.1, 3.0, 0.7);
                for i in 0..2 {
                    let was = read_arm(t, i);
                    if up > 0.02 {
                        take(t, i, "reach");
                    }
                    let a = read_arm(t, i);
                    write_arm(t, i, blend(was, a, up));
                }
                t.lean = -0.08 * up;
                t.roll = 0.0;
                t.twist = 0.0;
                t.head_roll = 0.10 * up;
                t.head_pitch = -0.12 * up;
                e.lid = if up > 0.5 { 1.0 } else { 0.0 };
                e.smile = if up > 0.5 { 0.5 } else { 0.0 };
            }
            Habit::Prop => {
                both(t, "prop");
                t.lean = 0.27;
                t.head_pitch = -0.02;
                t.head_roll = -0.17;
                t.head_yaw = 0.10;
                e.gaze = [0.75, 0.25];
            }
            Habit::Pen => {
                both(t, "pen");
                let tap = (clock * 5.0).sin().max(0.0).powi(4) * 0.10;
                t.lift[0] += tap;
                t.lean = 0.24;
                t.head_pitch = 0.08;
                t.head_roll = 0.04;
                e.gaze = if clock % 5.0 < 2.5 {
                    [0.25, -1.0]
                } else {
                    [0.5, 0.75]
                };
            }
            Habit::Steeple => {
                both(t, "steeple");
                let tap = (clock * 3.0).sin().max(0.0).powi(8) * 0.05;
                t.elbow_out += Vec2::splat(tap);
                t.lean = 0.25;
                t.head_pitch = 0.08;
                t.point = Vec2::splat(0.8);
                e.gaze = [0.0, 0.25];
            }
            Habit::Trace => {
                both(t, "trace");
                let a = clock * 2.2;
                t.arm_swing[0] += a.sin() * 0.035;
                t.elbow_out[0] += a.cos() * 0.07;
                t.point = Vec2::ONE;
                t.lean = 0.20;
                t.head_pitch = 0.30;
                e.gaze = [-0.25, -1.0];
            }
            Habit::Rest => {
                both(t, "rest");
                t.lean = 1.00 + (clock * 1.5).sin() * 0.008;
                t.head_pitch = -0.24;
                t.head_roll = 0.10;
                e.gaze = [0.0, 0.25];
                e.lid = if clock % 6.0 < 2.2 { 1.0 } else { 0.0 };
            }
            Habit::Paper => {
                // Reading along the lines, now and then folding the paper in to turn a page, and lowering it to look at you.
                let turn: f32 = [5.0f32, 11.5]
                    .iter()
                    .map(|&a| smooth(a, a + 0.7, time) * (1.0 - smooth(a + 0.9, a + 1.7, time)))
                    .sum();
                for i in 0..2 {
                    if peek > 0.01 {
                        take_mixed(t, i, "paper", "low", peek);
                    } else {
                        take_mixed(t, i, "paper", "shut", turn);
                    }
                }
                t.lean = 0.02;
                t.head_pitch = 0.16 * (1.0 - peek) - 0.02;
                t.head_roll = 0.03 * (clock * 0.6).sin();
                let line = (clock * 0.5) % 1.0;
                let along = if line < 0.33 {
                    -0.5
                } else if line < 0.66 {
                    0.0
                } else {
                    0.5
                };
                e.gaze = [along, -0.75];
                e.smile = if peek > 0.5 { 0.5 } else { 0.0 };
            }
            Habit::Study => {
                both(t, "study");
                let across = (clock / 4.0) % 1.0;
                let pause = clock % 13.0 > 10.5;
                if !pause {
                    t.elbow_out[0] += (across - 0.5) * 0.16 + (clock * 15.0).sin() * 0.012;
                    t.elbow[0] += (clock * 19.0).sin() * 0.012;
                }
                t.lean = 0.27;
                t.head_pitch = if pause { 0.02 } else { 0.24 };
                t.head_roll = if pause { -0.08 } else { 0.05 };
                e.gaze = if pause { [0.5, 0.75] } else { [0.25, -1.0] };
            }
            Habit::Clock => {
                both(t, "clock");
                let tick = (clock * PI).sin().max(0.0).powi(12);
                t.head_roll = 0.10 + tick * 0.03;
                t.head_pitch += 0.04;
                e.smile = 0.5;
            }
            Habit::Listen => {
                // One hand to the headphones, eyes shut, rocking from side to side.
                let on = during(0.1, 10.8, 0.6);
                let sway = (clock * PI * 1.5).sin();
                let hold = during(0.3, 4.6, 0.6);
                if hold > 0.02
                    && let Some(ear) = Habit::arms("ear")
                {
                    let a = ear[0];
                    t.arm_swing[0] += (a[0] - t.arm_swing[0]) * hold;
                    t.arm_out[0] += (a[1] - t.arm_out[0]) * hold;
                    t.elbow[0] += (a[2] - t.elbow[0]) * hold;
                    t.elbow_out[0] += (a[3] - t.elbow_out[0]) * hold;
                    t.palm[0] = a[4] * hold;
                    t.lift[0] = a[5] * hold;
                    t.wrist[0] = a[6] * hold;
                    t.curl[0] = 1.0 + (a[7] - 1.0) * hold;
                }
                t.roll = sway * 0.030 * on;
                t.head_roll = sway * 0.09 * on;
                t.head_pitch = (0.05 + 0.03 * sway.abs()) * on;
                t.tilt = sway * 0.02 * on;
                t.knee = Vec2::new(sway.max(0.0), (-sway).max(0.0)) * 0.22 * on;
                t.thigh = t.knee * -0.5;
                e.lid = if on > 0.6 && time < 9.0 { 1.0 } else { 0.0 };
                e.smile = 0.6;
            }
            Habit::Popcorn => {
                // The tub in one arm, a handful every few seconds, eyes on the screen.
                let bite = time % 4.0;
                let up = smooth(0.9, 1.6, bite) * (1.0 - smooth(2.1, 2.8, bite));
                take(t, 0, "tub");
                take_mixed(t, 1, "dip", "bite", up);
                t.lean = 0.02;
                t.head_pitch = -0.08 + 0.04 * up;
                t.head_roll = 0.03 * (clock * 0.5).sin();
                e.gaze = [0.25, 0.5];
                e.mouth = if bite > 1.6 && bite < 2.1 {
                    0.45
                } else if bite > 2.4 && bite < 3.6 && (clock * 13.0).sin() > 0.0 {
                    0.12
                } else {
                    0.0
                };
                e.wide = if time > 12.0 && time < 13.2 { 1.0 } else { 0.0 };
            }
        }
    }
}

// MARK: Props

/// Height of the desk, in body heights.
pub const DESK_TOP: f32 = 0.366;
/// How wide one leaf of the newspaper is.
pub const LEAF: f32 = 0.148;
/// How far from the fold she holds it.
pub const GRIP: f32 = 0.136;

const WATCH: usize = 7;

/// The things she picks up and the little desk. Each is only there while she needs it. Its graph is in the world, like the one of whoever holds them.
pub struct Props {
    pub graph: SceneGraph,
    pub root: usize,
    pub phone: usize,
    pub can: usize,
    pub marble: usize,
    pub pen: usize,
    pub desk: usize,
    pub notebook: usize,
    pub paper: usize,
    pub watch: usize,
    pub tub: usize,
    pub wings: [usize; 2],
    /// The clock's face, on `watch`.
    pub face: usize,
    pub draw_parts: Vec<DrawPart>,
    /// What the clock shows: how much of a countdown is left (1 to 0), or else the time of day.
    pub dial: Option<f32>,
    /// Hour and minute.
    pub now: (u32, u32),
    /// The clock's face as last drawn, 256 by 256. Set `clock_dirty` back once it is uploaded.
    pub clock_rgba: Vec<u8>,
    pub clock_dirty: bool,
    drawn: Option<i32>,
    here: [f32; 9],
}

impl Default for Props {
    fn default() -> Self {
        Self::new()
    }
}

fn drawings(parts: &mut Vec<DrawPart>, node: usize, m: &Mesh, width: f32) {
    parts.push(DrawPart {
        node,
        material: MaterialKind::Prop,
        mesh: BuiltMesh::from_mesh(m, Vec3::ZERO),
        skinned: false,
    });
    // Small things have finer lines than the material's own, so the difference goes into the line weights.
    let mut mesh = BuiltMesh::from_mesh(m, Vec3::ZERO);
    let much = width / MaterialKind::PropLine.outline_width();
    for w in &mut mesh.ink {
        *w *= much;
    }
    parts.push(DrawPart {
        node,
        material: MaterialKind::PropLine,
        mesh,
        skinned: false,
    });
}

/// A flat picture facing +Z.
fn picture(
    node: usize,
    slot: TexSlot,
    points: Vec<V3>,
    uvs: Vec<Vec2>,
    tris: Vec<u32>,
) -> DrawPart {
    let n = points.len();
    DrawPart {
        node,
        material: MaterialKind::Textured(slot),
        mesh: BuiltMesh {
            normals: vec![Vec3::Z; n],
            colors: vec![Vec3::ONE; n],
            ink: vec![1.0; n],
            joints: vec![[0; 4]; n],
            weights: vec![[1.0, 0.0, 0.0, 0.0]; n],
            points,
            uvs,
            tris,
        },
        skinned: false,
    }
}

fn plane(node: usize, slot: TexSlot, w: f32, h: f32) -> DrawPart {
    let (x, y) = (w / 2.0, h / 2.0);
    picture(
        node,
        slot,
        vec![
            Vec3::new(-x, -y, 0.0),
            Vec3::new(x, -y, 0.0),
            Vec3::new(x, y, 0.0),
            Vec3::new(-x, y, 0.0),
        ],
        vec![
            Vec2::new(0.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 0.0),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )
}

/// The clock's face, cut round just inside the edge of its picture, so nothing has to be see-through.
fn disc(node: usize, slot: TexSlot, size: f32) -> DrawPart {
    const N: u32 = 64;
    let r = 125.0 / 256.0;
    let mut points = vec![Vec3::ZERO];
    let mut uvs = vec![Vec2::splat(0.5)];
    let mut tris = Vec::new();
    for i in 0..N {
        let a = i as f32 / N as f32 * TAU;
        points.push(Vec3::new(a.cos(), a.sin(), 0.0) * r * size);
        uvs.push(Vec2::new(0.5 + a.cos() * r, 0.5 - a.sin() * r));
        tris.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % N]);
    }
    picture(node, slot, points, uvs, tris)
}

/// A spot in her hand, from the wrist: back of the hand, up the arm, toward the thumb.
fn spot(b: &Body, i: usize, p: V3) -> V3 {
    let s = if i == 0 { -1.0 } else { 1.0 };
    world_point(&b.graph, b.hand[i], Vec3::new(p.x * s, p.y, p.z))
}

impl Props {
    pub fn new() -> Self {
        let v = Vec3::new;
        let mut graph = SceneGraph::default();
        let root = graph.add("props", None);
        let mut node = |name: &'static str| {
            let n = graph.add(name, Some(root));
            graph.nodes[n].hidden = true;
            n
        };
        let phone = node("phone");
        let can = node("can");
        let marble = node("marble");
        let pen = node("pen");
        let desk = node("desk");
        let notebook = node("notebook");
        let paper = node("paper");
        let watch = node("watch");
        let tub = node("tub");
        let wings = [
            graph.add("wingL", Some(paper)),
            graph.add("wingR", Some(paper)),
        ];
        let face = graph.add("clockFace", Some(watch));
        let mut parts = Vec::new();

        let mut m = Mesh::default();
        m.add_box(
            Vec3::ZERO,
            v(0.0215, 0.0440, 0.0036),
            rgb(92.0, 98.0, 118.0),
            0.0,
        );
        m.add_box(
            v(0.0, 0.0, 0.0030),
            v(0.0193, 0.0405, 0.0012),
            rgb(176.0, 208.0, 224.0),
            0.0,
        );
        m.add_box(
            v(-0.0115, 0.032, -0.0038),
            v(0.0055, 0.0065, 0.0012),
            rgb(58.0, 62.0, 78.0),
            0.0,
        );
        drawings(&mut parts, phone, &m, 0.0014);

        let metal = rgb(196.0, 196.0, 202.0);
        let amber = rgb(204.0, 122.0, 58.0);
        let cream = rgb(240.0, 222.0, 190.0);
        let m = turned(
            &[
                (-0.0335, 0.016, metal),
                (-0.032, 0.0195, metal),
                (-0.029, 0.0205, metal),
                (-0.0285, 0.0205, amber),
                (-0.006, 0.0205, amber),
                (-0.0055, 0.0205, cream),
                (0.008, 0.0205, cream),
                (0.0085, 0.0205, amber),
                (0.027, 0.0205, amber),
                (0.0275, 0.0205, metal),
                (0.031, 0.0185, metal),
                (0.0325, 0.016, metal),
            ],
            32,
        );
        drawings(&mut parts, can, &m, 0.0014);

        let mut m = joined(&ball(
            Vec3::ZERO,
            Vec3::splat(0.0105),
            rgb(98.0, 160.0, 178.0),
        ));
        m.add(&ball(
            v(-0.003, 0.004, 0.0066),
            Vec3::splat(0.0036),
            rgb(226.0, 244.0, 246.0),
        ));
        drawings(&mut parts, marble, &m, 0.0011);

        let (blue, pale) = (rgb(64.0, 84.0, 124.0), rgb(206.0, 200.0, 196.0));
        let m = turned(
            &[
                (-0.036, 0.0006, rgb(60.0, 56.0, 64.0)),
                (-0.030, 0.0026, pale),
                (-0.0295, 0.0030, blue),
                (0.030, 0.0030, blue),
                (0.0305, 0.0030, pale),
                (0.037, 0.0024, pale),
            ],
            32,
        );
        drawings(&mut parts, pen, &m, 0.0010);

        let (wood, dark) = (rgb(186.0, 146.0, 106.0), rgb(104.0, 100.0, 108.0));
        let mut m = Mesh::default();
        m.add_box(
            v(0.0, DESK_TOP - 0.008, 0.196),
            v(0.205, 0.008, 0.108),
            wood,
            0.0,
        );
        m.add_box(
            v(0.0, DESK_TOP - 0.030, 0.196),
            v(0.185, 0.0145, 0.092),
            wood * 0.88,
            0.0,
        );
        let leg = (DESK_TOP - 0.05) / 2.0;
        for s in [-1.0f32, 1.0] {
            for z in [0.108f32, 0.284] {
                m.add_box(v(s * 0.182, leg, z), v(0.0070, leg, 0.0070), dark, 0.0);
            }
            m.add_box(
                v(s * 0.182, 0.050, 0.196),
                v(0.0050, 0.0050, 0.084),
                dark,
                0.0,
            );
        }
        drawings(&mut parts, desk, &m, 0.0019);

        let mut m = Mesh::default();
        m.add_box(
            v(0.048, DESK_TOP + 0.0025, 0.212),
            v(0.062, 0.0025, 0.046),
            rgb(244.0, 240.0, 230.0),
            0.0,
        );
        m.add_box(
            v(0.048, DESK_TOP + 0.0052, 0.212),
            v(0.0012, 0.0008, 0.046),
            rgb(170.0, 160.0, 160.0),
            0.0,
        );
        drawings(&mut parts, notebook, &m, 0.0011);

        // Two leaves joined at the fold. Each runs from the fold (x = 0) to the edge she holds.
        for (i, &wing) in wings.iter().enumerate() {
            let mut m = Mesh::default();
            m.add_box(
                v(LEAF / 2.0, 0.0, 0.0),
                v(LEAF / 2.0, 0.100, 0.0016),
                rgb(236.0, 230.0, 216.0),
                0.0,
            );
            drawings(&mut parts, wing, &m, 0.0014);
            for inside in [false, true] {
                let out = if (i == 1) == inside { -1.0f32 } else { 1.0 };
                let slot = match (inside, i) {
                    (true, _) => TexSlot::InsidePage,
                    (false, 1) => TexSlot::FrontPage,
                    (false, _) => TexSlot::BackPage,
                };
                let page = graph.add("page", Some(wing));
                graph.nodes[page].position = v(LEAF / 2.0, 0.0, out * 0.0022);
                graph.nodes[page].orientation =
                    Quat::from_rotation_y(if out > 0.0 { 0.0 } else { PI });
                parts.push(plane(page, slot, LEAF - 0.006, 0.192));
            }
        }

        // A round alarm clock with two bells.
        let (shell, brass) = (rgb(182.0, 62.0, 70.0), rgb(214.0, 178.0, 104.0));
        let rings: Vec<Ring> = [
            (-0.016f32, 0.034f32),
            (-0.014, 0.042),
            (0.012, 0.047),
            (0.016, 0.046),
            (0.0165, 0.041),
        ]
        .iter()
        .map(|&(z, r)| Ring {
            c: Vec3::new(0.0, 0.0, z),
            side: Vec3::X,
            out: Vec3::Y,
            w: r,
            front: r,
            back: r,
            color: shell,
        })
        .collect();
        let mut m = joined(&skin_rings(&rings, 40, |_, _| 1.0));
        for s in [-1.0f32, 1.0] {
            m.add(&ball(
                v(s * 0.027, 0.049, 0.0),
                v(0.017, 0.012, 0.014),
                brass,
            ));
            m.add(&ball(
                v(s * 0.027, -0.047, 0.0),
                v(0.006, 0.009, 0.006),
                brass,
            ));
        }
        m.add(&ball(v(0.0, 0.058, 0.0), v(0.005, 0.009, 0.005), brass));
        drawings(&mut parts, watch, &m, 0.0014);
        graph.nodes[face].position = v(0.0, 0.0, 0.0175);
        parts.push(disc(face, TexSlot::ClockFace, 0.080));

        // A striped tub of popcorn.
        let mut m = turned(
            &[
                (-0.048, 0.030, cream),
                (-0.047, 0.033, cream),
                (0.040, 0.045, cream),
                (0.044, 0.047, cream),
                (0.046, 0.045, cream),
                (0.036, 0.040, cream * 0.8),
            ],
            32,
        );
        m.colors = m
            .points
            .iter()
            .map(|p| {
                let stripe = ((p.x.atan2(p.z) / TAU + 1.0) * 12.0).floor() as i32;
                if p.y > 0.041 || stripe % 2 == 0 {
                    rgb(244.0, 238.0, 226.0)
                } else {
                    rgb(196.0, 62.0, 70.0)
                }
            })
            .collect();
        let mut m = joined(&m);
        for i in 0..22 {
            let f = i as f32;
            let a = f * 2.4;
            let r = 0.0088 * f.sqrt() * 0.95;
            m.add(&ball(
                v(
                    a.sin() * r,
                    0.053 - r * r * 6.0 + 0.004 * (f * 5.0).sin(),
                    a.cos() * r,
                ),
                v(0.0115, 0.0100, 0.0110) * (0.9 + 0.15 * (f * 3.0).sin()),
                if i % 3 == 0 {
                    rgb(246.0, 222.0, 160.0)
                } else {
                    rgb(252.0, 240.0, 208.0)
                },
            ));
        }
        drawings(&mut parts, tub, &m, 0.0014);

        let mut props = Self {
            graph,
            root,
            phone,
            can,
            marble,
            pen,
            desk,
            notebook,
            paper,
            watch,
            tub,
            wings,
            face,
            draw_parts: parts,
            dial: None,
            now: (0, 0),
            clock_rgba: Vec::new(),
            clock_dirty: false,
            drawn: None,
            here: [0.0; 9],
        };
        props.set_clock();
        props
    }

    /// In the order `appear` takes them.
    pub fn items(&self) -> [usize; 9] {
        [
            self.phone,
            self.can,
            self.marble,
            self.pen,
            self.desk,
            self.notebook,
            self.paper,
            self.watch,
            self.tub,
        ]
    }

    pub fn showing(&self) -> usize {
        self.items()
            .iter()
            .filter(|&&n| !self.graph.nodes[n].hidden)
            .count()
    }

    /// All away at once.
    pub fn clear(&mut self) {
        self.here = [0.0; 9];
        for n in self.items() {
            self.graph.nodes[n].hidden = true;
        }
    }

    fn appear(&mut self, want: [bool; 9], size: f32, dt: f32) {
        for (i, id) in self.items().into_iter().enumerate() {
            let rate = if want[i] { 3.0 } else { -5.0 };
            self.here[i] = (self.here[i] + rate * dt).clamp(0.0, 1.0);
            let n = &mut self.graph.nodes[id];
            n.hidden = self.here[i] <= 0.0;
            n.scale = Vec3::splat(pop(self.here[i]).max(0.01) * size);
        }
    }

    fn shown(&self, n: usize) -> bool {
        !self.graph.nodes[n].hidden
    }

    fn put(&mut self, n: usize, position: V3, orientation: Quat) {
        self.graph.nodes[n].position = position;
        self.graph.nodes[n].orientation = orientation;
    }

    /// Draws the clock's face again if it would look different. True if it did.
    fn set_clock(&mut self) -> bool {
        let (hour, minute) = self.now;
        let want = match self.dial {
            Some(left) => 10000 + (left * 240.0).ceil() as i32,
            None => (hour % 12 * 60 + minute) as i32,
        };
        if self.drawn == Some(want) {
            return false;
        }
        self.drawn = Some(want);
        self.clock_rgba = press::clock_face(self.dial, hour, minute).2;
        self.clock_dirty = true;
        true
    }

    /// Sets what the clock shows and hands back a new picture if it has changed. `place` and `clock` do the drawing by themselves
    /// from `dial` and `now`, leaving it in `clock_rgba`; this is for doing it at once.
    pub fn update_clock(
        &mut self,
        dial: Option<f32>,
        hour: u32,
        minute: u32,
    ) -> Option<(u32, u32, Vec<u8>)> {
        self.dial = dial;
        self.now = (hour, minute);
        self.set_clock()
            .then(|| (256, 256, self.clock_rgba.clone()))
    }

    /// Only the clock, for paws of any kind. `at` and `turn` are in the world.
    pub fn clock(&mut self, shown: bool, at: V3, turn: Quat, size: f32, dt: f32) {
        self.appear(std::array::from_fn(|i| shown && i == WATCH), size, dt);
        if self.shown(self.watch) {
            self.put(self.watch, at, turn * Quat::from_rotation_x(-0.12));
            self.set_clock();
        }
    }

    /// `habit` is what she is doing now, if anything; `time` how long she has been at it. Call it once she is posed.
    pub fn place(
        &mut self,
        habit: Option<Habit>,
        b: &Body,
        time: f32,
        clock: f32,
        yaw: f32,
        dt: f32,
    ) {
        let is = |h: Habit| habit == Some(h);
        let writing = is(Habit::Pen) || is(Habit::Study);
        let size = b.size();
        self.appear(
            [
                is(Habit::Phone),
                is(Habit::Can),
                is(Habit::Turn) || is(Habit::Examine),
                writing,
                habit.is_some_and(Habit::desk),
                writing,
                is(Habit::Paper),
                is(Habit::Clock),
                is(Habit::Popcorn),
            ],
            size,
            dt,
        );
        let v = Vec3::new;
        let q = Quat::from_rotation_y(yaw);
        self.put(self.desk, Vec3::ZERO, q);
        self.put(self.notebook, Vec3::ZERO, q);
        let hand = world_orientation(&b.graph, b.hand[0]);

        if self.shown(self.phone) {
            self.put(
                self.phone,
                spot(b, 0, v(-0.0205, -0.086, 0.006)),
                hand * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(PI),
            );
        }
        if self.shown(self.can) {
            let p = v(-0.010, -0.050, 0.0);
            let sip = smooth(2.6, 3.2, time) * (1.0 - smooth(4.4, 5.0, time));
            self.put(
                self.can,
                (spot(b, 0, p) + spot(b, 1, p)) / 2.0,
                q * Quat::from_rotation_x(-0.75 * sip),
            );
        }
        if self.shown(self.marble) {
            let at = if is(Habit::Examine) {
                spot(b, 0, v(-0.014, -0.094, 0.014))
            } else {
                let p = v(-0.010, -0.090, 0.010);
                (spot(b, 0, p) + spot(b, 1, p)) / 2.0
            };
            self.put(
                self.marble,
                at,
                Quat::from_rotation_z((clock * 1.3).sin() * 0.5),
            );
        }
        if self.shown(self.paper) {
            // The fold sits wherever the leaves reach from her two hands, so bringing her hands together closes the paper.
            let p = v(-0.014, -0.070, 0.012);
            let held = [spot(b, 0, p), spot(b, 1, p)];
            let size = self.graph.nodes[self.paper].scale.x;
            let gap = (held[1] - held[0]).length().max(0.001);
            let across = (held[1] - held[0]) / gap;
            let level = across.cross(Vec3::Y).normalize_or(Vec3::NEG_Z);
            let up = (Quat::from_axis_angle(across.normalize_or(Vec3::X), 0.20)
                * level.cross(across))
            .normalize_or(Vec3::Y);
            let ahead = across.cross(up);
            let reach = GRIP * size;
            let raise = up * 0.026 * size;
            let fold = (held[0] + held[1]) / 2.0
                + ahead * (reach * reach - gap * gap / 4.0).max(0.0).sqrt()
                + raise;
            self.put(self.paper, fold, Quat::IDENTITY);
            for (i, wing) in self.wings.into_iter().enumerate() {
                let x = (held[i] + raise - fold).normalize_or(Vec3::X);
                let z = x.cross(up).normalize_or(Vec3::Z);
                self.graph.nodes[wing].orientation =
                    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize();
            }
        }
        if self.shown(self.watch) {
            let p = v(-0.012, -0.050, 0.0);
            self.put(
                self.watch,
                (spot(b, 0, p) + spot(b, 1, p)) / 2.0,
                q * Quat::from_rotation_x(-0.12),
            );
            self.set_clock();
        }
        if self.shown(self.tub) {
            self.put(
                self.tub,
                spot(b, 0, v(-0.012, -0.055, 0.0)) + q * v(0.044, 0.006, 0.004) * size,
                q,
            );
        }
        if self.shown(self.pen) {
            let at = spot(b, 0, v(-0.012, -0.088, 0.014));
            if is(Habit::Study) {
                // Leaning back over her hand, with its point on the page.
                let lean = q * v(-0.30, 0.85, -0.42).normalize();
                self.put(
                    self.pen,
                    at + lean * 0.014 * size,
                    Quat::from_rotation_arc(Vec3::Y, lean),
                );
            } else {
                self.put(self.pen, at, hand * Quat::from_rotation_x(PI));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::style::Style;

    #[test]
    fn lists_agree() {
        let little: Vec<Habit> = Habit::ALL
            .into_iter()
            .filter(|h| !matches!(h, Habit::Listen | Habit::Popcorn))
            .collect();
        assert_eq!(little, Habit::LITTLE);
        assert!(Habit::Twirl.suits(Gender::Female) && !Habit::Twirl.suits(Gender::Male));
        assert!(Habit::Acorn.suits(Gender::Companion) && !Habit::Acorn.suits(Gender::Female));
        assert!(!Habit::Phone.suits(Gender::Companion));
    }

    #[test]
    fn every_habit_shapes_a_sound_pose() {
        for h in Habit::ALL {
            for i in 0..50 {
                let time = i as f32 * h.length() / 50.0;
                let (mut t, mut e) = (Pose::default(), Expression::default());
                h.shape(&mut t, &mut e, time, time + 3.0, 0.0);
                for a in [read_arm(&t, 0), read_arm(&t, 1)] {
                    assert!(a.iter().all(|x| x.is_finite() && x.abs() < 6.0), "{h:?}");
                }
            }
        }
    }

    #[test]
    fn shows_only_what_is_needed() {
        let body = Body::new(Style::sailor());
        let mut p = Props::new();

        assert_eq!(p.items()[WATCH], p.watch);
        for d in &p.draw_parts {
            let n = d.mesh.points.len();
            assert!(d.mesh.normals.len() == n && d.mesh.uvs.len() == n && d.mesh.ink.len() == n);
        }
        for (h, n) in [
            (Habit::Phone, 1),
            (Habit::Study, 3),
            (Habit::Prop, 1),
            (Habit::Paper, 1),
            (Habit::Sigh, 0),
        ] {
            for _ in 0..30 {
                p.place(Some(h), &body, 1.0, 1.0, 0.3, 0.05);
            }
            assert_eq!(p.showing(), n, "{h:?}");
        }
        assert!(p.graph.nodes.iter().all(|n| n.orientation.is_finite()));
        p.clear();
        assert_eq!(p.showing(), 0);
    }

    #[test]
    fn clock_is_drawn_only_when_it_changes() {
        let mut p = Props::new();
        assert!(p.update_clock(None, 9, 41).is_some());
        assert!(p.update_clock(None, 21, 41).is_none());
        assert!(p.update_clock(Some(0.5), 9, 41).is_some());
        assert!(p.update_clock(Some(0.4999), 9, 41).is_none());
    }
}
