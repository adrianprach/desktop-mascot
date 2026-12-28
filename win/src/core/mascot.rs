use std::cell::Cell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3, Vec4};

use crate::core::activity::{Activity, Attention, Sight};
use crate::core::chair;
use crate::core::company::{Countdown, CountdownKind, Memory, Notes, Senses, now_unix_secs};
use crate::core::creature::{BEAT, Moment, euler, world_orientation};
use crate::core::face::Expression;
use crate::core::habits::{Arm, Habit, THUMB};
use crate::core::ledges::{Ledge, Pane, Rect};
use crate::core::mesh::{V3, mix, smooth};
use crate::core::motion::Routine;
use crate::core::pose::{Mode, Pose};
use crate::core::scrolling::{Feed, Scroll};
use crate::core::skin::{Stance, part_quat};
use crate::core::stage::SceneStage;
use crate::core::style::{Lines, Look, Style};
use crate::core::swing::Swing;

/// One arm: swing, out, elbow, elbow out.
type Reach = [f32; 4];

/// Hands resting on her hips where a pocket would be.
const POCKET: Reach = [-0.179, 0.270, 0.477, -0.695];
/// Hands on her hips, elbows wide.
const AKIMBO: Reach = [-0.332, 0.642, 0.422, -1.495];
/// Hands held behind her back.
const CLASPED: Reach = [-0.433, -0.020, -0.090, -0.796];

fn set(t: &mut Pose, i: usize, a: Reach) {
    t.arm_swing[i] = a[0];
    t.arm_out[i] = a[1];
    t.elbow[i] = a[2];
    t.elbow_out[i] = a[3];
}
fn arm_of(t: &Pose, i: usize) -> Reach {
    [t.arm_swing[i], t.arm_out[i], t.elbow[i], t.elbow_out[i]]
}
fn low_half(a: &Arm) -> Reach {
    [a[0], a[1], a[2], a[3]]
}
fn blend(a: Reach, b: Reach, k: f32) -> Reach {
    std::array::from_fn(|i| mix(a[i], b[i], k))
}
fn solved(name: &str, i: usize) -> Arm {
    Habit::arms(name).map_or([0.0; 8], |a| a[i])
}
fn when(on: bool, v: f32) -> f32 {
    if on { v } else { 0.0 }
}
/// Which way her eyes go, in quarter steps, so few pictures of her face are needed.
fn gaze(dx: f32, dy: f32) -> [f32; 2] {
    [dx, dy].map(|v| ((v * 1.4).clamp(-1.0, 1.0) * 4.0).round() / 4.0)
}
/// Like Swift's `min(max(v, low), high)`: no complaint when there is no room between the two.
fn kept(v: f32, low: f32, high: f32) -> f32 {
    v.max(low).min(high)
}

/// Chance. Behind a `Cell`, so asking what she is doing needs no more than a look at her.
struct Dice(Cell<u64>);

impl Dice {
    fn new(seed: u64) -> Self {
        Self(Cell::new(seed | 1))
    }
    fn next(&self) -> u64 {
        let mut x = self.0.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0.set(x);
        x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16
    }
    fn below(&self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn one_in(&self, n: usize) -> bool {
        self.below(n) == 0
    }
    fn between(&self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() & 0xff_ffff) as f32 / 0xff_ffff as f32
    }
    fn pick<'a, T>(&self, from: &'a [T]) -> Option<&'a T> {
        (!from.is_empty()).then(|| &from[self.below(from.len())])
    }
}

/// The window she is on or on her way to, how far along its edge, and the height of that edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    pub id: u64,
    pub x: f32,
    pub y: f32,
}

/// What was asked of her while she was up on a window. She does it once she has landed.
enum Later {
    Enter(Mode),
    Ask(Mode),
    Habit(Habit),
    Routine(Routine),
}

/// What she is doing and where: the deciding, the same for everyone. How a person looks doing it is worked out here too; a companion is told the `Moment` and does its own.
/// Positions are screen points with Y up; other lengths and speeds are in body heights.
pub struct Mascot {
    pub stage: SceneStage,
    pub height: f32,
    pub chatty: bool,
    posing: bool,
    pub mode: Mode,
    pub feet: Vec2,
    pub pats: u32,
    pub pose: Pose,
    pub face: Expression,
    pub area: Rect,
    pub on_say: Box<dyn FnMut(&str)>,
    pub on_pat: Box<dyn FnMut()>,
    /// A dance from the library, when there is one. Otherwise she does her own little one.
    /// Told `true` when she starts by herself, which is for short ones only.
    pub borrow: Box<dyn FnMut(bool) -> Option<Routine>>,

    /// Time she is keeping, and the clock she goes by.
    pub focus_length: f64,
    pub rest_length: f64,
    pub countdown: Option<Countdown>,
    /// Seconds since 1970.
    pub now: Box<dyn Fn() -> f64>,
    /// Seconds to add for the time on the wall here.
    pub utc_offset: Box<dyn Fn() -> i64>,
    /// Says "15:30" rather than "3:30 PM".
    pub clock_24h: bool,
    shown: bool,
    pub on_ring: Box<dyn FnMut()>,
    /// How she knows the time of day and the like, asked every few seconds. `None` when she is not to notice.
    pub senses: Option<Box<dyn FnMut() -> Senses>>,
    pub memory: Memory,
    pub late: bool,
    /// How she knows what you are doing. `None` unless you turned it on. Turn it off with `set_sight`, so she forgets.
    pub sight: Option<Box<dyn FnMut() -> Sight>>,
    pub attention: Attention,
    pub doing: Option<Activity>,
    pub listening: bool,
    remarked: HashMap<Activity, f64>,
    /// Seconds at the desk while you work, and left of her break from it.
    pub studied: f32,
    pub resting: f32,
    /// Whether social media is in front, asked every few seconds. `None` unless you turned it on. Turn it off with `set_feed`.
    pub feed: Option<Box<dyn FnMut() -> Feed>>,
    pub scroll: Scroll,
    pub scolding: bool,
    /// Where the windows are, looking again at the one she is on. `None` when she is to stay off them. Turn it off with `set_panes`, so she comes down.
    pub panes: Option<Box<dyn FnMut(Option<u64>) -> Vec<Pane>>>,
    /// Room kept clear for a window's buttons. See `Ledge::all`.
    pub ledge_buttons: f32,
    pub grip: Option<Grip>,
    lag: f32,
    wants_up: bool,
    dropped: bool,
    hopped: bool,
    later: Option<Later>,
    phones_on: f32,
    sense_in: f32,
    /// How far she has lowered her newspaper to look at you.
    peek: f32,

    clock: f32,
    time: f32,
    quiet: f32,
    stride: f32,
    next_move: f32,
    next_line: f32,
    blink: f32,
    talk: f32,
    happy: f32,
    surprise: f32,
    crouch: f32,
    spin: f32,
    pub seated: bool,
    /// From standing (0) to kneeling (1).
    seat: f32,
    rest_for: f32,
    yawn_in: f32,
    side: f32,
    /// Rather than kneeling on the floor.
    pub on_chair: bool,
    pub habit: Habit,
    /// One she will start once she is on the chair, and when she next fidgets there.
    next: Option<Habit>,
    habit_in: f32,
    /// 1 while folded for the chair instead of the floor, and how far the chair has appeared.
    perch: f32,
    chair_in: f32,
    /// A borrowed dance, where it has got to, and how far she has joined in.
    routine: Option<Routine>,
    step: f32,
    joining: f32,
    fall: f32,
    goal: f32,
    pokes: u32,
    swing: f32,
    swing_speed: f32,
    trail: Swing,
    last_feet: Vec2,
    pointer: Vec2,
    rubbed: f32,
    pressed: Option<Vec2>,
    frame_time: f32,
    dice: Dice,

    /// How dark her shadow is and where it lies, in body heights. It fades and stays on the floor when she is off it.
    pub shadow_opacity: f32,
    pub shadow_position: V3,
}

impl Mascot {
    /// Dance beats a second.
    pub const BEAT: f32 = BEAT;

    pub fn new(stage: SceneStage) -> Self {
        Self {
            stage,
            height: 280.0,
            chatty: true,
            posing: false,
            mode: Mode::Idle,
            feet: Vec2::ZERO,
            pats: 0,
            pose: Pose::default(),
            face: Expression::default(),
            area: Rect::default(),
            on_say: Box::new(|_| {}),
            on_pat: Box::new(|| {}),
            borrow: Box::new(|_| None),
            focus_length: Countdown::FOCUS,
            rest_length: Countdown::REST,
            countdown: None,
            now: Box::new(now_unix_secs),
            utc_offset: Box::new(|| 0),
            clock_24h: false,
            shown: false,
            on_ring: Box::new(|| {}),
            senses: None,
            memory: Memory::default(),
            late: false,
            sight: None,
            attention: Attention::default(),
            doing: None,
            listening: false,
            remarked: HashMap::new(),
            studied: 0.0,
            resting: 0.0,
            feed: None,
            scroll: Scroll::default(),
            scolding: false,
            panes: None,
            ledge_buttons: Ledge::WIN_BUTTONS,
            grip: None,
            lag: 0.0,
            wants_up: false,
            dropped: false,
            hopped: false,
            later: None,
            phones_on: 0.0,
            sense_in: 7.0,
            peek: 0.0,
            clock: 0.0,
            time: 0.0,
            quiet: 0.0,
            stride: 0.0,
            next_move: 4.0,
            next_line: 90.0,
            blink: 2.0,
            talk: 0.0,
            happy: 0.0,
            surprise: 0.0,
            crouch: 0.0,
            spin: 0.0,
            seated: false,
            seat: 0.0,
            rest_for: 0.0,
            yawn_in: 0.0,
            side: 1.0,
            on_chair: false,
            habit: Habit::Sigh,
            next: None,
            habit_in: 10.0,
            perch: 0.0,
            chair_in: 0.0,
            routine: None,
            step: 0.0,
            joining: 0.0,
            fall: 0.0,
            goal: 0.0,
            pokes: 0,
            swing: 0.0,
            swing_speed: 0.0,
            trail: Swing::default(),
            last_feet: Vec2::ZERO,
            pointer: Vec2::ZERO,
            rubbed: 0.0,
            pressed: None,
            frame_time: 0.0,
            dice: Dice::new((now_unix_secs() * 1e6) as u64),
            shadow_opacity: 1.0,
            shadow_position: Vec3::new(0.0, -0.036, -0.6),
        }
    }

    // MARK: Turning things on and off

    /// The same choices every time, for tests.
    pub fn seed(&mut self, seed: u64) {
        self.dice = Dice::new(seed);
    }
    pub fn posing(&self) -> bool {
        self.posing
    }
    /// Stays where she is while she is being customised.
    pub fn set_posing(&mut self, on: bool) {
        self.posing = on;
        if on && !matches!(self.mode, Mode::Held | Mode::Fall) {
            self.enter(Mode::Idle);
        }
        self.quiet = 0.0;
    }
    pub fn set_sight(&mut self, sight: Option<Box<dyn FnMut() -> Sight>>) {
        self.sight = sight;
        if self.sight.is_none() {
            self.attend();
        }
    }
    pub fn set_feed(&mut self, feed: Option<Box<dyn FnMut() -> Feed>>) {
        self.feed = feed;
        if self.feed.is_none() {
            self.scroll = Scroll::default();
            self.scolding = false;
        }
    }
    pub fn set_panes(&mut self, panes: Option<Box<dyn FnMut(Option<u64>) -> Vec<Pane>>>) {
        self.panes = panes;
        if self.panes.is_none() && self.aloft() {
            self.come_down(None);
        }
    }

    // MARK: What she is like now

    fn nature(&self) -> Look {
        self.stage.style().nature
    }
    fn lines(&self) -> Lines {
        self.nature().lines()
    }
    fn notes(&self) -> Notes {
        self.nature().notes()
    }
    fn is_companion(&self) -> bool {
        self.stage.companion().is_some()
    }
    /// The little habits that come unasked. Hair to twirl and nails to check are left to the women.
    pub fn habits(&self) -> Vec<Habit> {
        let who = self.stage.style().gender;
        Habit::LITTLE.into_iter().filter(|h| h.suits(who)).collect()
    }
    fn tall(&self) -> f32 {
        self.stage.style().height.scale()
    }
    /// How far her head has come down, in body heights.
    pub fn sunk(&self) -> f32 {
        let down = smooth(0.0, 1.0, self.seat);
        match self.stage.companion() {
            Some(_) if self.mode == Mode::Ledge => 0.0,
            Some(c) => c.sunk(down, self.perch > 0.5),
            None => mix(0.30, 0.227, self.perch) * down * self.tall(),
        }
    }
    /// The middle of her head when she stands.
    pub fn brow(&self) -> f32 {
        self.stage.being.brow()
    }
    /// The very top of her when she stands.
    pub fn crown(&self) -> f32 {
        self.stage.being.crown()
    }
    /// Breathing out in a sigh.
    pub fn sighing(&self) -> bool {
        self.mode == Mode::Habit && self.habit == Habit::Sigh && self.time > 1.4 && self.time < 2.4
    }
    /// Frames a second she needs now. In between an even share of the screen's own rate: 48 on a 144 Hz screen, 40 on 120 Hz.
    pub fn rate(&self, max_hz: u32) -> u32 {
        if matches!(
            self.mode,
            Mode::Idle
                | Mode::Sulk
                | Mode::Sleep
                | Mode::Sit
                | Mode::Chair
                | Mode::Ledge
                | Mode::Think
                | Mode::Hips
                | Mode::Behind
                | Mode::Own
                | Mode::Habit
        ) {
            return 30;
        }
        if max_hz > 60 {
            max_hz / max_hz.div_ceil(50)
        } else {
            60
        }
    }
    /// Where they doze off: people on the chair, companions down on the floor.
    fn bed(&self) -> Mode {
        if self.is_companion() {
            Mode::Sit
        } else {
            Mode::Chair
        }
    }
    fn sitting(&self) -> Mode {
        if !self.seated {
            Mode::Idle
        } else if self.on_chair {
            Mode::Chair
        } else {
            Mode::Sit
        }
    }
    fn toward_pointer(&self) -> f32 {
        if self.pointer.x < self.feet.x {
            -1.0
        } else {
            1.0
        }
    }

