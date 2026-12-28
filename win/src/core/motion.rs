use std::collections::HashMap;
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use glam::{Mat3, Quat, Vec3, Vec4};

use crate::core::face::Expression;
use crate::core::mesh::V3;
use crate::core::skin::Stance;

// MARK: The library

/// A dance made for MMD models, turned into poses for our own skeleton. Files are read where they are and never copied:
/// their authors allow personal use but not passing them on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dance {
    pub title: &'static str,
    pub file: &'static str,
    pub credit: &'static str,
    /// Short loops are danced several times.
    pub rounds: usize,
    /// Seconds of standing still to skip at the start.
    pub begin: f32,
    /// A whole song: only when asked for.
    pub long: bool,
    /// The author's separate file of expressions, inside `faces`.
    pub face: Option<&'static str>,
}

const fn dance(title: &'static str, file: &'static str, credit: &'static str) -> Dance {
    Dance {
        title,
        file,
        credit,
        rounds: 1,
        begin: 0.0,
        long: false,
        face: None,
    }
}

/// Dances that have been watched on our characters and whose terms allow this. Add one only after checking both.
pub static KNOWN: [Dance; 8] = [
    dance(
        "UNDEAD",
        "taro2_undead-shorts_59c0b8b86ee6.vmd",
        "motion by Taro²",
    ),
    dance(
        "UNDEAD, Short",
        "taro2_undead-shorts_46d9a04fe1d6.vmd",
        "motion by Taro²",
    ),
    Dance {
        face: Some("tktk/pocky-dance/ポッキーダンスモーション/ポッキーダンス_表情目線.vmd"),
        ..dance(
            "Pocky Dance",
            "tktk_pocky-dance_4fb010ef6907.vmd",
            "motion by tktk",
        )
    },
    Dance {
        long: true,
        face: Some("tktk/ready-steady/Ready Steadyモーション/Ready Steady_表情目線.vmd"),
        ..dance(
            "Ready Steady",
            "tktk_ready-steady_f01efe3a7a03.vmd",
            "motion by tktk",
        )
    },
    Dance {
        begin: 6.6,
        long: true,
        face: Some("tktk/moonwalker/MoonWalkerモーション/MoonWalker_表情目線.vmd"),
        ..dance(
            "Moonwalker",
            "tktk_moonwalker_9ec859fc8413.vmd",
            "motion by tktk",
        )
    },
    Dance {
        long: true,
        face: Some("tktk/dance-deggee/Dance Deggeeモーション/Dance Deggee_表情目線.vmd"),
        ..dance(
            "Dance Deggee",
            "tktk_dance-deggee_99be5c4ed38a.vmd",
            "motion by tktk",
        )
    },
    Dance {
        long: true,
        face: Some("tktk/underdog/アンダードッグモーション/アンダードッグモーション_表情目線.vmd"),
        ..dance(
            "Underdog",
            "tktk_underdog_f9a603c5763f.vmd",
            "motion by tktk",
        )
    },
    Dance {
        rounds: 2,
        ..dance(
            "Robot",
            "otocam_emote-vol3_a85e30f5a25e.vmd",
            "motion by Otokamu",
        )
    },
];

/// The folder chosen in the settings, if any.
static CHOSEN: RwLock<Option<PathBuf>> = RwLock::new(None);
const USUAL: &str = "~/dev/MotionDiffuse/tsukisoi/assets/motions";

/// `~` at the start of a path is the user's own folder.
fn expanded(path: &str) -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    match (path.strip_prefix('~'), home) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with(['/', '\\']) => {
            PathBuf::from(home).join(rest.trim_start_matches(['/', '\\']))
        }
        _ => PathBuf::from(path),
    }
}

/// The downloads sit beside the project the motions belong to: three folders up, then `community`.
fn beside(folder: &Path) -> PathBuf {
    folder
        .ancestors()
        .nth(3)
        .unwrap_or(folder)
        .join("community")
}

