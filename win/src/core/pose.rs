use glam::Vec2;

use crate::core::style::Gender;

/// Joint angles in radians, eased toward a target every frame.
/// Exact port of `Pose` in `mac/Sources/Mascot.swift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub yaw: f32,
    pub lean: f32,
    pub roll: f32,
    pub twist: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub head_roll: f32,
    // Index 0 is the limb on screen left when she faces you.
    pub arm_swing: Vec2,
    pub arm_out: Vec2,
    pub elbow: Vec2,
    pub elbow_out: Vec2,
    pub thigh: Vec2,
    pub knee: Vec2,
    /// Hands bent back at the wrist, to lie flat.
    pub lift: Vec2,
    /// Forearms rolled so the palms face down.
    pub palm: Vec2,
    /// Hands turned outward, and how closed they are.
    pub wrist: Vec2,
    pub curl: Vec2,
    /// Index finger held straight while the others curl.
    pub point: Vec2,
    /// Hips toward the leg she rests on.
    pub tilt: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            lean: 0.0,
            roll: 0.0,
            twist: 0.0,
            head_yaw: 0.0,
            head_pitch: 0.0,
            head_roll: 0.0,
            arm_swing: Vec2::ZERO,
            arm_out: Vec2::ZERO,
            elbow: Vec2::splat(0.12),
            elbow_out: Vec2::ZERO,
            thigh: Vec2::ZERO,
            knee: Vec2::ZERO,
            lift: Vec2::ZERO,
            palm: Vec2::ZERO,
            wrist: Vec2::ZERO,
            curl: Vec2::ONE,
            point: Vec2::ZERO,
            tilt: 0.0,
        }
    }
}

impl Pose {
    pub fn ease(&mut self, t: &Pose, k: f32) {
        self.yaw += (t.yaw - self.yaw) * (k * 0.6).min(1.0);
        self.lean += (t.lean - self.lean) * k;
        self.roll += (t.roll - self.roll) * k;
        self.twist += (t.twist - self.twist) * k;
        self.tilt += (t.tilt - self.tilt) * k * 0.4;
        self.head_yaw += (t.head_yaw - self.head_yaw) * k * 0.7;
        self.head_pitch += (t.head_pitch - self.head_pitch) * k * 0.7;
        self.head_roll += (t.head_roll - self.head_roll) * k * 0.7;
        self.arm_swing += (t.arm_swing - self.arm_swing) * k;
        self.arm_out += (t.arm_out - self.arm_out) * k;
        self.elbow += (t.elbow - self.elbow) * k;
        self.elbow_out += (t.elbow_out - self.elbow_out) * k;
        self.palm += (t.palm - self.palm) * k;
        self.lift += (t.lift - self.lift) * k;
        self.wrist += (t.wrist - self.wrist) * k;
        self.curl += (t.curl - self.curl) * k;
        self.point += (t.point - self.point) * k;
        let leg_k = (k * 1.6).min(1.0);
        self.thigh += (t.thigh - self.thigh) * leg_k;
        self.knee += (t.knee - self.knee) * leg_k;
    }
}

/// Exact port of `Mode` in `mac/Sources/Mascot.swift`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Idle,
    Walk,
    Held,
    Fall,
    Wave,
    Stretch,
    Spin,
    Sulk,
    Sleep,
    Sit,
    Chair,
    Yawn,
    Dance,
    Routine,
    Bow,
    Think,
    Hips,
    Behind,
    Own,
    Habit,
    Leap,
    Hang,
    Ledge,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Idle => "idle",
            Mode::Walk => "walk",
            Mode::Held => "held",
            Mode::Fall => "fall",
            Mode::Wave => "wave",
            Mode::Stretch => "stretch",
            Mode::Spin => "spin",
            Mode::Sulk => "sulk",
            Mode::Sleep => "sleep",
            Mode::Sit => "sit",
            Mode::Chair => "chair",
            Mode::Yawn => "yawn",
            Mode::Dance => "dance",
            Mode::Routine => "routine",
            Mode::Bow => "bow",
            Mode::Think => "think",
            Mode::Hips => "hips",
            Mode::Behind => "behind",
            Mode::Own => "own",
            Mode::Habit => "habit",
            Mode::Leap => "leap",
            Mode::Hang => "hang",
            Mode::Ledge => "ledge",
        }
    }
}

impl Gender {
    /// The movements that can be asked for. A companion has no hips or hands to put anywhere.
    pub fn does(self, m: Mode) -> bool {
        self != Gender::Companion || !matches!(m, Mode::Think | Mode::Hips | Mode::Behind)
    }
}