    pub fn place(&mut self, p: Vec2, falling: bool) {
        self.feet = p;
        self.last_feet = p;
        self.fall = 0.0;
        self.enter(if falling { Mode::Fall } else { Mode::Idle });
    }

    fn enter(&mut self, m: Mode) {
        self.next = None;
        if !matches!(m, Mode::Walk | Mode::Leap | Mode::Hang | Mode::Ledge) {
            self.grip = None;
        }
        if m == Mode::Ledge {
            self.on_chair = true;
            self.rest_for = self.dice.between(40.0, 100.0);
            self.side = self.toward_pointer();
            self.lag = self.feet.y - self.grip.map_or(self.feet.y, |g| g.y);
        }
        // Neither a yawn nor nodding off makes her get up.
        if matches!(m, Mode::Sit | Mode::Chair)
            && (!self.seated || self.on_chair != (m == Mode::Chair))
        {
            self.on_chair = m == Mode::Chair;
            self.rest_for = self.dice.between(14.0, 30.0);
            self.yawn_in = self.dice.between(6.0, 20.0);
            self.habit_in = self.dice.between(5.0, 12.0);
            self.side = self.toward_pointer();
        }
        if m != Mode::Yawn
            && !(m == Mode::Sleep && self.seated)
            && !(m == Mode::Habit && self.habit.seated())
        {
            self.seated = matches!(m, Mode::Sit | Mode::Chair | Mode::Ledge);
        }
        self.mode = m;
        self.time = 0.0;
        self.spin = 0.0;
    }

    /// One of these, if she is to speak at all. `always` is for answers you asked for.
    pub fn say(&mut self, lines: &[&str], always: bool) {
        if !(always || (self.chatty && !self.hushed())) {
            return;
        }
        let Some(&line) = self.dice.pick(lines) else {
            return;
        };
        self.talk = (0.4 + line.chars().count() as f32 * 0.04).min(1.6);
        (self.on_say)(line);
    }

    // MARK: Touch

    pub fn over_head(&self, p: Vec2) -> bool {
        let from = p - self.feet - Vec2::new(0.0, (self.brow() - self.sunk()) * self.height);
        from.length() < self.stage.companion().map_or(0.125, |c| c.girth()) * self.height
    }
    pub fn over(&self, p: Vec2) -> bool {
        if self.over_head(p) {
            return true;
        }
        if let Some(c) = self.stage.companion() {
            return (p.x - self.feet.x).abs() < c.girth() * self.height
                && p.y > self.feet.y
                && p.y < self.feet.y + (self.brow() - self.sunk()) * self.height;
        }
        let (tall, sunk) = (self.tall(), self.sunk());
        let x = (p.x - self.feet.x).abs() / self.height / tall;
        let y = (p.y - self.feet.y) / self.height;
        let hem = 0.33 * tall - sunk;
        (y > 0.0 && y <= hem && x < 0.105) || (y > hem && y < 0.76 * tall - sunk && x < 0.165)
    }
    /// The box around everything `over` answers to, in screen points with Y up.
    pub fn hit_rect(&self) -> Rect {
        let h = self.height;
        let (wide, head) = match self.stage.companion() {
            Some(c) => (c.girth(), c.girth()),
            None => ((0.165 * self.tall()).max(0.125), 0.125),
        };
        Rect {
            x: self.feet.x - wide * h,
            y: self.feet.y,
            w: 2.0 * wide * h,
            h: (self.brow() - self.sunk() + head) * h,
        }
    }
    pub fn press(&mut self, p: Vec2) {
        if self.over(p) {
            self.pressed = Some(p);
        }
    }
    pub fn drag(&mut self, p: Vec2) {
        let Some(from) = self.pressed else { return };
        if self.mode == Mode::Held || (p - from).length() <= 6.0 {
            return;
        }
        self.enter(Mode::Held);
        self.quiet = 0.0;
        self.happy = 0.0;
        self.later = None;
        self.wants_up = false;
        self.say(self.lines().held, false);
    }
    pub fn release(&mut self) {
        if self.pressed.take().is_none() {
            return;
        }
        if self.mode != Mode::Held {
            self.poke();
            return;
        }
        // Let go of with a window's edge behind her, she sits down on it.
        let (feet, low) = (self.feet, 0.5 * self.height);
        let under = self
            .ledges(None)
            .into_iter()
            .find(|l| self.fits(l) && l.holds(feet.x) && feet.y <= l.y && feet.y > l.y - low);
        if let Some(l) = under {
            self.settle(&l);
        } else {
            self.fall = 0.0;
            self.dropped = true;
            self.hopped = false;
            self.enter(Mode::Fall);
        }
    }
    fn settle(&mut self, l: &Ledge) {
        self.grip = Some(Grip {
            id: l.id,
            x: self.feet.x - l.left,
            y: l.y,
        });
        self.enter(Mode::Ledge);
    }
    /// Hop off the window, and then do what was asked.
    fn come_down(&mut self, then: Option<Later>) {
        self.later = then;
        self.dropped = false;
        self.hopped = true;
        self.fall = when(self.mode == Mode::Ledge, 1.3);
        self.enter(Mode::Fall);
    }
    pub fn cheer(&mut self) {
        self.happy = 2.0;
    }
    /// Asked for from the menu: she stands up first.
    pub fn ask_up(&mut self) {
        if matches!(self.mode, Mode::Held | Mode::Fall) {
            return;
        }
        self.quiet = 0.0;
        if self.aloft() {
            self.come_down(None);
        } else {
            self.enter(Mode::Idle);
            self.wants_up = true;
        }
    }
    fn wake(&mut self) {
        self.quiet = 0.0;
        self.enter(Mode::Idle);
        self.surprise = 0.4;
        self.say(self.lines().woken, false);
    }
    fn poke(&mut self) {
        self.quiet = 0.0;
        if self.mode == Mode::Sleep {
            self.wake();
            return;
        }
        if matches!(self.mode, Mode::Sulk | Mode::Fall) {
            return;
        }
        self.pokes += 1;
        if self.pokes >= 4 {
            self.pokes = 0;
            self.perform(Mode::Sulk);
            self.say(self.lines().sulk, false);
            return;
        }
        self.hop(1.5);
        self.say(self.lines().poke, false);
    }
    /// A little jump. From a window's edge it is higher, so she comes down on it again.
    fn hop(&mut self, speed: f32) {
        self.dropped = self.mode == Mode::Ledge;
        self.hopped = self.dropped;
        self.surprise = 0.7;
        self.fall = if self.dropped { 2.4 } else { speed };
        self.enter(Mode::Fall);
    }
    fn pat(&mut self) {
        self.quiet = 0.0;
        if self.mode == Mode::Sleep {
            self.wake();
            return;
        }
        if self.mode == Mode::Sulk && self.time < 2.0 {
            return;
        }
        if !matches!(
            self.mode,
            Mode::Idle
                | Mode::Fall
                | Mode::Sit
                | Mode::Chair
                | Mode::Leap
                | Mode::Hang
                | Mode::Ledge
        ) {
            self.enter(self.sitting());
        }
        self.happy = 2.0;
        self.pats += 1;
        (self.on_pat)();
        if self.talk <= 0.0 {
            self.say(self.lines().pat, false);
        }
    }

    // MARK: Asking things of her

    /// Become another character: a small hop, and they say hello. (`become` is a reserved word in Rust.)
    pub fn become_look(&mut self, look: Look) {
        self.become_style(look.style());
    }
    pub fn become_style(&mut self, style: Style) {
        if &style == self.stage.style() {
            return;
        }
        self.wear(style);
        if matches!(self.mode, Mode::Held | Mode::Fall) {
            return;
        }
        self.quiet = 0.0;
        self.hop(1.3);
        self.say(self.lines().hello, false);
    }
    /// Change one thing about her on the spot, while she is being customised.
    pub fn wear(&mut self, style: Style) {
        self.stage.wear(style);
        self.stage.being.show(self.face);
        self.quiet = 0.0;
    }
    pub fn perform(&mut self, m: Mode) {
        if self.aloft() {
            self.come_down(Some(Later::Enter(m)));
        } else {
            self.enter(m);
        }
    }
    /// Start a habit. Those on the chair wait until she sits.
    pub fn perform_habit(&mut self, h: Habit) {
        if matches!(self.mode, Mode::Held | Mode::Fall) {
            return;
        }
        if self.aloft() {
            self.come_down(Some(Later::Habit(h)));
            return;
        }
        if h.seated() && !(self.seated && self.on_chair && self.seat >= 1.0) {
            let fresh = !self.seated;
            self.enter(Mode::Chair);
            if fresh && h == Habit::Popcorn {
                self.side = if self.feet.x > self.area.mid_x() {
                    -1.0
                } else {
                    1.0
                };
            }
            self.rest_for = 30.0;
            self.yawn_in = 30.0;
            self.next = Some(h);
        } else {
            self.habit = h;
            self.enter(Mode::Habit);
        }
    }
    pub fn ask_habit(&mut self, h: Habit) {
        self.quiet = 0.0;
        self.perform_habit(h);
        if h == Habit::Clock && self.countdown.is_none() {
            let line = format!("It's {}.", self.wall_clock());
            self.say(&[line.as_str()], true);
        }
    }
    /// A request from the menu. She finishes falling or being carried first.
    pub fn ask(&mut self, m: Mode) {
        if matches!(self.mode, Mode::Held | Mode::Fall) {
            return;
        }
        self.quiet = 0.0;
        if self.aloft() {
            self.come_down(Some(Later::Ask(m)));
            return;
        }
        if m == Mode::Dance && !self.is_companion() {
            if let Some(r) = (self.borrow)(false) {
                self.perform_routine(r);
                return;
            }
        }
        self.enter(if self.seated && m == self.sitting() {
            Mode::Idle
        } else {
            m
        });
    }
    /// Dance along to a motion file, once it has been read.
    pub fn perform_routine(&mut self, r: Routine) {
        // They are made for people.
        if matches!(self.mode, Mode::Held | Mode::Fall) || self.is_companion() {
            return;
        }
        if self.aloft() {
            self.come_down(Some(Later::Routine(r)));
            return;
        }
        self.quiet = 0.0;
        self.routine = Some(r);
        self.step = 0.0;
        self.joining = 0.0;
        self.enter(Mode::Routine);
    }
    pub fn walk(&mut self, to: f32) {
        self.goal = to;
        self.grip = None;
        self.enter(Mode::Walk);
    }
    fn catch_up(&mut self, l: Later) {
        match l {
            Later::Enter(m) => self.enter(m),
            Later::Ask(m) => self.ask(m),
            Later::Habit(h) => self.perform_habit(h),
            Later::Routine(r) => self.perform_routine(r),
        }
    }

    /// Into the nearest corner, and down on the floor out of the way.
    fn tuck(&mut self) {
        let edge = 0.25 * self.height;
        let (left, right) = (self.area.min_x() + edge, self.area.max_x() - edge);
        let corner = if self.feet.x - left < right - self.feet.x {
            left
        } else {
            right
        };
        if (self.feet.x - corner).abs() > 4.0 {
            self.walk(corner);
        } else {
            self.enter(Mode::Sit);
            self.side = if corner == left { 1.0 } else { -1.0 };
        }
    }
    /// Their own pose instead, for whoever cannot do this one.
    fn or_own(&self, m: Mode) -> Mode {
        if self.stage.style().gender.does(m) {
            m
        } else {
            Mode::Own
        }
    }
    /// One of the short dances from the library, unless there is none or it would not suit.
    fn borrow_short(&mut self) -> Option<Routine> {
        if self.is_companion() {
            None
        } else {
            (self.borrow)(true)
        }
    }
    fn choose_next(&mut self) {
        self.next_move = 4.0 + self.dice.between(0.0, 7.0);
        if self.late && self.dice.one_in(5) {
            self.enter(Mode::Yawn);
            return;
        }
        let timing = self
            .countdown
            .as_ref()
            .is_some_and(|c| c.kind == CountdownKind::Timer);
        if timing && self.dice.one_in(3) {
            self.perform_habit(Habit::Clock);
            return;
        }
        if self.quiet > 300.0 {
            self.enter(self.bed());
            self.yawn_in = 3.0; // and then she nods off
            return;
        }
        if self.panes.is_some() && self.dice.one_in(7) && self.climb() {
            return;
        }
        if self.listening {
            match self.dice.below(10) {
                0..=4 => {
                    self.perform_habit(Habit::Listen);
                    return;
                }
                5 => {
                    match self.borrow_short() {
                        Some(r) => self.perform_routine(r),
                        None => self.enter(Mode::Dance),
                    }
                    return;
                }
                _ => {}
            }
        }
        match self.dice.below(30) {
            0 => self.enter(Mode::Wave),
            1 => self.enter(Mode::Stretch),
            2 => self.enter(Mode::Spin),
            3 | 4 => {
                self.enter(Mode::Sit);
                if self.talk <= 0.0 && self.dice.one_in(3) {
                    self.say(self.lines().sit, false);
                }
            }
            5 => self.enter(Mode::Yawn),
            6 => match self.borrow_short() {
                Some(r) => {
                    let quiet = self.quiet;
                    self.perform_routine(r);
                    self.quiet = quiet;
                }
                None => self.enter(Mode::Dance),
            },
            14 => self.enter(self.or_own(Mode::Think)),
            15 => self.enter(self.or_own(Mode::Hips)),
            16 => self.enter(self.or_own(Mode::Behind)),
            17 | 18 => {
                self.enter(Mode::Chair);
                if self.talk <= 0.0 && self.dice.one_in(3) {
                    self.say(self.lines().chair, false);
                }
            }
            19 => self.enter(Mode::Own),
            20..=27 => {
                let mut some = self.habits();
                some.retain(|h| !h.seated() || self.dice.one_in(3));
                if let Some(&h) = self.dice.pick(&some) {
                    self.perform_habit(h);
                }
            }
            _ => {
                let edge = 0.25 * self.height;
                let low = (self.area.min_x() + edge).max(self.feet.x - 3.0 * self.height);
                let high = (self.area.max_x() - edge).min(self.feet.x + 3.0 * self.height);
                if high > low {
                    self.walk(self.dice.between(low, high));
                }
            }
        }
    }