impl Dance {
    pub fn load(&self) -> Option<Routine> {
        let face = self.face.map(|f| Dance::faces().join(f));
        Routine::new(&self.path(), self.rounds, self.begin, face.as_deref())
    }
    /// Look for motions here from now on. `None` goes back to the usual place.
    pub fn set_folder(folder: Option<PathBuf>) {
        *CHOSEN.write().unwrap_or_else(|e| e.into_inner()) = folder;
    }
    /// Tsukisoi's motion folder: the one chosen in the settings, else `OPENWAIFU_MOTIONS`, else where it usually is.
    pub fn folder() -> PathBuf {
        if let Some(chosen) = CHOSEN.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
            return chosen.clone();
        }
        expanded(&std::env::var("OPENWAIFU_MOTIONS").unwrap_or_else(|_| USUAL.to_string()))
    }
    /// The downloads those motions came from. Without them she still dances, with a calmer face.
    pub fn faces() -> PathBuf {
        beside(&Dance::folder())
    }
    pub fn path(&self) -> PathBuf {
        Dance::folder().join(self.file)
    }
    /// The known dances that are on this computer.
    pub fn here() -> Vec<Dance> {
        KNOWN
            .iter()
            .filter(|d| std::fs::File::open(d.path()).is_ok())
            .copied()
            .collect()
    }
}

// MARK: Stance

impl Stance {
    /// Relaxed hands, as modelled. See `Body::set_fingers` for the order.
    pub fn open() -> [Vec4; 12] {
        std::array::from_fn(|i| Vec4::new(0.0, 0.0, 0.0, if i % 6 < 4 { 0.0 } else { 1.0 }))
    }
    /// Hands at ease: fingers a little curled, more toward the little finger.
    pub fn easy(much: f32) -> [Vec4; 12] {
        const CURL: [f32; 4] = [0.16, 0.24, 0.31, 0.38];
        std::array::from_fn(|i| {
            let s = if i < 6 { 1.0 } else { -1.0 };
            match CURL.get(i % 6) {
                Some(&c) => Vec4::new(s * c, s * c * 1.25, s * c * 0.7, 0.0) * much,
                None => Vec4::W,
            }
        })
    }
    /// The shorter way round.
    pub fn short(a: Vec4) -> Vec4 {
        a - TAU * (a / TAU).round()
    }
    pub fn mixed(&self, o: &Stance, t: f32) -> Stance {
        Stance {
            place: self.place.lerp(o.place, t),
            turn: self.turn.slerp(o.turn, t),
            hips: self.hips.slerp(o.hips, t),
            waist: self.waist.slerp(o.waist, t),
            chest: self.chest.slerp(o.chest, t),
            neck: self.neck.slerp(o.neck, t),
            head: self.head.slerp(o.head, t),
            limbs: std::array::from_fn(|i| self.limbs[i].slerp(o.limbs[i], t)),
            skirt: self.skirt.lerp(o.skirt, t),
            collar: std::array::from_fn(|i| self.collar[i].slerp(o.collar[i], t)),
            twist: self.twist + Stance::short(o.twist - self.twist) * t,
            wound: self.wound + (o.wound - self.wound) * t,
            fingers: std::array::from_fn(|i| self.fingers[i].lerp(o.fingers[i], t)),
        }
    }
    pub fn facing(&self) -> f32 {
        let f = (self.turn * self.hips) * Vec3::Z;
        f.x.atan2(f.z)
    }
}

// MARK: Routine

/// Her face at one moment, when the file has one.
#[derive(Clone, Copy, Debug, Default)]
struct Mood {
    lid: f32,
    mouth: f32,
    happy: f32,
    smile: f32,
}

#[derive(Clone, Copy, Debug)]
struct Key {
    frame: i64,
    shift: V3,
    turn: Quat,
    /// For x, y, z and turn.
    ease: [Vec4; 4],
}

type Tracks = HashMap<String, Vec<Key>>;

/// A dance fitted to her, one stance for every thirtieth of a second.
#[derive(Clone, Debug)]
pub struct Routine {
    frames: Vec<Stance>,
    looks: Vec<Mood>,
    rounds: usize,
}

const HEADER: &[u8] = b"Vocaloid Motion Data 0002";