    // MARK: Each frame

    /// `pointer` and `area` are in screen points with Y up; `area` is the part of the screen she may walk in.
    pub fn tick(&mut self, dt: f32, pointer: Vec2, area: Rect) {
        let dt = dt.min(0.1);
        self.area = area;
        self.clock += dt;
        self.time += dt;
        self.quiet += dt;
        if self.pressed.is_none() && self.over_head(pointer) && self.over_head(self.pointer) {
            self.rubbed += (pointer - self.pointer).length();
            if self.rubbed > self.height * 0.8 {
                self.rubbed = 0.0;
                self.pat();
            }
        }
        self.rubbed = (self.rubbed - dt * self.height * 0.25).max(0.0);
        self.pointer = pointer;
        if self.focusing() || self.doing.is_some() {
            self.quiet = self.quiet.min(60.0); // working is not being left alone
        }
        self.sense_in -= dt;
        if self.sense_in <= 0.0 {
            self.sense_in = 5.0;
            if let Some(s) = self.senses.as_mut().map(|f| f()) {
                self.notice(s);
            }
            if self.sight.is_some() {
                self.attend();
            }
            if let Some(f) = self.feed.as_mut().map(|f| f()) {
                self.mind(f);
            }
        }
        self.act(dt);
        self.watch();
        self.pace(dt);
        self.animate(dt);
    }

    /// Where she is and what comes next (`move` in Swift).
    fn act(&mut self, dt: f32) {
        let h = self.height;
        let area = self.area;
        let floor = area.min_y();
        if !(matches!(self.mode, Mode::Held | Mode::Fall) || self.aloft()) {
            // The floor moves when the taskbar or display changes.
            if self.feet.y > floor + 1.0 {
                self.fall = 0.0;
                self.enter(Mode::Fall);
            } else {
                self.feet.y = floor;
            }
            self.feet.x = kept(self.feet.x, area.min_x() + 0.2 * h, area.max_x() - 0.2 * h);
        }
        let time = self.time;
        match self.mode {
            Mode::Idle => {
                if time > 1.5 && self.happy <= 0.0 && !self.posing {
                    if self.hushed() {
                        self.tuck();
                        return;
                    }
                    if let Some(h) = self.task() {
                        self.get_to(h);
                        return;
                    }
                }
                if self.wants_up && self.seat == 0.0 {
                    self.wants_up = false;
                    if !self.climb() {
                        self.say(&["There's no window I can climb."], true);
                    }
                    return;
                }
                if time > self.next_move && self.happy <= 0.0 && !self.posing {
                    self.choose_next();
                }
                self.next_line -= dt;
                if self.next_line <= 0.0
                    && !self.focusing()
                    && self.doing != Some(Activity::Watching)
                {
                    self.say(self.lines().idle, false);
                    self.next_line = self.dice.between(120.0, 260.0);
                }
                if self.time > 6.0 {
                    self.pokes = 0;
                }
            }
            Mode::Walk => {
                let gap = self.goal - self.feet.x;
                let step = self.gait().0 * dt * h;
                if gap.abs() <= step {
                    self.feet.x = self.goal;
                    self.enter(if self.grip.is_none() {
                        Mode::Idle
                    } else {
                        Mode::Leap
                    });
                } else {
                    self.feet.x += if gap > 0.0 { step } else { -step };
                }
            }
            Mode::Held => {
                let k = 1.0 - (-18.0 * dt).exp();
                self.feet.x += (self.pointer.x - self.feet.x) * k;
                self.feet.y += (self.pointer.y - (self.brow() + 0.01) * h - self.feet.y) * k;
            }
            Mode::Fall => {
                self.fall -= 7.0 * dt;
                let from = self.feet.y;
                self.feet.y += self.fall * dt * h;
                if self.dropped && self.fall < 0.0 {
                    if let Some(l) = self.caught(from, self.feet.y) {
                        self.crouch = (self.fall.abs() * 0.28).min(1.0);
                        self.settle(&l);
                        return;
                    }
                }
                self.feet.x = kept(self.feet.x, area.min_x() + 0.2 * h, area.max_x() - 0.2 * h);
                if self.feet.y <= floor {
                    self.feet.y = floor;
                    self.crouch = (self.fall.abs() * 0.28).min(1.0);
                    if self.fall < -2.2 && self.talk <= 0.0 && !self.hopped {
                        self.say(self.lines().landed, false);
                    }
                    self.dropped = false;
                    self.hopped = false;
                    self.enter(Mode::Idle);
                    if let Some(then) = self.later.take() {
                        self.catch_up(then);
                    }
                }
            }
            Mode::Wave => self.stop_after(2.4),
            Mode::Stretch => self.stop_after(3.0),
            Mode::Spin => {
                self.spin = TAU * smooth(0.0, 1.1, time);
                self.stop_after(1.3);
            }
            Mode::Sulk => {
                if time > if self.scolding { 60.0 } else { 6.0 } {
                    self.scolding = false;
                    self.enter(Mode::Idle);
                }
            }
            Mode::Bow => self.stop_after(2.6),
            Mode::Own => self.stop_after(5.0),
            Mode::Habit => {
                if time > self.habit.length()
                    && !(self.habit == Habit::Clock && self.last_moments())
                {
                    match self.task() {
                        Some(h) if self.habit.desk() || self.habit == h => self.perform_habit(h),
                        _ => self.enter(self.sitting()),
                    }
                }
            }
            Mode::Think | Mode::Hips | Mode::Behind => self.stop_after(7.0),
            Mode::Sit | Mode::Chair => {
                if let Some(h) = self.next {
                    if self.seat >= 1.0 {
                        self.perform_habit(h);
                    }
                    return;
                }
                if self.hushed() {
                    if self.on_chair {
                        self.enter(Mode::Idle);
                    } else {
                        self.rest_for = 5.0;
                        self.yawn_in = 5.0;
                    }
                    return;
                }
                if let Some(h) = self.task() {
                    let wait = if h == Habit::Popcorn { 0.5 } else { 2.0 };
                    if time > wait && self.happy <= 0.0 {
                        self.get_to(h);
                        return;
                    }
                }
                self.rest_for -= dt;
                self.yawn_in -= dt;
                if self.on_chair {
                    self.habit_in -= dt;
                }
                if self.habit_in <= 0.0
                    && self.on_chair
                    && self.seat >= 1.0
                    && self.happy <= 0.0
                    && self.quiet < 300.0
                    && self.rest_for > 1.0
                {
                    self.habit_in = self.dice.between(8.0, 16.0);
                    let mut some = self.habits();
                    some.retain(|h| h.seated());
                    if let Some(&h) = self.dice.pick(&some) {
                        self.perform_habit(h);
                    }
                    return;
                }
                if self.happy > 0.0 {
                    self.rest_for = self.rest_for.max(3.0);
                }
                if self.yawn_in <= 0.0 && self.happy <= 0.0 {
                    self.yawn_in = 60.0;
                    self.enter(Mode::Yawn);
                } else if self.rest_for <= 0.0 {
                    self.enter(Mode::Idle);
                }
            }
            Mode::Yawn => {
                if time > 3.4 {
                    if self.quiet > 300.0 {
                        // She only nods off on the chair.
                        let bed = self.bed();
                        if self.seated && self.on_chair == (bed == Mode::Chair) {
                            self.enter(Mode::Sleep);
                        } else {
                            self.enter(bed);
                            self.yawn_in = 3.0;
                        }
                        return;
                    }
                    if self.dice.one_in(3) {
                        self.say(self.lines().yawned, false);
                    }
                    self.enter(self.sitting());
                }
            }
            Mode::Dance => {
                self.spin = TAU * smooth(0.0, 1.0, (time * BEAT - 16.0) / 2.0);
                if time * BEAT > 20.5 {
                    self.say(self.lines().danced, false);
                    self.enter(Mode::Idle);
                }
            }
            Mode::Routine => {
                self.step += dt;
                if self.step >= self.routine.as_ref().map_or(0.0, |r| r.length()) - 0.4 {
                    self.say(self.lines().danced, false);
                    self.enter(Mode::Idle);
                }
            }
            Mode::Sleep => {}
            Mode::Leap => {
                let Some(g) = self.followed() else {
                    self.fall = 0.0;
                    self.hopped = true;
                    self.enter(Mode::Fall);
                    return;
                };
                // Crouch, then up to where her hands reach the edge, or straight onto a low one.
                let low = g.y - floor < 1.3 * h;
                let up = if low { g.y } else { g.y - self.hands() * h };
                let wind = 0.35;
                let flight = 0.35 + 0.16 * ((up - floor) / h).min(4.0);
                let t = ((time - wind) / flight).clamp(0.0, 1.0);
                if t <= 0.0 {
                    self.crouch = self.crouch.max(0.75 * smooth(0.0, wind, time));
                }
                self.feet.y = floor
                    + (up - floor) * (t * PI / 2.0).sin()
                    + when(low, (t * PI).sin() * 0.18 * h);
                if t >= 1.0 {
                    self.enter(if low { Mode::Ledge } else { Mode::Hang });
                }
            }
            Mode::Hang => {
                let Some(g) = self.followed() else {
                    self.fall = 0.0;
                    self.hopped = true;
                    self.enter(Mode::Fall);
                    return;
                };
                self.feet.y = g.y - self.hands() * h; // her hands stay on the edge and the rest of her moves
                if self.room_over(g.y) && time > 2.7 {
                    self.enter(Mode::Ledge);
                } else if time > 6.4 {
                    self.come_down(None);
                }
            }
            Mode::Ledge => {
                let Some(g) = self.followed() else {
                    self.fall = 0.0;
                    self.surprise = 0.7;
                    self.hopped = false;
                    self.dropped = false;
                    self.enter(Mode::Fall);
                    return;
                };
                self.lag *= (-7.0 * dt).exp();
                self.feet.y = g.y - self.rest() * smooth(0.0, 1.0, self.seat) + self.lag;
                self.rest_for -= dt;
                if self.hushed()
                    || self.task().is_some()
                    || (self.rest_for <= 0.0 && self.happy <= 0.0)
                {
                    self.come_down(None);
                    return;
                }
                if time > 4.0 && time - dt <= 4.0 && self.talk <= 0.0 && self.dice.one_in(3) {
                    self.say(self.nature().up_high(), false);
                }
            }
        }
    }
    fn stop_after(&mut self, seconds: f32) {
        if self.time > seconds {
            self.enter(Mode::Idle);
        }
    }
    /// Start on what she is to keep doing. At the desk that always begins with writing.
    fn get_to(&mut self, h: Habit) {
        self.perform_habit(if h.desk() { Habit::Study } else { h });
    }
    /// How high her hands are over her feet, in body heights.
    fn hands(&self) -> f32 {
        self.stage.being.holds_at(self.pull())
    }
    /// Hanging with straight arms (0), chin over the edge (1), or held up on straight arms (2).
    fn pull(&self) -> f32 {
        let Some(g) = self.grip else { return 0.0 };
        let s = |a: f32, b: f32| smooth(a, b, self.time);
        if self.room_over(g.y) {
            return s(1.0, 1.7) + s(1.8, 2.5);
        }
        // No higher than there is room for.
        let most = ((self.area.max_y() - g.y) / self.height / 0.22).clamp(0.0, 1.0);
        most * (s(1.0, 1.7) * (1.0 - s(2.4, 3.0)) + s(3.4, 4.1) * (1.0 - s(5.2, 5.8)))
    }

    /// How she walks: pace in body heights a second, steps a second (in radians) and how far each leg swings. The three go together, or her feet slide.
    fn gait(&self) -> (f32, f32, f32) {
        match self.nature() {
            Look::Original => (0.34, 5.0, 0.42),
            Look::Blazer => (0.31, 4.3, 0.445),
            Look::Buns => (0.27, 5.2, 0.32),
            Look::Bob => (0.45, 5.9, 0.47),
            Look::Ponytail => (0.38, 5.7, 0.41),
            Look::Pip => (0.40, 5.8, 0.42),
            Look::Mira => (0.32, 4.8, 0.40),
            Look::Rei => (0.31, 4.6, 0.41),
            Look::Sora => (0.33, 4.6, 0.44),
            Look::Zephyr => (0.38, 5.0, 0.47),
            Look::Kaelen => (0.30, 4.2, 0.44),
            Look::Bram => self
                .stage
                .companion()
                .map_or((0.30, 5.0, 0.40), |c| c.gait()),
        }
    }
    /// Arm angles for a hand resting in her lap.
    fn lap(&self) -> Reach {
        let long = self.stage.style().top.long_top();
        match (self.on_chair && self.seated, long) {
            (true, true) => [0.411, 0.064, 0.400, -0.722],
            (true, false) => [0.373, 0.015, 0.397, -0.619],
            (false, true) => [0.38, -0.02, 0.20, -0.26],
            (false, false) => [0.30, -0.04, 0.22, -0.26],
        }
    }
    fn rest_hands(&self, t: &mut Pose) {
        // Hands stay by her sides until there is a lap to rest them in.
        let down = if self.on_chair {
            smooth(0.25, 0.85, self.seat)
        } else {
            1.0
        };
        let a = blend([0.05, -0.05, 0.26, 0.0], self.lap(), down);
        for i in 0..2 {
            set(t, i, a);
        }
        if self.on_chair {
            t.palm = Vec2::splat(-1.3 * down);
            t.lift = Vec2::splat(0.2 * down);
            t.wrist = Vec2::splat(0.3 * down);
        }
    }

    /// At ease: weight on one leg and then the other, that knee straight and the other soft, arms loose at her sides.
    fn stand(&self, t: &mut Pose, breath: f32) {
        let clock = self.clock;
        let w = (3.0 * (clock * 0.21 + 0.8).sin()).tanh();
        t.tilt = 0.035 * w;
        let soft = Vec2::new(w.max(0.0), (-w).max(0.0));
        t.thigh = -0.13 * soft;
        t.knee = 0.25 * soft;
        t.arm_swing = Vec2::splat(0.02) - 0.05 * soft;
        t.arm_out = Vec2::splat(-0.075 + breath * 0.010);
        t.elbow = Vec2::splat(0.26) + 0.08 * soft;
        t.lean -= 0.02;
        // Everyone stands her own way.
        match self.nature() {
            Look::Original => {
                t.lean += 0.015;
                t.head_pitch += 0.03;
            }
            Look::Blazer => {
                // Leaning back, all her weight on one leg.
                t.lean -= 0.045;
                t.tilt *= 1.25;
            }
            Look::Buns => {
                // Hands together in front of her.
                for i in 0..2 {
                    set(t, i, [0.21, -0.17 + breath * 0.008, 0.18, -0.16]);
                }
            }
            Look::Bob => {
                // Never quite still.
                t.arm_out += Vec2::splat(0.03);
                t.lean += 0.05;
                t.roll += (clock * 2.2).sin() * 0.012;
            }
            Look::Pip => {
                // Rocking a little, pleased with herself.
                t.tilt *= 1.15;
                t.lean -= 0.02;
                t.head_roll += 0.04;
                t.roll += (clock * 1.5).sin() * 0.010;
            }
            Look::Mira => {
                // Chin up, one hand on her hip.
                set(t, 1, AKIMBO);
                t.wrist[1] = 0.35;
                t.curl[1] = 1.8;
                t.tilt *= 1.1;
                t.lean -= 0.03;
            }
            Look::Rei => {
                // Slouching, hands in the pockets of that coat.
                for i in 0..2 {
                    set(t, i, POCKET);
                }
                t.wrist = Vec2::splat(0.3);
                t.curl = Vec2::splat(1.6);
                t.lean += 0.05;
            }
            Look::Sora => {
                // Still and upright.
                t.tilt *= 0.5;
                t.thigh *= 0.4;
                t.knee *= 0.4;
                t.lean -= 0.02;
            }
            Look::Zephyr => {
                // Planted, chest out, ready for a portrait.
                t.tilt = 0.0;
                t.thigh = Vec2::ZERO;
                t.knee = Vec2::ZERO;
                t.arm_out += Vec2::splat(0.13);
                t.lean -= 0.05;
                t.curl = Vec2::splat(1.7);
            }
            Look::Kaelen => {
                // All his weight on one leg, a hand in his pocket.
                set(t, 0, POCKET);
                t.wrist[0] = 0.3;
                t.curl[0] = 1.6;
                t.tilt *= 1.2;
                t.lean -= 0.03;
            }
            Look::Bram => {}
            Look::Ponytail => {
                // Straight as a ruler.
                t.tilt *= 0.72;
                t.thigh *= 0.5;
                t.knee *= 0.5;
                t.elbow -= Vec2::splat(0.12);
                t.lean -= 0.02;
            }
        }
    }

    fn stroll(&self, t: &mut Pose, e: &mut Expression, reach: f32) {
        let (s, c) = self.stride.sin_cos();
        t.yaw = if self.goal > self.feet.x { 1.2 } else { -1.2 };
        t.thigh = Vec2::new(-s, s) * reach;
        t.knee = Vec2::new(0.12 + 0.75 * c.max(0.0), 0.12 + 0.75 * (-c).max(0.0));
        t.arm_swing = Vec2::new(s, -s) * 0.4;
        t.elbow = Vec2::splat(0.3);
        t.twist = s * 0.07;
        t.lean = 0.05;
        t.head_pitch = 0.06 + c.abs() * 0.03;
        match self.nature() {
            Look::Original | Look::Bram => {}
            Look::Blazer => {
                // Strolling, hands on her hips.
                for i in 0..2 {
                    set(t, i, POCKET);
                }
                t.wrist = Vec2::splat(0.3);
                t.curl = Vec2::splat(1.6);
                t.lean = -0.03;
                t.twist = s * 0.10;
                t.head_pitch -= 0.04;
            }
            Look::Buns => {
                // Small soft steps.
                t.arm_swing *= 0.45;
                t.elbow = Vec2::splat(0.55);
                t.head_roll = s * 0.06;
                t.lean = 0.06;
            }
            Look::Bob => {
                // Half running already.
                t.arm_swing *= 1.7;
                t.elbow = Vec2::splat(0.85);
                t.knee += Vec2::splat(0.10);
                t.lean = 0.09;
                t.roll = s * 0.03;
                e.smile = 0.5;
            }
            Look::Pip => {
                // A bit of a skip.
                t.arm_swing *= 1.35;
                t.elbow = Vec2::splat(0.45);
                t.head_roll = s * 0.05;
                t.lean = 0.02;
                t.head_pitch -= 0.05;
                e.smile = 0.4;
            }
            Look::Mira => {
                // In no hurry, hands behind her back, nose in the air.
                for i in 0..2 {
                    set(t, i, CLASPED);
                }
                t.wrist = Vec2::new(0.55, 0.75);
                t.curl = Vec2::splat(1.5);
                t.lean = -0.02;
                t.twist = s * 0.05;
                t.head_pitch = -0.07;
                e.smile = 0.3;
            }
            Look::Rei => {
                // Head down, hands in his pockets.
                for i in 0..2 {
                    set(t, i, POCKET);
                }
                t.wrist = Vec2::splat(0.3);
                t.curl = Vec2::splat(1.6);
                t.lean = 0.07;
                t.head_pitch += 0.06;
            }
            Look::Sora => {
                // A stroll, one hand behind his back.
                set(t, 1, CLASPED);
                t.wrist[1] = 0.6;
                t.curl[1] = 1.5;
                t.arm_swing[0] *= 0.7;
                t.lean = 0.0;
                t.head_pitch = 0.0;
                t.twist = s * 0.04;
            }
            Look::Zephyr => {
                // Sweeping in, so the cape can follow.
                t.arm_swing *= 1.2;
                t.arm_out += Vec2::splat(0.10);
                t.elbow = Vec2::splat(0.2);
                t.curl = Vec2::splat(1.7);
                t.lean = -0.04;
                t.twist = s * 0.12;
                t.head_pitch = -0.06;
            }
            Look::Kaelen => {
                // A tired roll of the shoulders, one hand in his pocket.
                set(t, 0, POCKET);
                t.wrist[0] = 0.3;
                t.curl[0] = 1.6;
                t.arm_swing[1] *= 0.6;
                t.lean = 0.02;
                t.roll = s * 0.022;
                t.head_pitch += 0.03;
            }
            Look::Ponytail => {
                // Marching.
                t.elbow = Vec2::splat(0.14);
                t.lean = 0.0;
                t.twist = s * 0.03;
                t.head_pitch = 0.0;
                t.arm_swing *= 1.1;
            }
        }
    }

    /// Everyone's own pose. `k` is how fast she eases into it.
    fn own(&self, t: &mut Pose, e: &mut Expression, k: &mut f32, dt: f32) {
        let (time, clock) = (self.time, self.clock);
        let s = |a: f32, b: f32| smooth(a, b, time);
        let on = s(0.0, 0.5) * (1.0 - s(4.5, 5.0));
        match self.nature() {
            Look::Bram => {}
            Look::Original => {
                // Nods off on her feet, then starts awake.
                let nod = s(0.3, 3.0) * (1.0 - s(3.3, 3.45));
                t.head_pitch = 0.44 * nod;
                t.lean += 0.08 * nod;
                t.head_roll = 0.10 * nod;
                e.lid = when(nod > 0.45, 1.0);
                e.wide = when(time > 3.35 && time < 4.2, 1.0);
            }
            Look::Blazer => {
                // One hand on her hip, the other flicks a lazy salute.
                let flick = s(2.2, 2.5);
                set(t, 1, POCKET);
                t.wrist[1] = 0.3;
                t.curl[1] = 1.6;
                let salute = [0.292, 1.143, 0.376, 2.391];
                set(t, 0, blend(salute, [0.35, 1.30, 0.20, 1.55], flick));
                t.curl[0] = 0.5;
                t.head_roll = 0.10;
                t.lean -= 0.03;
                e.smile = 0.6;
            }
            Look::Buns => {
                // Cheeks in her hands, swaying.
                for i in 0..2 {
                    set(t, i, [0.464, -0.057, 2.306, 0.719]);
                }
                t.curl = Vec2::splat(0.6);
                t.roll = (clock * 2.4).sin() * 0.045;
                t.head_roll = (clock * 2.4).sin() * 0.10;
                e.smile = 1.0;
                e.happy = true;
            }
            Look::Bob => {
                // Both arms up and bouncing.
                let hop = (time * 6.2).sin().abs();
                t.arm_out = Vec2::splat(2.45 + 0.15 * hop);
                t.elbow_out = Vec2::splat(0.25);
                t.elbow = Vec2::splat(0.1);
                t.arm_swing = Vec2::ZERO;
                t.curl = Vec2::splat(2.4);
                t.thigh = Vec2::splat(-0.30 * (1.0 - hop) * on);
                t.knee = Vec2::splat(0.60 * (1.0 - hop) * on);
                t.tilt = 0.0;
                e.smile = 1.0;
                e.mouth = 0.5;
                *k = 1.0 - (-16.0 * dt).exp();
            }
            Look::Pip => {
                // One hand on her hip, a finger wagging: she knows something you do not.
                set(t, 1, POCKET);
                t.wrist[1] = 0.3;
                t.curl[1] = 1.6;
                let a = solved("wag", 0);
                set(t, 0, low_half(&a));
                t.palm[0] = a[4];
                t.lift[0] = a[5];
                t.wrist[0] = a[6] + (time * 7.0).sin() * 0.24;
                t.curl[0] = a[7];
                t.point[0] = 1.0;
                t.head_roll = 0.08 + (time * 3.5).sin() * 0.03;
                t.head_pitch = -0.05;
                t.lean -= 0.02;
                e.smile = 0.7;
                e.gaze = [0.0, 0.0];
            }
            Look::Mira => {
                // Gathers her hair, tosses it back over her shoulder, then a hand on each hip.
                let toss = s(1.2, 1.5);
                let home = s(2.3, 3.0);
                set(t, 1, AKIMBO);
                t.wrist[1] = 0.35;
                t.curl[1] = 1.8;
                let gather = solved("twirl", 0);
                let flung = [0.10, 1.05, 0.45, 0.95];
                let arm = blend(low_half(&gather), flung, toss);
                set(t, 0, blend(arm, AKIMBO, home));
                t.palm[0] = gather[4] * (1.0 - toss);
                t.lift[0] = gather[5] * (1.0 - toss);
                t.wrist[0] = mix(gather[6], 0.35, toss);
                t.curl[0] = mix(mix(1.6, 0.5, toss), 1.8, home);
                let shake = toss * (1.0 - s(1.7, 2.3));
                t.head_roll = 0.08 * (1.0 - toss) - 0.12 * shake + 0.05 * home;
                t.head_yaw += 0.10 * (1.0 - toss) - 0.22 * shake;
                t.head_pitch -= 0.06 + 0.08 * shake;
                e.lid = when(shake > 0.4, 1.0);
                e.smile = 0.6;
                *k = 1.0 - (-13.0 * dt).exp();
            }
            Look::Rei => {
                // Rubs the back of his neck and looks anywhere but at you.
                let a = solved("nape", 0);
                set(t, 0, low_half(&a));
                t.palm[0] = a[4];
                t.lift[0] = a[5];
                t.wrist[0] = a[6] + (time * 5.0).sin() * 0.08;
                t.curl[0] = a[7];
                set(t, 1, POCKET);
                t.wrist[1] = 0.3;
                t.curl[1] = 1.6;
                t.head_yaw = 0.30;
                t.head_pitch = 0.12;
                t.head_roll = 0.08;
                e.gaze = [0.75, -0.25];
            }
            Look::Sora => {
                // Pushes his glasses up with one finger. A pause, and the smallest smile.
                let up = s(0.2, 0.9) * (1.0 - s(2.4, 3.1));
                let push = s(1.0, 1.3) * (1.0 - s(1.7, 2.1));
                let a = solved("bridge", 0);
                let rest = arm_of(t, 0);
                set(t, 0, blend(rest, low_half(&a), up));
                t.palm[0] = a[4] * up;
                t.lift[0] = (a[5] + 0.05 * push) * up;
                t.wrist[0] = a[6] * up;
                t.curl[0] = mix(1.0, a[7], up);
                t.point[0] = up;
                set(t, 1, CLASPED);
                t.wrist[1] = 0.6;
                t.curl[1] = 1.5;
                t.head_pitch = 0.07 * up - 0.05 * push;
                t.head_yaw *= 1.0 - up;
                t.lean = -0.02;
                e.lid = when(push > 0.3, 1.0);
                e.smile = 0.5;
            }
            Look::Zephyr => {
                // A fist to his chest, then one arm flung wide at a crowd only he can see.
                let fling = s(1.5, 1.95);
                let home = s(4.0, 4.7);
                let chest = [0.80, 0.02, 1.30, -1.45];
                let wide = [0.35, 1.35, 0.15, 0.10];
                let rest = arm_of(t, 0);
                set(t, 0, blend(blend(chest, wide, fling), rest, home));
                set(t, 1, AKIMBO);
                t.wrist[1] = 0.35;
                t.curl = Vec2::new(mix(3.2, 0.3, fling), 1.8);
                let out = fling * (1.0 - home);
                t.lean = -0.05 - 0.05 * out;
                t.head_pitch = 0.10 * (1.0 - fling) - 0.12 * out;
                t.head_yaw = -0.25 * out;
                t.twist = -0.08 * out;
                e.lid = when(time < 1.4, 1.0);
                e.smile = 0.6;
                e.mouth = when(fling > 0.5 && time < 3.2, 0.4);
                *k = 1.0 - (-13.0 * dt).exp();
            }
            Look::Kaelen => {
                // Tugs his coat straight, then shakes his head at the state of things.
                let tug = s(0.2, 0.8) * (1.0 - s(2.2, 2.9));
                let pull = s(1.0, 1.2) * (1.0 - s(1.4, 1.7));
                let after = s(2.8, 3.3) * (1.0 - s(4.4, 4.9));
                for i in 0..2 {
                    let a = solved("fiddle", i);
                    let rest = arm_of(t, i);
                    set(t, i, blend(rest, low_half(&a), tug));
                    t.elbow[i] -= 0.10 * pull;
                    t.palm[i] = a[4] * tug;
                    t.lift[i] = a[5] * tug;
                    t.wrist[i] = a[6] * tug;
                    t.curl[i] = mix(t.curl[i], a[7], tug);
                }
                t.head_pitch = -0.05 * tug + 0.12 * after;
                t.head_yaw = ((time - 2.8) * 5.5).sin() * 0.24 * after;
                t.head_roll = -0.04;
                e.lid = when(after > 0.5, 0.7);
            }
            Look::Ponytail => {
                // Arms crossed, tapping one foot.
                set(t, 0, [0.492, 0.051, 0.437, -1.402]);
                set(t, 1, [0.347, 0.046, 0.395, -1.385]);
                t.curl = Vec2::splat(1.4);
                t.head_pitch -= 0.05;
                t.lean = -0.03;
                t.tilt = 0.03;
                t.thigh = Vec2::ZERO;
                t.knee = Vec2::new(0.0, 0.10 * (time * 9.0).sin().max(0.0));
            }
        }
    }