fn whole(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn real(b: &[u8], o: usize) -> f32 {
    f32::from_bits(whole(b, o))
}
/// Names are 15 bytes of Shift-JIS, ended by a zero when shorter. `None` for one that makes no sense.
fn name(b: &[u8]) -> Option<String> {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    let (text, broken) = encoding_rs::SHIFT_JIS.decode_without_bom_handling(&b[..end]);
    (!broken).then(|| text.into_owned())
}

impl Routine {
    pub fn new(path: &Path, rounds: usize, begin: f32, face: Option<&Path>) -> Option<Routine> {
        let data = std::fs::read(path).ok()?;
        let face = face.and_then(|f| std::fs::read(f).ok());
        Routine::from_bytes(&data, rounds, begin, face.as_deref())
    }

    /// The same from files already read.
    pub fn from_bytes(
        data: &[u8],
        rounds: usize,
        begin: f32,
        face: Option<&[u8]>,
    ) -> Option<Routine> {
        let tracks = read(data)?;
        let last = tracks
            .values()
            .filter_map(|t| t.last().map(|k| k.frame))
            .max()
            .unwrap_or(0);
        if last <= 30 || last >= 30 * 600 {
            return None;
        }
        let first = ((begin * 30.0) as i64).max(0).min(last - 30);
        let mut frames = Vec::with_capacity((last - first + 1) as usize);
        // `extra` is whole turns, let go over half a second
        let (mut before, mut extra, mut aim) = (Vec4::ZERO, Vec4::ZERO, Vec4::ZERO);
        for f in first..=last {
            let mut s = pose(&tracks, f as f32);
            before += Stance::short(s.twist - before);
            for i in 0..4 {
                if (before[i] + aim[i]).abs() > 3.9 {
                    aim[i] = -TAU * (before[i] / TAU).round();
                }
                extra[i] += (aim[i] - extra[i]).clamp(-0.42, 0.42);
            }
            s.wound = before + extra;
            frames.push(s);
        }
        let mut looks = faces(face.unwrap_or(data), last);
        if first > 0 && !looks.is_empty() {
            looks.drain(..first as usize);
        }
        Some(Routine {
            frames,
            looks,
            rounds: rounds.max(1),
        })
    }

    fn once(&self) -> f32 {
        (self.frames.len() - 1) as f32 / 30.0
    }
    pub fn length(&self) -> f32 {
        self.once() * self.rounds as f32
    }
    pub fn has_face(&self) -> bool {
        !self.looks.is_empty()
    }

    pub fn show(&self, time: f32, e: &mut Expression) {
        if self.looks.is_empty() {
            return;
        }
        let i = ((time % self.once()) * 30.0) as usize;
        let f = self.looks[i.min(self.looks.len() - 1)];
        if f.lid > 0.5 {
            e.lid = 1.0;
        }
        e.happy = f.happy > 0.5;
        e.mouth = (f.mouth * 5.0).round() / 5.0 * 0.7; // a few steps, so few pictures are needed
        e.smile = if f.smile > 0.3 { 1.0 } else { 0.6 };
    }

    pub fn at(&self, time: f32) -> Stance {
        let round = (time / self.once())
            .floor()
            .max(0.0)
            .min((self.rounds - 1) as f32);
        let f = ((time - round * self.once()) * 30.0)
            .min((self.frames.len() - 1) as f32)
            .max(0.0);
        let i = (f as usize).min(self.frames.len() - 2);
        self.frames[i].mixed(&self.frames[i + 1], f - i as f32)
    }
}

// MARK: Reading the file

/// Motion files are little-endian: a 50-byte header, then 111 bytes for each key.
fn read(b: &[u8]) -> Option<Tracks> {
    if b.len() <= 54 || !b.starts_with(HEADER) {
        return None;
    }
    let count = whole(b, 50) as usize;
    if count == 0 || 54 + count * 111 > b.len() {
        return None;
    }
    let mut out = Tracks::new();
    for i in 0..count {
        let o = 54 + i * 111;
        let Some(name) = name(&b[o..o + 15]) else {
            continue;
        };
        // Mirrored front to back: MMD models face the other way.
        let shift = Vec3::new(real(b, o + 19), real(b, o + 23), -real(b, o + 27));
        let q = Vec4::new(
            -real(b, o + 31),
            -real(b, o + 35),
            real(b, o + 39),
            real(b, o + 43),
        );
        let size = q.length();
        if !size.is_finite() || size <= 0.01 || !shift.is_finite() {
            return None;
        }
        let v = |k: usize| b[o + 47 + k] as f32 / 127.0;
        let ease = std::array::from_fn(|c| {
            Vec4::new(
                v(if c < 2 { c } else { 15 + c }),
                v(4 + c),
                v(8 + c),
                v(12 + c),
            )
        });
        out.entry(name).or_default().push(Key {
            frame: whole(b, o + 15) as i64,
            shift,
            turn: Quat::from_vec4(q / size),
            ease,
        });
    }
    for track in out.values_mut() {
        track.sort_by_key(|k| k.frame);
    }
    Some(out)
}

/// Blinks, smiles and lip movements, kept after the joints as 23 bytes each.
fn faces(b: &[u8], last: i64) -> Vec<Mood> {
    if b.len() <= 54 || !b.starts_with(HEADER) {
        return Vec::new();
    }
    let start = 54 + whole(b, 50) as usize * 111;
    if start + 4 > b.len() {
        return Vec::new();
    }
    let count = whole(b, start) as usize;
    if count <= 4 || start + 4 + count * 23 > b.len() {
        return Vec::new();
    }
    let mut tracks: HashMap<String, Vec<(i64, f32)>> = HashMap::new();
    for i in 0..count {
        let o = start + 4 + i * 23;
        let Some(name) = name(&b[o..o + 15]) else {
            continue;
        };
        let v = real(b, o + 19);
        tracks.entry(name).or_default().push((
            whole(b, o + 15) as i64,
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            },
        ));
    }
    for t in tracks.values_mut() {
        t.sort_by_key(|k| k.0);
    }
    let at = |name: &str, f: i64| -> f32 {
        let Some(t) = tracks.get(name) else {
            return 0.0;
        };
        let next = t.partition_point(|k| k.0 <= f);
        if next == 0 {
            return 0.0;
        }
        let a = t[next - 1];
        match t.get(next) {
            Some(b) => a.1 + (b.1 - a.1) * (f - a.0) as f32 / (b.0 - a.0).max(1) as f32,
            None => a.1,
        }
    };
    (0..=last)
        .map(|f| Mood {
            lid: at("まばたき", f),
            mouth: at("あ", f)
                .max(at("お", f) * 0.8)
                .max(at("え", f) * 0.6)
                .max(at("う", f) * 0.4)
                .max(at("い", f) * 0.3),
            happy: at("笑い", f),
            smile: at("にこり", f).max(at("にやり", f)).max(at("口角上げ", f)),
        })
        .collect()
}