    /// Upright, hands in her lap, idly swinging one foot and then the other.
    fn on_the_chair(&self, t: &mut Pose, breath: f32) {
        let (clock, side) = (self.clock, self.side);
        self.rest_hands(t);
        t.yaw = side * 0.5;
        t.head_yaw -= side * 0.30;
        t.lean = 0.02 + breath * 0.008;
        let settled = smooth(0.95, 1.0, self.seat);
        let kick = (clock * 2.1).sin() * settled * (clock * 0.35).sin().max(0.0);
        t.knee = Vec2::new(kick.max(0.0), (-kick).max(0.0)) * -0.42;
        match self.nature() {
            Look::Original => {
                t.lean += 0.05;
                t.head_pitch += 0.05;
            }
            Look::Blazer => {
                t.lean -= 0.10;
                t.head_roll -= 0.06;
            }
            Look::Buns => t.head_roll += 0.06,
            Look::Bob => {
                let quick = (clock * 5.0).sin() * settled;
                t.knee = Vec2::new(quick.max(0.0), (-quick).max(0.0)) * -0.38;
                t.roll += (clock * 2.5).sin() * 0.02;
            }
            Look::Pip => {
                t.head_roll += (clock * 1.2).sin() * 0.05;
                t.lean -= 0.03;
            }
            Look::Mira => {
                t.knee = Vec2::ZERO;
                t.lean -= 0.06;
                t.head_pitch -= 0.07;
                t.head_roll += 0.05;
            }
            Look::Ponytail => {
                t.knee = Vec2::ZERO;
                t.lean -= 0.02;
                t.head_pitch -= 0.04;
            }
            Look::Rei => {
                t.knee *= 0.4;
                t.lean += 0.06;
                t.head_pitch += 0.06;
            }
            Look::Sora => {
                t.knee = Vec2::ZERO;
                t.lean -= 0.02;
            }
            Look::Zephyr => {
                t.knee = Vec2::ZERO;
                t.lean -= 0.07;
                t.head_pitch -= 0.06;
            }
            Look::Kaelen => {
                t.knee = Vec2::ZERO;
                t.lean -= 0.08;
                t.head_roll -= 0.05;
            }
            Look::Bram => {}
        }
    }

    /// One frame, on whichever body is on screen.
    fn animate(&mut self, dt: f32) {
        if self.is_companion() {
            self.animate_companion(dt);
            return;
        }
        let h = self.height;
        let (clock, time, side, seated) = (self.clock, self.time, self.side, self.seated);
        let nature = self.nature();
        let to = (self.pointer - self.feet) / h - Vec2::new(0.0, self.brow() - self.sunk());
        let (dx, dy) = (to.x, to.y);
        let near = to.length() < 0.62;
        self.peek = (self.peek + if near { 3.0 } else { -1.5 } * dt).clamp(0.0, 1.0);
        let breath = (clock * if self.mode == Mode::Sleep { 1.4 } else { 2.2 }).sin();
        let eased = |rate: f32| 1.0 - (-rate * dt).exp();
        let s = |a: f32, b: f32| smooth(a, b, time);

        let mut t = Pose::default();
        let mut e = Expression::default();
        let mut k = eased(9.0);
        t.arm_out = Vec2::splat(0.02 + breath * 0.012);
        t.lean = breath * 0.008;
        if !seated
            && matches!(
                self.mode,
                Mode::Idle
                    | Mode::Wave
                    | Mode::Sleep
                    | Mode::Sulk
                    | Mode::Yawn
                    | Mode::Think
                    | Mode::Hips
                    | Mode::Behind
                    | Mode::Own
                    | Mode::Habit
            )
        {
            self.stand(&mut t, breath);
        }

        if matches!(
            self.mode,
            Mode::Idle
                | Mode::Wave
                | Mode::Sit
                | Mode::Chair
                | Mode::Ledge
                | Mode::Think
                | Mode::Hips
                | Mode::Behind
                | Mode::Own
                | Mode::Habit
        ) {
            // Eyes first, then head, then shoulders follow the pointer.
            let turn = dx.atan2(0.9);
            t.head_yaw = (turn * 0.6).clamp(-0.55, 0.55);
            t.yaw = (turn * 0.32).clamp(-0.45, 0.45);
            t.head_yaw -= t.yaw * 0.4;
            t.head_pitch = (-dy * 0.35).clamp(-0.35, 0.3);
            t.head_roll = (clock * 0.7).sin() * 0.03;
            if !seated {
                t.head_pitch += match nature {
                    Look::Original => 0.04,
                    Look::Ponytail => -0.04,
                    Look::Mira | Look::Zephyr => -0.07,
                    Look::Rei => 0.05,
                    _ => 0.0,
                };
                t.head_roll += match nature {
                    Look::Buns => 0.05,
                    Look::Blazer | Look::Kaelen => -0.05,
                    _ => 0.0,
                };
            }
            e.gaze = gaze(dx, dy);
            t.roll = (clock * 0.8).sin() * 0.008;
        }

        match self.mode {
            Mode::Walk => {
                let (_, steps, reach) = self.gait();
                self.stride += dt * steps;
                self.stroll(&mut t, &mut e, reach);
                k = eased(16.0);
            }
            Mode::Held => {
                let s = (clock * 7.0).sin();
                t.thigh = Vec2::new(-0.15 + s * 0.3, -0.15 - s * 0.3);
                t.knee = Vec2::new(0.45 - s * 0.25, 0.45 + s * 0.25);
                t.arm_out = Vec2::splat(0.55 + (clock * 5.0).sin() * 0.1);
                t.elbow = Vec2::splat(0.35);
                t.head_pitch = 0.12;
            }
            Mode::Fall => {
                t.arm_out = Vec2::splat(1.1);
                t.elbow = Vec2::splat(0.3);
                t.thigh = Vec2::new(-0.35, -0.1);
                t.knee = Vec2::new(0.6, 0.35);
                k = eased(14.0);
            }
            Mode::Wave => {
                t.arm_out = Vec2::new(1.9, -0.06);
                t.elbow = Vec2::new(0.1, 0.28);
                t.elbow_out = Vec2::new(0.75 + (clock * 11.0).sin() * 0.38, 0.0);
                t.head_roll = 0.1;
                e.smile = 0.5;
            }
            Mode::Stretch => {
                let up = s(0.0, 0.7) * (1.0 - s(2.2, 2.8));
                t.arm_out = Vec2::splat(0.05 + 2.75 * up);
                t.elbow_out = Vec2::splat(0.25 * up);
                t.lean = -0.12 * up;
                t.head_pitch = -0.2 * up;
                t.roll = (time * 3.0).sin() * 0.05 * up;
                e.lid = when(up > 0.5, 1.0);
                e.mouth = when(up > 0.5, 0.6);
            }
            Mode::Spin => t.arm_out = Vec2::splat(0.5),
            Mode::Sulk => {
                t.yaw = PI * 0.94;
                t.head_pitch = 0.22;
                t.lean = 0.04;
            }
            Mode::Sleep => {
                t.head_pitch = 0.42 + breath * 0.04;
                t.head_roll = 0.14;
                t.lean = 0.06 + breath * 0.012;
                t.roll = (clock * 0.5).sin() * 0.02;
                e.lid = 1.0;
                if seated {
                    self.rest_hands(&mut t);
                    t.yaw = side * 0.5;
                    if self.on_chair {
                        t.lean += 0.04;
                    }
                }
            }
            Mode::Sit => {
                // Hands in her lap.
                self.rest_hands(&mut t);
                // Turned a little to one side, so she reads as kneeling.
                t.lean = 0.07 + breath * 0.008;
                t.yaw = t.yaw * 0.3 + side * 0.5;
                t.head_yaw -= side * 0.30;
            }
            Mode::Chair => self.on_the_chair(&mut t, breath),
            Mode::Leap => {
                t.yaw = PI;
                t.arm_out = Vec2::splat(if time > 0.25 { 2.85 } else { 0.3 });
                t.head_pitch = -0.25;
                if time > 0.35 {
                    t.thigh = Vec2::new(-0.35, 0.05);
                    t.knee = Vec2::new(0.7, 0.35);
                }
                k = eased(15.0);
            }
            Mode::Hang => {
                // Seen from behind: she faces the window she is climbing.
                let p = self.pull();
                let (a, b) = (p.min(1.0), (p - 1.0).max(0.0));
                let sway = (clock * 3.2).sin() * (1.0 - b);
                t.yaw = PI;
                t.arm_out = Vec2::splat(mix(mix(2.85, 1.25, a), 0.30, b));
                t.elbow_out = Vec2::splat(mix(mix(0.05, 1.65, a), 0.0, b));
                t.elbow = Vec2::splat(0.05);
                t.curl = Vec2::splat(1.8);
                t.head_pitch = -0.25 * (1.0 - a) + 0.1 * a;
                let tucked = a * (1.0 - b);
                t.thigh =
                    Vec2::new(-0.10 + sway * 0.16, -0.10 - sway * 0.16) - Vec2::splat(0.5 * tucked);
                t.knee =
                    Vec2::new(0.30 - sway * 0.14, 0.30 + sway * 0.14) + Vec2::splat(0.7 * tucked);
                k = eased(14.0);
            }
            Mode::Ledge => {
                // Hands on the edge beside her, legs swinging in turn.
                let pace = match nature {
                    Look::Original => 1.7,
                    Look::Buns => 2.0,
                    Look::Blazer => 1.9,
                    Look::Mira => 1.6,
                    Look::Ponytail => 2.2,
                    Look::Pip => 3.0,
                    Look::Bob => 4.2,
                    Look::Rei => 1.8,
                    Look::Sora => 1.5,
                    Look::Zephyr => 1.9,
                    Look::Kaelen => 1.4,
                    Look::Bram => 2.0,
                };
                let far = match nature {
                    Look::Bob => 0.55,
                    Look::Ponytail | Look::Mira | Look::Sora | Look::Kaelen => 0.30,
                    _ => 0.45,
                };
                let on = smooth(0.9, 1.0, self.seat);
                let s = (clock * pace).sin();
                t.yaw = side * 0.72;
                t.head_yaw -= side * 0.40;
                t.knee = Vec2::new(-far * 0.75 + s * far, -far * 0.75 - s * far) * on;
                for i in 0..2 {
                    set(&mut t, i, [-0.12, 0.24, 0.10, -0.08]);
                }
                t.lean = -0.04 + breath * 0.008;
                t.roll = s * 0.012;
                t.head_roll += (clock * pace * 0.5).sin() * 0.05;
                e.smile = e.smile.max(0.4);
                if nature == Look::Mira {
                    t.head_pitch -= 0.06;
                }
            }
            Mode::Bow => {
                // A polite bow from the waist, hands together in front.
                let down = s(0.1, 0.8) * (1.0 - s(1.6, 2.4));
                t.lean = 0.52 * down;
                t.head_pitch = 0.16 * down + t.lean * 0.5;
                for i in 0..2 {
                    set(&mut t, i, [0.21 + 0.25 * down, -0.17, 0.18, -0.16]);
                }
                t.thigh = Vec2::ZERO;
                t.knee = Vec2::ZERO;
                e.lid = when(down > 0.5, 1.0);
                k = eased(12.0);
            }
            Mode::Think => {
                // One hand to her chin, the other holding that elbow, looking up at nothing.
                set(&mut t, 0, [1.022, -0.650, 0.240, -2.172]);
                set(&mut t, 1, [0.182, 0.000, 0.584, -1.497]);
                t.wrist = Vec2::new(0.25, 0.1);
                t.curl = Vec2::new(3.4, 1.6);
                t.head_roll = 0.11 + (clock * 0.9).sin() * 0.02;
                t.head_pitch = -0.06;
                e.gaze = [0.5, 0.75];
                t.yaw = 0.18;
                t.head_yaw = 0.05;
            }
            Mode::Hips => {
                for i in 0..2 {
                    set(&mut t, i, AKIMBO);
                }
                t.arm_out += Vec2::splat(breath * 0.01);
                t.wrist = Vec2::splat(0.35);
                t.curl = Vec2::splat(1.8);
                t.lean = -0.05;
                e.smile = e.smile.max(0.5);
            }
            Mode::Behind => {
                // Hands behind her back, leaning over a little to look at you.
                for i in 0..2 {
                    set(&mut t, i, CLASPED);
                }
                t.wrist = Vec2::new(0.55, 0.75);
                t.curl = Vec2::splat(1.5);
                t.lean = 0.10;
                t.head_pitch -= 0.06;
                t.head_roll = 0.10 * (clock * 0.8).sin();
                e.smile = e.smile.max(0.4);
            }
            Mode::Own => self.own(&mut t, &mut e, &mut k, dt),
            Mode::Habit => {
                if self.habit.seated() {
                    self.rest_hands(&mut t);
                    t.lean = 0.02 + breath * 0.008;
                }
                let peek = smooth(0.0, 1.0, self.peek);
                self.habit.shape(&mut t, &mut e, time, clock, peek);
                if self.habit.seated() {
                    t.yaw = side * 0.5;
                    t.head_yaw -= side * 0.18;
                }
                if self.habit == Habit::Popcorn {
                    t.head_yaw += side * 0.30;
                }
                if self.habit == Habit::Paper && self.peek > 0.5 {
                    t.head_yaw = (dx.atan2(0.9) * 0.6).clamp(-0.5, 0.5) - side * 0.3;
                    e.gaze = gaze(dx, dy);
                }
            }
            Mode::Yawn => {
                // Breathe in slowly, hand up to her mouth, then let it all go.
                let up = s(0.15, 1.0) * (1.0 - s(2.3, 3.0));
                let open = s(0.55, 1.2) * (1.0 - s(2.0, 2.5));
                let rest = if seated {
                    self.lap()
                } else {
                    [0.0, -0.07, 0.27, 0.0]
                };
                let mouth = [0.96, 0.03, 2.21, 1.14];
                let mut arm = blend(rest, mouth, up);
                // Turns in last, so the arm rises close to her.
                arm[3] = mix(rest[3], arm[3], up * up * up);
                set(&mut t, 0, rest);
                set(&mut t, 1, arm);
                if seated {
                    t.yaw = side * 0.5;
                }
                t.head_pitch = -0.16 * open + 0.10 * s(2.4, 3.0);
                t.head_roll = 0.07 * up;
                t.lean = -0.05 * open;
                e.mouth = (open * 1.7 * 5.0).round() / 5.0;
                e.lid = when(up > 0.35, 1.0);
            }
            Mode::Dance => {
                let b = time * BEAT;
                let sway = (b * PI).sin();
                let bob = sway.abs();
                let done = smooth(18.0, 18.6, b);
                let on = smooth(0.0, 1.0, b) * (1.0 - done);
                let raise = smooth(7.6, 8.6, b) * (1.0 - smooth(15.4, 16.2, b));
                // Step in place, one knee at a time.
                let steps = Vec2::new(sway.max(0.0), (-sway).max(0.0));
                t.thigh = steps * -0.62 * on;
                t.knee = steps * 1.15 * on;
                t.roll = sway * 0.075 * on;
                t.twist = sway * 0.14 * on;
                t.head_roll = -sway * 0.11 * on;
                t.head_pitch = 0.05 * bob * on;
                // First elbows in and hands bobbing, then arms up and waving side to side.
                t.arm_swing =
                    Vec2::new(0.25 + sway * 0.35, 0.25 - sway * 0.35) * on * (1.0 - raise);
                t.elbow = Vec2::splat(0.12 + 1.35 * on * (1.0 - raise));
                t.arm_out = Vec2::splat(0.05 + 0.13 * on + 2.35 * raise)
                    + Vec2::new(-sway, sway) * 0.28 * raise;
                t.elbow_out = Vec2::splat(0.30 * raise);
                if b > 16.0 && b < 18.0 {
                    t.arm_out = Vec2::splat(0.55);
                    t.arm_swing = Vec2::ZERO;
                    t.elbow = Vec2::splat(0.2);
                }
                // A tiny curtsy of a finish.
                t.head_pitch += 0.16 * done;
                t.head_roll += 0.08 * done;
                t.arm_out += Vec2::splat(0.32 * done);
                e.smile = 0.6;
                e.happy = done > 0.5;
                k = eased(14.0);
            }
            Mode::Routine => {
                e.smile = 0.6;
                if let Some(r) = &self.routine {
                    r.show(self.step, &mut e);
                }
            }
            Mode::Idle => {}
        }
        if self.listening
            && matches!(
                self.mode,
                Mode::Idle | Mode::Sit | Mode::Chair | Mode::Habit
            )
            && self.habit != Habit::Listen
        {
            t.head_pitch += 0.035 * (clock * TAU * 1.5).sin(); // nodding along
        }
        let phones = self.listening || (self.mode == Mode::Habit && self.habit == Habit::Listen);
        self.phones_on = (self.phones_on + if phones { 3.0 } else { -4.0 } * dt).clamp(0.0, 1.0);
        let dancing = self.mode == Mode::Routine;
        self.joining = (self.joining + if dancing { dt / 0.5 } else { -dt / 0.4 }).clamp(0.0, 1.0);
        if self.joining == 0.0 && !dancing {
            self.routine = None;
        }

        self.feel(dt);
        if self.happy > 0.0 {
            t.head_roll = (clock * 5.0).sin() * 0.12;
            t.head_pitch = 0.1;
            if !seated {
                t.arm_out = Vec2::splat(0.06);
            }
            e.happy = true;
            e.smile = 1.0;
        }
        self.react(&mut e, dt);
        self.pose.ease(&t, k);
        self.fold(dt);
        self.dangle(dt);
        let yaw = self.pose.yaw + self.spin;
        self.trail.toss = when(
            self.mode == Mode::Own && nature == Look::Mira,
            s(1.2, 1.4) * (1.0 - s(1.65, 1.95)),
        );
        let whose = self.stage.generation;
        if let Some(b) = self.stage.body() {
            let feet = (self.feet / h).extend(0.0);
            self.trail.follow(b, whose, feet, clock, dt);
        }

        self.frame_time = dt;
        self.apply(yaw);
        self.wear_face(e);
    }

    // MARK: Shared by every body

    fn wear_face(&mut self, e: Expression) {
        if e != self.face {
            self.face = e;
            self.stage.being.show(e);
        }
    }
    fn feel(&mut self, dt: f32) {
        self.crouch *= (-5.0 * dt).exp();
        self.happy = (self.happy - dt).max(0.0);
        self.surprise = (self.surprise - dt).max(0.0);
        self.talk = (self.talk - dt).max(0.0);
    }
    /// Blinking, surprise and talking, over whatever the face was doing.
    fn react(&mut self, e: &mut Expression, dt: f32) {
        self.blink -= dt;
        if self.blink < -0.12 {
            self.blink = self.dice.between(1.8, 5.0);
        }
        if self.blink < 0.0 && self.surprise <= 0.0 {
            e.lid = 1.0;
        }
        if self.surprise > 0.0 || matches!(self.mode, Mode::Held | Mode::Fall) {
            e.wide = 1.0;
            e.mouth = e.mouth.max(0.35);
        }
        if self.talk > 0.0 && !matches!(self.mode, Mode::Stretch | Mode::Yawn) {
            e.mouth = if (self.clock * 17.0).sin() > 0.0 {
                0.55
            } else {
                0.1
            };
        }
    }
    /// Sitting down and getting up.
    fn fold(&mut self, dt: f32) {
        let carried = matches!(self.mode, Mode::Held | Mode::Fall);
        let hurry = if carried { 3.5 } else { 1.15 };
        // Floor or chair is settled while she stands, so changing from one to the other means getting up first.
        if self.seat == 0.0 {
            self.perch = when(self.seated && self.on_chair, 1.0);
        }
        let ledge = self.mode == Mode::Ledge;
        let settled = self.seated && self.perch == when(self.on_chair, 1.0);
        let wanted = self.perch == 1.0 && (settled || self.seat > 0.02) && !carried && !ledge;
        let rate = if wanted {
            2.6
        } else if carried {
            -9.0
        } else {
            -3.5
        };
        self.chair_in = (self.chair_in + rate * dt).clamp(0.0, 1.0);
        let down = settled && (self.perch == 0.0 || self.chair_in > 0.95 || ledge);
        self.seat = (self.seat + if down { 1.15 } else { -hurry } * dt).clamp(0.0, 1.0);
    }
    /// Swinging from the pointer, like a pendulum hung at the head.
    fn dangle(&mut self, dt: f32) {
        let vx = if dt > 0.0 {
            (self.feet.x - self.last_feet.x) / self.height / dt
        } else {
            0.0
        };
        let pull = when(self.mode == Mode::Held, (-vx * 0.12).clamp(-0.42, 0.42));
        self.swing_speed += ((pull - self.swing) * 70.0 - self.swing_speed * 7.0) * dt;
        self.swing += self.swing_speed * dt;
        self.last_feet = self.feet;
    }
    fn shade(&mut self, x: f32) {
        let up = (self.feet.y - self.area.min_y()) / self.height;
        self.shadow_opacity = (1.0 - up * 1.4).clamp(0.0, 1.0);
        self.shadow_position = Vec3::new(x, -up - 0.036, -0.6);
        self.stage.shadow_opacity = self.shadow_opacity;
        self.stage.shadow_position = self.shadow_position;
    }
    /// What the clock in her hands shows: how much of a countdown is left, and the time on the wall.
    fn wind_clock(&mut self) {
        let now = (self.now)();
        self.stage.props.dial = self
            .countdown
            .as_ref()
            .map(|c| (c.left(now) / c.length) as f32);
        self.stage.props.now = self.local_hm();
    }

    /// Tell a companion what is going on. Everything about how it looks is up to its own body.
    fn animate_companion(&mut self, dt: f32) {
        let h = self.height;
        let speed = if dt > 0.0 {
            (self.feet - self.last_feet) / h / dt
        } else {
            Vec2::ZERO
        };
        if self.mode == Mode::Walk {
            let steps = self.stage.companion().map_or(0.0, |c| c.gait().1);
            self.stride += dt * steps;
        }
        self.feel(dt);
        self.fold(dt);
        self.dangle(dt);
        self.routine = None;
        self.joining = 0.0;
        self.phones_on = 0.0;
        let mut e = Expression::default();
        let m = Moment {
            mode: self.mode,
            habit: self.habit,
            time: self.time,
            clock: self.clock,
            dt,
            seat: smooth(0.0, 1.0, self.seat),
            raised: self.perch > 0.5 && self.mode != Mode::Ledge,
            look: (self.pointer - self.feet) / h - Vec2::new(0.0, self.brow() - self.sunk()),
            stride: self.stride,
            heading: if self.goal > self.feet.x { 1.0 } else { -1.0 },
            side: self.side,
            pull: when(self.mode == Mode::Hang, self.pull()),
            crouch: self.crouch,
            spin: self.spin,
            swing: self.swing,
            speed,
            happy: self.happy > 0.0,
            listening: self.listening,
        };
        if let Some(c) = self.stage.companion_mut() {
            c.act(&m, &mut e);
        }
        self.react(&mut e, dt);
        if self.happy > 0.0 || e.happy {
            e.lid = 0.0;
        }
        self.wind_clock();
        let shown = self.mode == Mode::Habit && self.habit == Habit::Clock;
        let SceneStage { being, props, .. } = &mut self.stage;
        if let Some(c) = being.companion() {
            let turn = world_orientation(&c.base.graph, c.base.whole);
            props.clock(shown, c.clock_at(), turn, c.size() * 1.35, dt);
        }
        self.shade(0.0);
        self.wear_face(e);
    }