/// How far along `y` a Bézier with handles `(c.x, c.y)` and `(c.z, c.w)` is when it has got to `x`.
fn eased(c: Vec4, x: f32) -> f32 {
    if (c.x - c.y).abs() < 0.001 && (c.z - c.w).abs() < 0.001 {
        return x;
    }
    let along = |t: f32, a: f32, b: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..14 {
        let t = (lo + hi) / 2.0;
        if along(t, c.x, c.z) < x {
            lo = t;
        } else {
            hi = t;
        }
    }
    along((lo + hi) / 2.0, c.y, c.w)
}

fn sample(keys: Option<&Vec<Key>>, f: f32) -> (V3, Quat) {
    let still = (Vec3::ZERO, Quat::IDENTITY);
    let Some(keys) = keys else { return still };
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return still;
    };
    if f <= first.frame as f32 {
        return (first.shift, first.turn);
    }
    if f >= last.frame as f32 {
        return (last.shift, last.turn);
    }
    let (mut lo, mut hi) = (0, keys.len() - 1);
    while hi - lo > 1 {
        let m = (lo + hi) / 2;
        if keys[m].frame as f32 <= f {
            lo = m;
        } else {
            hi = m;
        }
    }
    let (a, b) = (&keys[lo], &keys[hi]);
    let x = (f - a.frame as f32) / (b.frame - a.frame).max(1) as f32;
    let t = Vec3::new(
        eased(b.ease[0], x),
        eased(b.ease[1], x),
        eased(b.ease[2], x),
    );
    (
        a.shift + (b.shift - a.shift) * t,
        a.turn.slerp(b.turn, eased(b.ease[3], x)),
    )
}