    /// Put the eased pose on a person's joints.
    fn apply(&mut self, yaw: f32) {
        self.wind_clock();
        let aloft = self.aloft();
        let (mode, pose, crouch, perch, swing) =
            (self.mode, self.pose, self.crouch, self.perch, self.swing);
        let SceneStage {
            being,
            chair: seat,
            props,
            ..
        } = &mut self.stage;
        let Some(b) = being.body_mut() else { return };
        // Kneeling folds her shins under her; the skirt follows her thighs and keeps them covered.
        let sit = smooth(0.0, 1.0, self.seat);
        let rise = (PI * sit).sin();
        let bend = crouch * (1.0 - sit);
        let floor = 1.0 - perch;
        let tuck = smooth(0.6, 1.0, sit) * floor; // on a chair her shins hang down and her feet stay as they are
        let thigh = (pose.thigh - Vec2::splat(bend * 0.75)) * (1.0 - sit)
            + Vec2::splat(mix(-1.24, -1.50, perch)) * sit;
        let knee = (pose.knee + Vec2::splat(bend * 1.5)) * (1.0 - sit)
            + (Vec2::splat(mix(2.81, 1.50, perch)) + pose.knee * perch) * sit;
        // Stand on whichever sole is lower.
        let mut lift = 0.0;
        if mode != Mode::Held || sit > 0.0 {
            let drop = |i: usize| 0.14 * thigh[i].cos() + 0.15 * (thigh[i] + knee[i]).cos();
            lift = (drop(0).max(drop(1)) - 0.29 - 0.055 * tuck)
                * if mode == Mode::Held { sit } else { 1.0 };
        }
        // Off the ground it is her hands or her seat that hold her, so moving her legs must not move the rest.
        if matches!(mode, Mode::Hang | Mode::Ledge) || (mode == Mode::Leap && self.time > 0.35) {
            lift = (0.14 * 1.5f32.cos() + 0.15 - 0.29) * sit;
        }
        // On a chair her thighs lie level from the hip itself, which is higher and further forward than where her legs hang under the skirt.
        let on_seat = sit * perch;
        let forward = Vec3::new(0.0, 0.097, 0.108) * on_seat;
        lift -= forward.y;
        for i in 0..2 {
            b.graph.nodes[b.thigh[i]].position = b.hips_at[i] + forward;
        }
        let turned = |x: f32, y: f32, z: f32| euler(Vec3::new(x, y, z));
        let q = Quat::from_rotation_z(swing + pose.roll) * Quat::from_rotation_y(yaw);
        let hang = Vec3::new(0.0, 0.85, 0.0);
        let tilt = pose.tilt * (1.0 - sit);
        let mut s = Stance {
            place: hang - Quat::from_rotation_z(swing) * hang
                + Vec3::new(0.0, lift, 0.0)
                + q * Vec3::new(0.0, 0.0, -chair::BACK * on_seat),
            turn: q,
            hips: turned(0.0, -pose.twist, tilt),
            ..Stance::default()
        };
        // Her back and neck share each bend between two joints.
        let back = turned(
            pose.lean + crouch * 0.35 + rise * 0.22,
            pose.twist * 2.0,
            -tilt * 1.5,
        );
        let look = turned(
            pose.head_pitch - pose.lean * 0.5,
            pose.head_yaw,
            pose.head_roll,
        );
        s.waist = part_quat(back, 0.5);
        s.chest = s.waist.inverse() * back;
        s.neck = part_quat(look, 0.4);
        s.head = s.neck.inverse() * look;
        for i in 0..2 {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let out = pose.arm_out[i] + crouch * 0.4;
            s.limbs[i] = turned(-pose.arm_swing[i], 0.0, side * out);
            // Shoulders rise with raised arms.
            s.collar[i] = Quat::from_rotation_z(side * 0.38 * smooth(0.4, 2.6, out));
            s.limbs[2 + i] = turned(-pose.elbow[i], 0.0, side * pose.elbow_out[i]);
            s.limbs[4 + i] = Quat::from_rotation_y(side * pose.palm[i])
                * turned(-pose.lift[i], 0.0, side * pose.wrist[i]);
            let inward = -side * 0.022 * (1.0 - sit); // ankles a little closer than hips
            s.limbs[6 + i] = turned(thigh[i], 0.0, inward - tilt);
            s.limbs[8 + i] = turned(knee[i], 0.0, 0.0);
            let ankle = if matches!(mode, Mode::Held | Mode::Hang) && sit == 0.0 {
                0.35
            } else {
                -(thigh[i] + knee[i]) * mix(0.85, 0.5, perch * sit)
            };
            s.limbs[10 + i] = turned(ankle * (1.0 - tuck) + 1.38 * tuck, 0.0, -inward);
        }
        let push = 0.13 * (1.0 - 0.16 * sit); // far enough forward to clear her knees
        for f in b.foot {
            // Tucked away under the skirt.
            b.graph.nodes[f].scale =
                Vec3::new(0.86, 1.0 - 0.42 * sit * floor, 0.95 - 0.60 * sit * floor);
        }
        let sway = self.trail.locks[5].x * 0.25;
        let mut skirt = Vec3::new(-thigh[0].sin() * push, -thigh[1].sin() * push, sway);
        s.skirt = skirt;
        s.fingers = Stance::easy(1.0 - 0.6 * sit);
        for i in 0..2 {
            for f in 0..4 {
                let straight = if f == 0 { 1.0 - pose.point[i] } else { 1.0 };
                s.fingers[i * 6 + f] *= pose.curl[i] * straight;
            }
            // Pointing out of a fist: the thumb lies over the closed fingers, so the raised one is plainly her index finger.
            let fold = pose.point[i] * smooth(2.8, 3.5, pose.curl[i]);
            if fold <= 0.0 {
                continue;
            }
            let side = if i == 0 { -1.0 } else { 1.0 };
            for (k, turn) in THUMB.iter().enumerate() {
                let over = Vec4::from(turned(turn.x, side * turn.y, side * turn.z));
                let at = i * 6 + 4 + k;
                s.fingers[at] = s.fingers[at].lerp(over, fold);
            }
        }
        if let Some(routine) = self.routine.as_ref().filter(|_| self.joining > 0.0) {
            s = s.mixed(&routine.at(self.step), smooth(0.0, 1.0, self.joining));
            skirt = s.skirt + Vec3::new(0.0, 0.0, sway * self.joining);
        }
        b.hold(
            &s,
            !matches!(mode, Mode::Held | Mode::Fall) && !aloft && sit * floor < 0.3,
        );
        b.set_fingers(&s.fingers);
        let size = b.size();
        b.graph.nodes[b.root].position *= size;
        b.set_skirt(skirt, sit * floor, on_seat);
        seat.place(self.chair_in, sit, self.side * 0.5, size);
        let doing = (mode == Mode::Habit).then_some(self.habit);
        let facing = if self.habit.seated() {
            self.side * 0.5
        } else {
            yaw
        };
        props.place(doing, b, self.time, self.clock, facing, self.frame_time);
        let phones = &mut b.graph.nodes[b.phones];
        phones.hidden = self.phones_on <= 0.0;
        phones.scale = Vec3::new(1.0 + 0.35 * (1.0 - self.phones_on), 1.0, 1.0); // pulled apart to go on
        b.set_hair(&self.trail.locks);
        b.set_tie(self.trail.tie);
        let x = when(
            self.joining > 0.0,
            b.graph.nodes[b.root].position.x * self.joining,
        );
        self.shade(x);
    }

    // MARK: Keeping you company

    /// The hour and minute on the wall.
    fn local_hm(&self) -> (u32, u32) {
        let local = (self.now)().floor() as i64 + (self.utc_offset)();
        let minutes = local.rem_euclid(86_400) / 60;
        ((minutes / 60) as u32, (minutes % 60) as u32)
    }
    fn wall_clock(&self) -> String {
        let (hour, minute) = self.local_hm();
        if self.clock_24h {
            return format!("{hour}:{minute:02}");
        }
        let half = if hour < 12 { "AM" } else { "PM" };
        format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
    }
    pub fn focusing(&self) -> bool {
        self.countdown
            .as_ref()
            .is_some_and(|c| c.kind == CountdownKind::Focus)
    }
    fn free(&self) -> bool {
        !matches!(self.mode, Mode::Held | Mode::Fall) && !self.posing
    }
    fn start(&mut self, kind: CountdownKind, length: f64) {
        self.countdown = Some(Countdown::new(kind, length, (self.now)()));
    }
    pub fn count(&mut self, seconds: f64) {
        self.start(CountdownKind::Timer, seconds);
        self.shown = false;
        self.say(self.notes().timer, true);
        self.ask_habit(Habit::Clock);
    }
    pub fn focus(&mut self) {
        self.start(CountdownKind::Focus, self.focus_length);
        self.say(self.notes().focus, true);
        self.ask_habit(Habit::Study);
    }
    pub fn stop_counting(&mut self) {
        let worked = self.focusing();
        self.countdown = None;
        if worked && self.free() && self.seated {
            self.perform(Mode::Idle);
        }
    }
    /// The last few seconds of a timer, which she counts down holding the clock.
    pub fn last_moments(&self) -> bool {
        self.countdown
            .as_ref()
            .is_some_and(|c| c.kind == CountdownKind::Timer && c.left((self.now)()) <= 10.0)
    }
    pub fn watch(&mut self) {
        let Some((kind, length, left)) = self
            .countdown
            .as_ref()
            .map(|c| (c.kind, c.length, c.left((self.now)())))
        else {
            return;
        };
        if left > 0.0 {
            if self.last_moments() && !self.shown && self.free() && length >= 20.0 {
                self.shown = true;
                self.perform_habit(Habit::Clock);
            }
            return;
        }
        match kind {
            CountdownKind::Timer => {
                self.countdown = None;
                self.say(self.notes().ring, true);
                if self.free() {
                    self.perform(Mode::Wave);
                }
            }
            CountdownKind::Focus => {
                self.start(CountdownKind::Rest, self.rest_length);
                self.say(self.notes().rest, true);
                if self.free() {
                    self.perform(Mode::Stretch);
                }
            }
            CountdownKind::Rest => {
                self.start(CountdownKind::Focus, self.focus_length);
                self.say(self.notes().again, true);
                if self.free() {
                    self.perform_habit(Habit::Study);
                }
            }
        }
        (self.on_ring)();
    }
    /// What she does at the desk while you work: mostly writing.
    pub fn studying(&self) -> Habit {
        if self.is_companion() {
            return Habit::Study;
        }
        match self.dice.below(5) {
            0 | 1 => Habit::Study,
            2 => Habit::Pen,
            3 => Habit::Prop,
            _ => Habit::Trace,
        }
    }

    /// Remark on one thing at a time, and only while somebody is there.
    pub fn notice(&mut self, s: Senses) {
        if s.away > 600.0 || self.memory.last.is_some_and(|l| s.now - l > 600.0) {
            self.memory.gone = true;
        }
        self.memory.last = Some(s.now);
        self.late = s.late();
        if s.away >= 30.0 || !self.free() || self.hushed() {
            return;
        }
        let notes = self.notes();
        if let Some(b) = s.battery {
            if s.plugged && self.memory.hungry {
                self.memory.hungry = false;
                if !self.focusing() {
                    self.say(notes.charged, false);
                    return;
                }
            }
            if !s.plugged && b <= 20 && !self.memory.hungry {
                self.memory.hungry = true;
                self.say(notes.battery, false);
                return;
            }
        }
        if self.focusing() || self.doing == Some(Activity::Watching) {
            self.memory.gone = false;
            return;
        }
        let standing = matches!(
            self.mode,
            Mode::Idle | Mode::Walk | Mode::Sit | Mode::Chair | Mode::Sleep | Mode::Habit
        );
        let day = Some(s.day_key());
        let night = Some(s.night_key());
        let (line, m) = if (5..11).contains(&s.local_hour()) && self.memory.morning != day {
            self.memory.morning = day;
            self.memory.gone = false;
            (notes.morning, Mode::Wave)
        } else if self.memory.gone {
            self.memory.gone = false;
            (notes.back, Mode::Wave)
        } else if self.late && self.memory.night != night {
            self.memory.night = night;
            (notes.night, Mode::Yawn)
        } else {
            return;
        };
        self.say(line, false);
        if standing {
            self.perform(m);
        }
    }

    // MARK: Joining in

    /// What to keep doing for as long as you are at it. `None` when nothing asks for it.
    pub fn task(&self) -> Option<Habit> {
        if self.hushed() {
            return None;
        }
        if self.focusing() {
            return Some(self.studying());
        }
        match self.doing {
            Some(Activity::Watching) => Some(Habit::Popcorn),
            Some(Activity::Working) if self.resting <= 0.0 => Some(self.studying()),
            _ => None,
        }
    }
    /// Nothing said unless you asked for it.
    pub fn hushed(&self) -> bool {
        self.doing == Some(Activity::Presenting)
    }
    /// Look at what you are doing, and join in or stop.
    pub fn attend(&mut self) {
        let sight = self.sight.as_mut().map(|f| f());
        let now = (self.now)();
        self.attention.see(sight.as_ref(), now);
        let seen = &self.attention.now;
        self.listening = seen.contains(&Activity::Music)
            && !seen.contains(&Activity::Presenting)
            && !seen.contains(&Activity::Watching);
        let next = self.attention.first();
        if next == self.doing || !self.free() {
            return;
        }
        let hid = self.hushed();
        self.doing = next;
        self.studied = 0.0;
        self.resting = 0.0;
        if matches!(self.mode, Mode::Routine | Mode::Sulk) && next != Some(Activity::Presenting) {
            return;
        }
        let Some(next) = next else {
            let joined = matches!(self.habit, Habit::Popcorn | Habit::Listen)
                || (self.habit.desk() && !self.focusing());
            if (self.mode == Mode::Habit && joined) || (hid && self.mode == Mode::Sit) {
                self.perform(Mode::Idle);
            }
            return;
        };
        if next == Activity::Presenting {
            self.perform(Mode::Idle); // and then off to a corner
            return;
        }
        if self.focusing() {
            return;
        }
        if self.remarked.get(&next).is_none_or(|&t| now - t > 3600.0) {
            self.remarked.insert(next, now);
            self.say(self.nature().remarks(next), false);
        }
        self.perform_habit(match next {
            Activity::Watching => Habit::Popcorn,
            Activity::Working => Habit::Study,
            _ => Habit::Listen,
        });
    }
    /// She studies for ten minutes at a time while you work, and then does as she likes for three.
    pub fn pace(&mut self, dt: f32) {
        if self.doing != Some(Activity::Working) || self.focusing() {
            return;
        }
        if self.resting > 0.0 {
            self.resting -= dt;
        } else if self.mode == Mode::Habit && self.habit.desk() {
            self.studied += dt;
            if self.studied > 600.0 {
                self.studied = 0.0;
                self.resting = 180.0;
                self.perform(Mode::Idle);
            }
        }
    }
    /// Twenty minutes of scrolling and she turns her back until you stop, or for a minute.
    pub fn mind(&mut self, f: Feed) {
        self.scroll.see(&f, (self.now)());
        if self.scolding && !f.on {
            self.scolding = false;
            if self.mode == Mode::Sulk {
                self.perform(Mode::Idle);
                self.cheer();
                self.say(self.nature().scold().thanks, false);
            }
        }
        if !self.scroll.enough()
            || !f.on
            || self.hushed()
            || self.posing
            || matches!(
                self.mode,
                Mode::Held | Mode::Fall | Mode::Leap | Mode::Hang | Mode::Routine
            )
        {
            return;
        }
        self.scroll.again();
        self.scolding = true;
        self.perform(Mode::Sulk);
        self.say(self.nature().scold().enough, false);
    }

    // MARK: Windows to climb

    /// How far above her feet she rests when seated.
    pub fn rest(&self) -> f32 {
        self.stage.being.hang() * self.height
    }
    pub fn aloft(&self) -> bool {
        matches!(self.mode, Mode::Leap | Mode::Hang | Mode::Ledge)
    }
    /// The edges there are, looking again at window `id` in particular.
    pub fn ledges(&mut self, id: Option<u64>) -> Vec<Ledge> {
        let Some(panes) = self.panes.as_mut().map(|f| f(id)) else {
            return Vec::new();
        };
        Ledge::all(&panes, self.area, 0.17 * self.height, self.ledge_buttons)
    }
    /// Room over an edge to sit there, and to be worth pulling herself up for a look.
    fn room_over(&self, y: f32) -> bool {
        self.area.max_y() - y >= self.stage.being.headroom() * self.height
    }
    /// Room to sit there, rather than only to hang from it.
    pub fn fits(&self, l: &Ledge) -> bool {
        self.room_over(l.y)
    }
    /// Off to a window, if one is worth it. Windows with room to sit come first.
    pub fn climb(&mut self) -> bool {
        if !self.free() || self.hushed() || self.aloft() {
            return false;
        }
        let (h, floor) = (self.height, self.area.min_y());
        let mut near = self.ledges(None);
        near.retain(|l| l.y - floor > if self.fits(l) { 0.6 } else { 1.3 } * h);
        if near.iter().any(|l| self.fits(l)) {
            near.retain(|l| self.fits(l));
        }
        let Some(l) = self.dice.pick(&near) else {
            return false;
        };
        let away = |x: f32| (x - self.feet.x).abs();
        let spot = l
            .spans
            .iter()
            .map(|&(a, b)| kept(self.feet.x + self.dice.between(-0.8, 0.8) * h, a, b))
            .min_by(|&a, &b| away(a).total_cmp(&away(b)));
        let Some(x) = spot else { return false };
        let grip = Grip {
            id: l.id,
            x: x - l.left,
            y: l.y,
        };
        self.walk(x);
        self.grip = Some(grip);
        true
    }
    /// Stay with the window she holds on to, wherever it has gone. False when it is closed, hidden or covered.
    pub fn follow(&mut self) -> bool {
        let Some(g) = self.grip else { return false };
        let Some(l) = self.ledges(Some(g.id)).into_iter().find(|l| l.id == g.id) else {
            return false;
        };
        let x = l.left + g.x;
        if !(l.holds(x) || matches!(self.mode, Mode::Hang | Mode::Leap)) {
            return false;
        }
        self.grip = Some(Grip { y: l.y, ..g });
        self.feet.x = x;
        self.mode != Mode::Ledge || self.fits(&l)
    }
    /// Where she holds on now, once she has followed it.
    fn followed(&mut self) -> Option<Grip> {
        if self.follow() { self.grip } else { None }
    }
    /// A window edge she was dropped on, on the way down from `old` to `new`.
    pub fn caught(&mut self, old: f32, new: f32) -> Option<Ledge> {
        let x = self.feet.x;
        self.ledges(None)
            .into_iter()
            .filter(|l| self.fits(l) && l.holds(x) && old >= l.y - 1.0 && new <= l.y)
            .max_by(|a, b| a.y.total_cmp(&b.y))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1400.0,
        h: 900.0,
    };

    /// Someone standing in the middle of the floor, the pointer off to the side, and all that was said.
    struct Try {
        m: Mascot,
        mouse: Vec2,
        said: Rc<RefCell<Vec<String>>>,
        today: Rc<Cell<f64>>,
    }
    impl Try {
        fn new(look: Look) -> Self {
            let mut m = Mascot::new(SceneStage::new(look.style()));
            m.seed(7);
            let said = Rc::new(RefCell::new(Vec::new()));
            let today = Rc::new(Cell::new(1_800_000_000.0));
            let (to, now) = (said.clone(), today.clone());
            m.on_say = Box::new(move |s| to.borrow_mut().push(s.to_string()));
            m.now = Box::new(move || now.get());
            m.place(Vec2::new(700.0, 0.0), false);
            let mut t = Self {
                m,
                mouse: Vec2::new(1000.0, 60.0),
                said,
                today,
            };
            t.run(0.2);
            t
        }
        fn run(&mut self, seconds: f32) {
            for _ in 0..(seconds * 60.0) as usize {
                self.m.tick(1.0 / 60.0, self.mouse, AREA);
            }
        }
        /// The same in big steps, for going through a lot of movements.
        fn skim(&mut self, seconds: f32) {
            for _ in 0..(seconds * 20.0) as usize {
                self.m.tick(0.05, self.mouse, AREA);
            }
        }
        fn until(&mut self, m: Mode, seconds: f32) -> bool {
            for _ in 0..(seconds * 20.0) as usize {
                if self.m.mode == m {
                    return true;
                }
                self.run(0.05);
            }
            self.m.mode == m
        }
        fn head(&self) -> Vec2 {
            self.m.feet + Vec2::new(0.0, (self.m.brow() - self.m.sunk()) * self.m.height)
        }
        fn sound(&self) -> bool {
            self.m
                .stage
                .being
                .graph()
                .nodes
                .iter()
                .all(|n| n.position.is_finite() && n.orientation.is_finite())
        }
    }

    #[test]
    fn falls_lands_and_walks() {
        let mut t = Try::new(Look::Original);
        t.m.place(Vec2::new(700.0, 400.0), true);
        t.run(0.15);
        assert_eq!(t.m.mode, Mode::Fall);
        assert!(t.m.shadow_opacity < 0.5);
        t.run(1.0);
        assert!(t.m.mode == Mode::Idle && t.m.feet.y == 0.0 && t.m.shadow_opacity == 1.0);
        t.m.walk(900.0);
        t.run(0.9);
        assert!(t.m.mode == Mode::Walk && t.m.feet.x > 740.0 && t.m.pose.yaw > 1.0);
        t.run(3.0);
        assert!((t.m.feet.x - 900.0).abs() < 1.0);
    }

    #[test]
    fn sits_on_the_floor_and_on_the_chair() {
        let mut t = Try::new(Look::Original);
        let tall = t.m.tall();
        t.m.ask(Mode::Sit);
        t.run(2.0);
        assert!(t.m.mode == Mode::Sit && t.m.sunk() > 0.29 * tall && t.m.stage.chair.hidden());
        t.m.ask(Mode::Chair);
        t.run(3.5);
        assert!(t.m.mode == Mode::Chair && (t.m.sunk() - 0.227 * tall).abs() < 0.01);
        assert!(!t.m.stage.chair.hidden() && t.sound());
        t.m.ask(Mode::Chair);
        t.run(1.5);
        assert!(t.m.mode != Mode::Chair && t.m.stage.chair.hidden());
    }

    #[test]
    fn can_be_patted_poked_and_carried() {
        let mut t = Try::new(Look::Original);
        assert!(t.m.over(t.head()) && !t.m.over(t.mouse));
        let r = t.m.hit_rect();
        assert!(r.contains(t.head().x, t.head().y));
        for i in 0..40 {
            t.mouse = t.head() + Vec2::new(if i % 8 < 4 { -22.0 } else { 22.0 }, 0.0);
            t.run(0.04);
        }
        assert!(t.m.pats > 0 && t.m.face.happy);
        t.run(2.2);
        t.m.perform(Mode::Idle);
        t.mouse = t.head();
        t.m.press(t.mouse);
        t.m.release();
        assert_eq!(t.m.mode, Mode::Fall, "a poke makes her jump");
        t.run(1.0);
        t.m.perform(Mode::Idle);
        t.m.press(t.head());
        t.mouse = t.head() + Vec2::new(60.0, 200.0);
        t.m.drag(t.mouse);
        t.run(0.6);
        assert!(t.m.mode == Mode::Held && t.m.feet.y > 60.0);
        t.m.release();
        t.run(1.5);
        assert!(t.m.mode != Mode::Held && t.m.feet.y == 0.0);
    }

    #[test]
    fn keeps_time() {
        let mut t = Try::new(Look::Original);
        let rings = Rc::new(Cell::new(0));
        let r = rings.clone();
        t.m.on_ring = Box::new(move || r.set(r.get() + 1));
        t.m.chatty = false;
        t.m.count(300.0);
        t.run(1.0);
        assert!(t.m.mode == Mode::Habit && t.m.habit == Habit::Clock);
        assert_eq!(t.said.borrow().len(), 1, "answers with speech bubbles off");
        assert_eq!(t.m.stage.props.dial, Some(1.0));
        t.today.set(t.today.get() + 295.0);
        assert!(t.m.last_moments());
        t.today.set(t.today.get() + 10.0);
        t.run(0.1);
        assert!(rings.get() == 1 && t.m.countdown.is_none() && t.m.mode == Mode::Wave);
        t.m.focus();
        t.run(4.0);
        assert!(t.m.focusing() && t.m.mode == Mode::Habit && t.m.habit.desk() && t.m.seated);
        t.today.set(t.today.get() + Countdown::FOCUS + 1.0);
        t.run(0.1);
        assert!(rings.get() == 2 && t.m.mode == Mode::Stretch);
        t.m.stop_counting();
        assert!(t.m.countdown.is_none());
    }

    #[test]
    fn tells_the_time() {
        let mut t = Try::new(Look::Original);
        t.m.now = Box::new(|| 13.0 * 3600.0 + 5.0 * 60.0);
        assert_eq!(t.m.wall_clock(), "1:05 PM");
        t.m.utc_offset = Box::new(|| -13 * 3600);
        assert_eq!(t.m.wall_clock(), "12:05 AM");
        t.m.clock_24h = true;
        assert_eq!(t.m.wall_clock(), "0:05");
    }

    #[test]
    fn climbs_a_window_and_falls_off_when_it_closes() {
        let mut t = Try::new(Look::Original);
        let wide = Pane {
            id: 1,
            frame: Rect::new(100.0, 100.0, 1200.0, 420.0),
        };
        let house = Rc::new(RefCell::new(vec![wide]));
        let seen = house.clone();
        t.m.set_panes(Some(Box::new(move |_| seen.borrow().clone())));
        assert!(t.m.climb());
        assert!(t.until(Mode::Hang, 20.0));
        t.run(0.8);
        let hands = t.m.feet.y + t.m.stage.being.holds_at(0.0) * t.m.height;
        assert!((hands - 520.0).abs() < 25.0, "her hands are on its edge");
        assert!(t.until(Mode::Ledge, 10.0));
        t.run(2.5);
        assert!(t.m.mode == Mode::Ledge && t.m.seated && t.m.stage.chair.hidden());
        assert!((t.m.feet.y + t.m.rest() - 520.0).abs() < 2.0);
        let before = t.m.feet;
        house.borrow_mut()[0].frame = wide.frame.offset(60.0, -50.0);
        t.run(0.2);
        assert!((t.m.feet - before - Vec2::new(60.0, -50.0)).length() < 2.5);
        house.borrow_mut().clear();
        t.run(0.1);
        assert_eq!(t.m.mode, Mode::Fall);
        t.run(1.5);
        assert_eq!(t.m.feet.y, 0.0);
    }

    #[test]
    fn does_what_was_asked_up_there_once_down() {
        let mut t = Try::new(Look::Blazer);
        let wide = Pane {
            id: 1,
            frame: Rect::new(100.0, 100.0, 1200.0, 420.0),
        };
        t.m.set_panes(Some(Box::new(move |_| vec![wide])));
        t.m.feet.y = 500.0;
        t.m.enter(Mode::Held);
        t.m.pressed = Some(t.m.feet);
        t.m.release();
        assert_eq!(t.m.mode, Mode::Ledge, "sits where you drop her");
        t.run(1.0);
        t.m.ask(Mode::Bow);
        assert_eq!(t.m.mode, Mode::Fall);
        assert!(t.until(Mode::Bow, 5.0) && t.m.feet.y == 0.0);
        t.m.enter(Mode::Idle);
        t.m.climb();
        assert!(t.until(Mode::Ledge, 25.0));
        t.m.set_panes(None);
        assert_eq!(t.m.mode, Mode::Fall);
    }

    #[test]
    fn goes_quiet_in_a_corner_while_you_present() {
        let mut t = Try::new(Look::Original);
        t.m.doing = Some(Activity::Presenting);
        t.m.perform(Mode::Idle);
        t.said.borrow_mut().clear();
        t.run(14.0);
        assert!(t.m.mode == Mode::Sit && t.said.borrow().is_empty());
        assert!(t.m.feet.x.min(AREA.w - t.m.feet.x) < 0.3 * t.m.height);
        t.m.set_sight(None);
        assert!(t.m.doing.is_none() && t.m.mode == Mode::Idle);
    }

    #[test]
    fn everyone_can_do_everything() {
        let modes = [
            Mode::Idle,
            Mode::Wave,
            Mode::Stretch,
            Mode::Spin,
            Mode::Sulk,
            Mode::Sit,
            Mode::Chair,
            Mode::Yawn,
            Mode::Dance,
            Mode::Bow,
            Mode::Think,
            Mode::Hips,
            Mode::Behind,
            Mode::Own,
        ];
        for look in Look::ALL {
            let mut t = Try::new(look);
            let who = look.gender();
            for m in modes.into_iter().filter(|&m| who.does(m)) {
                t.m.perform(Mode::Idle);
                t.m.perform(m);
                t.skim(0.9);
                assert!(t.sound(), "{look:?} {m:?}");
            }
            for h in t.m.habits() {
                assert!(h.suits(who));
                t.m.perform_habit(h);
                t.skim(0.5);
                assert!(t.sound(), "{look:?} {h:?}");
            }
        }
    }

    #[test]
    fn stands_in_character() {
        for look in Look::PEOPLE {
            let mut t = Try::new(look);
            t.m.set_posing(true);
            t.run(1.0);
            let out = t.m.pose.arm_out;
            let fine = match look {
                Look::Mira => out[0] < 0.0 && out[1] > 0.5,
                Look::Rei => out.min_element() > 0.2,
                Look::Kaelen => out[0] > 0.2 && out[1] < 0.0,
                Look::Zephyr => out.min_element() > 0.0 && out.max_element() < 0.15,
                _ => out.max_element() < 0.0,
            };
            assert!(fine, "{look:?} {out}");
        }
    }

    #[test]
    fn asks_for_an_even_share_of_the_screens_rate() {
        let mut t = Try::new(Look::Bram);
        t.m.perform(Mode::Idle);
        assert_eq!(t.m.rate(144), 30);
        t.m.perform(Mode::Dance);
        assert_eq!([60, 120, 144, 240].map(|hz| t.m.rate(hz)), [60, 40, 48, 48]);
    }
}