// MARK: Fitting it to her

// Her joints, in body heights: hips, the legs below them, and the ankle's resting place.
const HIP: V3 = Vec3::new(0.0, 0.5, 0.0);
const LEG: V3 = Vec3::new(0.0396, -0.125, -0.0032);
const ANKLE: V3 = Vec3::new(0.0396, 0.085, -0.008);
const UPPER: f32 = 0.14;
const LOWER: f32 = 0.15;
/// Her legs against an MMD model's, so steps suit her size.
const SCALE: f32 = 0.29 / 10.38;

/// Unchanged up to `free`, then easing toward `most`.
fn soft(x: f32, free: f32, most: f32) -> f32 {
    if x <= free {
        x
    } else {
        free + (most - free) * ((x - free) / (most - free)).tanh()
    }
}

/// Everyday leaning passes through as danced; only deep bends are held back, to stay modest and keep the skirt hanging properly.
fn upright(q: Quat, free: f32, most: f32) -> Quat {
    let up = q * Vec3::Y;
    let lean = up.y.clamp(-1.0, 1.0).acos();
    let axis = up.cross(Vec3::Y);
    if lean <= 0.001 || axis.length() <= 0.0001 {
        return q;
    }
    Quat::from_axis_angle(axis.normalize(), lean - soft(lean, free, most)) * q
}

/// The angle of a turn about one axis, from that axis's part `v` and the real part `w`.
fn about(v: f32, w: f32) -> f32 {
    2.0 * (if w < 0.0 { -v } else { v }).atan2(w.abs())
}

/// Points a leg joint's Y away from `way`, with its knee toward `front`.
fn aim(way: V3, front: V3) -> Quat {
    let y = -way.normalize();
    let across = y.cross(front).normalize();
    Quat::from_mat3(&Mat3::from_cols(across, y, across.cross(y)))
}

fn pose(all: &Tracks, f: f32) -> Stance {
    let turn = |n: &str| sample(all.get(n), f).1;
    let shift = |n: &str| sample(all.get(n), f).0;
    let mut s = Stance {
        turn: turn("センター") * turn("グルーブ"),
        ..Stance::default()
    };
    s.place = HIP - s.turn * HIP + (shift("センター") + shift("グルーブ")) * SCALE;
    if s.place.y < 0.0 {
        s.place.y = -soft(-s.place.y, 0.040, 0.070); // a dip, not a squat
    }
    s.hips = upright(turn("下半身"), 0.20, 0.32);
    let chest = upright(turn("上半身") * turn("上半身2"), 0.38, 0.58);
    let low = upright(turn("上半身"), 0.38, 0.58);
    s.waist = s.hips.inverse() * low;
    s.chest = low.inverse() * chest;
    s.neck = turn("首");
    s.head = turn("頭");
    let pelvis = s.turn * s.hips;
    for i in 0..2 {
        let (side, x) = if i == 0 {
            ("右", -1.0f32)
        } else {
            ("左", 1.0)
        };
        let turn = |n: &str| turn(&format!("{side}{n}"));
        let shift = |n: &str| shift(&format!("{side}{n}"));
        // MMD arms rest held out at a slant; hers hang down. Line the two up first.
        let slant = |a: f32| Quat::from_axis_angle(Vec3::Z, x * a);
        let shoulder = turn("肩P");
        let arm = shoulder * turn("肩") * shoulder.inverse() * turn("腕") * turn("腕捩");
        let fore = arm * turn("ひじ") * turn("手捩");
        let hand = fore * turn("手首");
        s.collar[i] = shoulder * turn("肩");
        let roll = |a: f32, n: &str| {
            let q = slant(-a) * turn(n) * slant(a);
            2.0 * q.y.atan2(q.w)
        };
        s.twist[i] = roll(0.742, "腕捩");
        s.twist[2 + i] = roll(0.852, "手捩");
        let a = arm * slant(0.742);
        let b = fore * slant(0.852);
        let c = hand * slant(0.90);
        s.limbs[i] = a;
        s.limbs[2 + i] = a.inverse() * b;
        s.limbs[4 + i] = b.inverse() * c;
        // Fingers curl about one axis, so three angles and a little sideways spread say it all. Thumbs turn more freely.
        let hang = slant(0.90);
        let local = |n: &str| hang.inverse() * turn(n) * hang;
        for (k, finger) in ["人指", "中指", "薬指", "小指"].iter().enumerate() {
            let q = ["１", "２", "３"].map(|n| local(&format!("{finger}{n}")));
            // Toward the palm is positive while limiting, then back to her own axes.
            let curl = |j: usize, most: f32| -x * (-x * about(q[j].z, q[j].w)).min(most).max(-0.35);
            s.fingers[i * 6 + k] = Vec4::new(
                curl(0, 1.5),
                curl(1, 1.8),
                curl(2, 1.2),
                about(q[0].x, q[0].w).clamp(-0.35, 0.35),
            );
        }
        let thumbs = [local("親指０") * local("親指１"), local("親指２")];
        for (k, q) in thumbs.into_iter().enumerate() {
            s.fingers[i * 6 + 4 + k] = Vec4::from(if q.w < 0.0 { -q } else { q });
        }
        // Feet go where the dance puts them, and the knees follow.
        let mirror = Vec3::new(x, 1.0, 1.0);
        let top = s.place + s.turn * (HIP + s.hips * (LEG * mirror));
        let foot = turn("足ＩＫ");
        let reach = ANKLE * mirror + shift("足ＩＫ") * SCALE - top;
        let far = reach.length().max(0.06).min((UPPER + LOWER) * 0.9995);
        let along = reach.normalize();
        let reach = along * far;
        let ahead = (pelvis * turn("足")) * Vec3::Z;
        let front = (ahead - along * ahead.dot(along)).normalize();
        let bend = ((UPPER * UPPER + far * far - LOWER * LOWER) / (2.0 * UPPER * far))
            .clamp(-1.0, 1.0)
            .acos();
        let knee = along * (UPPER * bend.cos()) + front * (UPPER * bend.sin());
        let thigh = aim(knee, front);
        let shin = aim(reach - knee, front);
        let flat = Vec3::new(0.0, -1.066, 1.91);
        let toe = shift("つま先ＩＫ");
        let sole = foot * Quat::from_rotation_arc(flat.normalize(), (flat + toe).normalize());
        s.limbs[6 + i] = pelvis.inverse() * thigh;
        s.limbs[8 + i] = thigh.inverse() * shin;
        s.limbs[10 + i] = shin.inverse() * sole;
        let hangs = s.limbs[6 + i] * Vec3::NEG_Y;
        // High steps lift the skirt with them.
        s.skirt[i] = hangs.z * if hangs.z > 0.0 { 0.17 } else { 0.13 };
        s.skirt.z += hangs.x * 0.02;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINEAR: [u8; 4] = [20, 20, 107, 107];

    /// Written here from nothing. Real motion files must never be put into this project.
    #[derive(Default)]
    struct Made {
        bones: Vec<u8>,
        bone_count: u32,
        looks: Vec<u8>,
        look_count: u32,
    }
    impl Made {
        fn name(text: &str) -> [u8; 15] {
            let (bytes, _, broken) = encoding_rs::SHIFT_JIS.encode(text);
            assert!(!broken && bytes.len() <= 15);
            let mut out = [0u8; 15];
            out[..bytes.len()].copy_from_slice(&bytes);
            out
        }
        /// `turn` is as the file has it, before mirroring.
        fn bone(mut self, name: &str, frame: u32, shift: V3, turn: Quat, ease: [u8; 4]) -> Self {
            self.bones.extend(Self::name(name));
            self.bones.extend(frame.to_le_bytes());
            for v in [shift.x, shift.y, shift.z, turn.x, turn.y, turn.z, turn.w] {
                self.bones.extend(v.to_le_bytes());
            }
            let mut curve = [0u8; 64];
            for (row, v) in ease.into_iter().enumerate() {
                curve[row * 4..row * 4 + 4].fill(v);
            }
            curve[16] = ease[1];
            curve[17] = ease[0]; // x of z and turn are read from the second row
            curve[18] = ease[0];
            self.bones.extend(curve);
            self.bone_count += 1;
            self
        }
        fn look(mut self, name: &str, frame: u32, v: f32) -> Self {
            self.looks.extend(Self::name(name));
            self.looks.extend(frame.to_le_bytes());
            self.looks.extend(v.to_le_bytes());
            self.look_count += 1;
            self
        }
        fn bytes(self) -> Vec<u8> {
            let mut out = HEADER.to_vec();
            out.resize(50, 0);
            out.extend(self.bone_count.to_le_bytes());
            out.extend(self.bones);
            out.extend(self.look_count.to_le_bytes());
            out.extend(self.looks);
            out
        }
    }

    fn close(a: Quat, b: Quat) -> bool {
        a.dot(b).abs() > 0.9999
    }

    fn sway() -> Made {
        Made::default()
            .bone("センター", 0, Vec3::ZERO, Quat::IDENTITY, LINEAR)
            .bone("センター", 60, Vec3::X * 2.0, Quat::IDENTITY, LINEAR)
            .bone("頭", 0, Vec3::ZERO, Quat::IDENTITY, LINEAR)
            .bone("頭", 60, Vec3::ZERO, Quat::from_rotation_y(0.6), LINEAR)
    }

    #[test]
    fn reads_joints() {
        let r = Routine::from_bytes(&sway().bytes(), 2, 0.0, None).expect("a motion");
        assert!((r.length() - 4.0).abs() < 1e-4 && !r.has_face());
        let half = r.at(1.0);
        assert!((half.place.x - SCALE).abs() < 1e-4, "{}", half.place.x);
        assert!(
            close(half.head, Quat::from_rotation_y(-0.3)),
            "mirrored front to back"
        );
        assert!(
            (r.at(3.0).place.x - half.place.x).abs() < 1e-4,
            "goes round"
        );
        for i in 0..=80 {
            let s = r.at(i as f32 / 20.0);
            assert!(s.limbs.iter().all(|q| q.is_finite() && q.is_normalized()));
            assert!(s.fingers.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn stands_when_nothing_moves() {
        let data = Made::default()
            .bone("センター", 0, Vec3::ZERO, Quat::IDENTITY, LINEAR)
            .bone("センター", 40, Vec3::ZERO, Quat::IDENTITY, LINEAR)
            .bytes();
        let s = Routine::from_bytes(&data, 1, 0.0, None).unwrap().at(0.5);
        assert!(s.place.length() < 1e-5 && s.facing().abs() < 1e-5);
        // Straight down, as good as.
        for i in 6..8 {
            assert!((s.limbs[i] * Vec3::NEG_Y).y < -0.98);
        }
        // Arms brought down from their slant, one to each side.
        assert!((s.limbs[0] * Vec3::NEG_Y).x < 0.0 && (s.limbs[1] * Vec3::NEG_Y).x > 0.0);
        let open = Stance::open();
        assert!(
            s.fingers
                .iter()
                .zip(&open)
                .all(|(a, b)| (*a - *b).length() < 1e-4)
        );
    }

    #[test]
    fn skips_the_beginning_and_reads_faces() {
        let made = sway()
            .look("まばたき", 0, 0.0)
            .look("まばたき", 30, 1.0)
            .look("あ", 0, 1.0)
            .look("あ", 60, 1.0)
            .look("笑い", 0, 0.0);
        let r = Routine::from_bytes(&made.bytes(), 1, 0.5, None).unwrap();
        assert!((r.length() - 1.5).abs() < 1e-4 && r.has_face());
        let mut e = Expression::default();
        r.show(0.0, &mut e);
        assert_eq!(e.lid, 0.0);
        r.show(0.3, &mut e);
        assert_eq!(e.lid, 1.0);
        assert!((e.mouth - 0.7).abs() < 1e-6 && e.smile == 0.6 && !e.happy);
        // A separate file of expressions comes before the ones inside.
        let r = Routine::from_bytes(&made_faceless(), 1, 0.0, Some(&smile())).unwrap();
        r.show(0.5, &mut e);
        assert!(e.smile == 1.0 && e.mouth == 0.0);
    }
    fn made_faceless() -> Vec<u8> {
        sway().bytes()
    }
    fn smile() -> Vec<u8> {
        (0..5)
            .fold(Made::default(), |m, i| m.look("にこり", i * 10, 1.0))
            .bytes()
    }

    #[test]
    fn refuses_what_is_not_a_motion() {
        assert!(Routine::from_bytes(b"", 1, 0.0, None).is_none());
        assert!(Routine::from_bytes(&[7; 400], 1, 0.0, None).is_none());
        let good = sway().bytes();
        assert!(
            Routine::from_bytes(&good[..200], 1, 0.0, None).is_none(),
            "cut short"
        );
        let mut huge = good.clone();
        huge[50..54].fill(0xff);
        assert!(Routine::from_bytes(&huge, 1, 0.0, None).is_none());
        let still = Made::default()
            .bone("頭", 20, Vec3::ZERO, Quat::IDENTITY, LINEAR)
            .bytes();
        assert!(
            Routine::from_bytes(&still, 1, 0.0, None).is_none(),
            "too short"
        );
        assert!(Routine::new(Path::new("no-such-file.vmd"), 1, 0.0, None).is_none());
    }

    #[test]
    fn eases_along_a_curve() {
        for x in [0.0, 0.25, 0.7, 1.0] {
            assert_eq!(eased(Vec4::new(0.2, 0.2, 0.8, 0.8), x), x);
        }
        let slow = Vec4::new(0.5, 0.0, 0.5, 1.0); // slow, fast, slow
        assert!(eased(slow, 0.0) < 0.001 && eased(slow, 1.0) > 0.999);
        assert!((eased(slow, 0.5) - 0.5).abs() < 0.001);
        assert!(eased(slow, 0.2) < 0.12 && eased(slow, 0.8) > 0.88);
        let mut before = 0.0;
        for i in 1..=50 {
            let y = eased(slow, i as f32 / 50.0);
            assert!(y >= before);
            before = y;
        }
    }

    #[test]
    fn holds_back_only_deep_bends() {
        let little = Quat::from_rotation_x(0.15);
        assert!(close(upright(little, 0.20, 0.32), little));
        let up = upright(Quat::from_rotation_x(1.4), 0.20, 0.32) * Vec3::Y;
        let lean = up.y.acos();
        assert!(lean > 0.25 && lean < 0.321, "{lean}");
        assert!(soft(0.1, 0.2, 0.3) == 0.1 && soft(9.0, 0.2, 0.3) < 0.301);
    }

    #[test]
    fn sleeves_unwind_instead_of_flipping() {
        // Three whole turns of the upper arm along itself.
        let axis = Quat::from_axis_angle(Vec3::Z, -0.742) * Vec3::Y;
        let mut made = Made::default();
        for i in 0..=36u32 {
            let q = Quat::from_axis_angle(axis, i as f32 * std::f32::consts::PI / 6.0);
            made = made.bone("右腕捩", i * 5, Vec3::ZERO, q, LINEAR);
        }
        let r = Routine::from_bytes(&made.bytes(), 1, 0.0, None).unwrap();
        assert!(r.frames.iter().all(|s| s.wound.abs().max_element() < 6.5));
        for w in r.frames.windows(2) {
            let turned = Stance::short(w[1].twist - w[0].twist).abs();
            assert!((w[1].wound - w[0].wound).abs().cmple(turned + 0.45).all());
        }
    }

    #[test]
    fn mixing_goes_the_short_way() {
        let a = Stance {
            twist: Vec4::splat(3.0),
            ..Stance::default()
        };
        let b = Stance {
            twist: Vec4::splat(-3.0),
            place: Vec3::X,
            ..Stance::default()
        };
        let m = a.mixed(&b, 0.5);
        assert!((m.twist.x - TAU / 2.0).abs() < 0.001 && m.place.x == 0.5);
    }

    #[test]
    fn hands_at_ease_mirror_each_other() {
        let e = Stance::easy(1.0);
        for k in 0..4 {
            assert_eq!(e[k], -e[6 + k]);
        }
        assert!(e[4] == Vec4::W && e[11] == Vec4::W && e[3].x > e[0].x);
        assert_eq!(Stance::easy(0.0), Stance::open());
    }

    #[test]
    fn finds_the_downloads_beside_the_motions() {
        assert_eq!(
            beside(Path::new("a/tsukisoi/assets/motions")),
            Path::new("a").join("community")
        );
    }
}
