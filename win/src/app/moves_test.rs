use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use glam::{Vec2, Vec3};
use rune::render::Gpu;

use crate::app::overlay::OverlayState;
use crate::core::activity::{Activity, AppKind, Attention, Sight};
use crate::core::body::Body;
use crate::core::bram::{STUMP, UNDER};
use crate::core::chair::TOP as CHAIR_TOP;
use crate::core::company::{Countdown, CountdownKind, Memory, Senses};
use crate::core::creature::{world_orientation, world_point};
use crate::core::habits::{DESK_TOP, Habit};
use crate::core::ledges::{Ledge, Pane, Rect};
use crate::core::mascot::Mascot;
use crate::core::motion::Dance;
use crate::core::pose::Mode;
use crate::core::prefs::Preferences;
use crate::core::scrolling::{Feed, Scroll};
use crate::core::skin::Stance;
use crate::core::stage::SceneStage;
use crate::core::style::{
    Bottom, ClothColour, Closet, EyeShape, Fringe, Gender, Hair, HairColour, Headwear, Height,
    Legwear, Look, Mouth, Pattern, Shoes, Tied, Top,
};
use crate::render::stage::GpuStage;

const FLOOR: Rect = Rect::new(-30000.0, -30000.0, 1400.0, 900.0);

struct Harness {
    m: Mascot,
    overlay: Rc<RefCell<OverlayState>>,
    gpu: Gpu,
    gpu_stage: GpuStage,
    mouse: Vec2,
    shots: Vec<(String, Vec<u8>)>,
    failures: usize,
    shot_w: u32,
    shot_h: u32,
}

impl Harness {
    fn new(look: Look) -> Self {
        rune::gpu::register_wgsl_compiler();
        let gpu = Gpu::new(Gpu::instance(), None);
        let mut stage = SceneStage::new(look.style());
        let (shot_w, shot_h) = (520u32, 430u32);
        let height = 280.0f32;
        let win_h = height * 1.2 + 90.0;
        stage.frame(0.08, win_h / height);
        let gpu_stage = GpuStage::new(&gpu.device, &gpu.queue, &mut stage, shot_w, shot_h);
        let overlay = Rc::new(RefCell::new(OverlayState::new()));
        let mut m = Mascot::new(stage);
        m.height = height;
        let ov_say = overlay.clone();
        m.on_say = Box::new(move |line| ov_say.borrow_mut().say(line));
        let ov_pat = overlay.clone();
        m.on_pat = Box::new(move || ov_pat.borrow_mut().stars(Vec2::new(260.0, 300.0)));
        Self {
            m,
            overlay,
            gpu,
            gpu_stage,
            mouse: Vec2::new(-29900.0, -29200.0),
            shots: Vec::new(),
            failures: 0,
            shot_w,
            shot_h,
        }
    }

    fn need(&mut self, ok: bool, what: &str) {
        println!("{}{what}", if ok { "ok:    " } else { "FAIL:  " });
        if !ok {
            self.failures += 1;
        }
    }

    fn panel_size(&self) -> Vec2 {
        Vec2::new((self.m.height * 1.9).max(300.0), self.m.height * 1.2 + 90.0)
    }

    fn run(&mut self, seconds: f32) {
        let steps = (seconds * 60.0) as usize;
        for _ in 0..steps {
            self.step(1.0 / 60.0);
        }
    }

    fn run_with(&mut self, seconds: f32, dt: f32, clock: &Rc<Cell<f64>>) {
        let steps = (seconds / dt) as usize;
        for _ in 0..steps {
            clock.set(clock.get() + dt as f64);
            self.run(dt);
        }
    }

    fn step(&mut self, dt: f32) {
        let p = self.mouse;
        let ps = self.panel_size();
        self.m.tick(dt, p, FLOOR);
        let floor_gap = self.m.height * 0.08;
        let head_top = Vec2::new(ps.x * 0.5, floor_gap + self.m.height * (self.m.crown() - self.m.sunk()));
        let origin_x = (self.m.feet.x - ps.x * 0.5).round();
        let vis = (FLOOR.min_x() - origin_x, FLOOR.max_x() - origin_x);
        let mut ov = self.overlay.borrow_mut();
        ov.place(head_top, vis, ps.x);
        let now = (self.m.now)();
        let cd_words = self.m.countdown.as_ref().map(|c| Countdown::words(c.left(now)));
        let cd_kind = self.m.countdown.as_ref().map(|c| c.kind);
        let gap = self.m.height * if self.m.stage.being.is_companion() { 0.25 } else { 0.15 };
        ov.count(cd_words, cd_kind, Vec2::new(head_top.x, head_top.y - self.m.height * 0.10), gap, vis, ps.x);
        ov.music(matches!(self.m.mode, Mode::Dance | Mode::Routine), head_top, self.m.height * 0.26, dt);
        ov.snoring(self.m.mode == Mode::Sleep, Vec2::new(head_top.x + self.m.height * 0.12, head_top.y - 6.0), dt);
        let puff_y = head_top.y - self.m.height * if self.m.stage.being.is_companion() { 0.36 } else { 0.17 };
        ov.puff(self.m.sighing(), Vec2::new(head_top.x - self.m.height * 0.11, puff_y));
        ov.tick(dt);
    }

    fn click(&mut self) {
        let p = self.mouse;
        self.m.press(p);
        self.m.release();
    }

    fn snap(&mut self, name: &str) {
        let rgba = self.gpu_stage.capture_rgba(&self.gpu.device, &self.gpu.queue, &mut self.m.stage);
        self.shots.push((name.to_string(), rgba));
    }

    fn panel_ignores_mouse(&self) -> bool {
        !(self.m.mode == Mode::Held || self.m.over(self.mouse))
    }

    fn until(&mut self, mode: Mode, most: usize) {
        for _ in 0..most {
            if self.m.mode == mode {
                return;
            }
            self.run(0.05);
        }
    }

    fn save_sheet(&self, out: &Path) {
        let cols = 6usize;
        let cw = 347usize;
        let ch = 310usize;
        let img_h = 287usize;
        let rows = (self.shots.len().max(1)).div_ceil(cols);
        let w = cols * cw;
        let h = rows * ch;
        let mut buf = vec![0u8; w * h * 4];
        for px in buf.chunks_exact_mut(4) {
            px.copy_from_slice(&[140, 173, 191, 255]);
        }
        for (i, (label, shot)) in self.shots.iter().enumerate() {
            let ox = (i % cols) * cw;
            let oy = (i / cols) * ch;
            // Bilinear/nearest blit from shot_w x shot_h to cw x img_h below label band.
            for dy in 0..img_h {
                let sy = (dy * self.shot_h as usize) / img_h;
                for dx in 0..cw {
                    let sx = (dx * self.shot_w as usize) / cw;
                    let si = (sy * self.shot_w as usize + sx) * 4;
                    let di = ((oy + (ch - img_h) + dy) * w + (ox + dx)) * 4;
                    let a = shot[si + 3] as f32 / 255.0;
                    if a > 0.001 {
                        for k in 0..3 {
                            buf[di + k] = (shot[si + k] as f32 * a + buf[di + k] as f32 * (1.0 - a))
                                .clamp(0.0, 255.0) as u8;
                        }
                        buf[di + 3] = 255;
                    }
                }
            }
            draw_text(&mut buf, w, h, ox + 6, oy + 5, label);
        }
        GpuStage::save_png(out, w as u32, h as u32, &buf).expect("save moves contact sheet");
    }
}

fn glyph(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        _ => [0; 7],
    }
}

fn draw_text(buf: &mut [u8], w: usize, h: usize, x0: usize, y0: usize, s: &str) {
    let scale = 2usize;
    let mut cx = x0;
    for ch in s.chars() {
        let g = glyph(ch);
        for (ry, row) in g.iter().enumerate() {
            for rx in 0..5usize {
                if (row >> (4 - rx)) & 1 != 0 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let x = cx + rx * scale + sx;
                            let y = y0 + ry * scale + sy;
                            if x < w && y < h {
                                let i = (y * w + x) * 4;
                                buf[i] = 24;
                                buf[i + 1] = 22;
                                buf[i + 2] = 28;
                                buf[i + 3] = 255;
                            }
                        }
                    }
                }
            }
        }
        cx += 6 * scale;
        if cx + 12 >= w {
            break;
        }
    }
}

fn body_stats(b: &Body) -> (usize, bool) {
    let mut points = 0usize;
    let mut sound = true;
    for part in &b.draw_parts {
        points += part.mesh.points.len();
        if !part.mesh.points.iter().all(|p| p.is_finite()) {
            sound = false;
        }
    }
    (points, sound)
}

fn test_companion(t: &mut Harness, look: Look) {
    let beside = |t: &mut Harness| {
        t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    };
    let paw_pos = |t: &Harness, name: &str| -> Vec3 {
        let c = t.m.stage.companion().unwrap();
        let node = c.base.joints[name];
        world_point(&c.base.graph, node, Vec3::ZERO)
    };
    let level = |t: &Harness, name: &str| -> f32 { paw_pos(t, name).y };
    let sound = |t: &Harness| -> bool {
        let c = t.m.stage.companion().unwrap();
        c.base.joints.values().all(|&j| {
            let p = world_point(&c.base.graph, j, Vec3::ZERO);
            p.is_finite() && p.length() < 3.0
        })
    };
    let stump_hidden = |t: &Harness| -> bool {
        let c = t.m.stage.companion().unwrap();
        let node = c.base.held["stump"].node;
        c.base.graph.is_hidden(node)
    };

    t.m.place(Vec2::new(-29300.0, -29600.0), true);
    t.run(0.15);
    t.need(t.m.mode == Mode::Fall, "drops in from above");
    t.snap("fall");
    t.run(1.2);
    t.need(t.m.mode == Mode::Idle && t.m.feet.y == FLOOR.min_y(), "lands on the floor");

    t.mouse = Vec2::new(t.m.feet.x + 500.0, t.m.feet.y + 500.0);
    t.run(1.0);
    let right = {
        let c = t.m.stage.companion().unwrap();
        world_orientation(&c.base.graph, c.base.joints["head"]).mul_vec3(Vec3::Z).x
    };
    t.snap("look right");
    t.mouse = Vec2::new(t.m.feet.x - 500.0, t.m.feet.y + 100.0);
    t.run(1.0);
    let left = {
        let c = t.m.stage.companion().unwrap();
        world_orientation(&c.base.graph, c.base.joints["head"]).mul_vec3(Vec3::Z).x
    };
    t.need(right > 0.25 && left < -0.25, "looks where the pointer goes");
    t.need(t.panel_ignores_mouse(), "clicks beside him pass through");
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 100.0);
    t.run(0.1);
    t.need(!t.panel_ignores_mouse(), "clicks on him reach him");

    let start = t.m.feet.x;
    beside(t);
    t.m.walk(start + 160.0);
    let mut sway = Vec::new();
    let mut paces = Vec::new();
    for _ in 0..30 {
        t.run(0.05);
        let c = t.m.stage.companion().unwrap();
        sway.push(c.base.graph.nodes[c.base.whole].orientation.mul_vec3(Vec3::Y).x);
        paces.push(level(t, "legL") - level(t, "legR"));
    }
    t.snap("walk");
    let sway_span = sway.iter().cloned().fold(f32::NEG_INFINITY, f32::max)
        - sway.iter().cloned().fold(f32::INFINITY, f32::min);
    let p_max = paces.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let p_min = paces.iter().cloned().fold(f32::INFINITY, f32::min);
    t.need(
        t.m.feet.x > start + 40.0 && sway_span > 0.05 && p_max > 0.01 && p_min < -0.01,
        "waddles, lifting one foot and then the other",
    );
    t.until(Mode::Idle, 400);
    t.need((t.m.feet.x - start - 160.0).abs() < 1.0, "arrives where he was going");
    t.m.set_posing(true);
    t.run(1.0);
    t.m.set_posing(false);

    // Floor and stump.
    beside(t);
    t.m.ask(Mode::Sit);
    t.run(2.5);
    t.need(t.m.mode == Mode::Sit && t.m.sunk() > 0.04 && stump_hidden(t), "sits on the floor");
    t.snap("sit");
    t.need(
        t.m.over_head(Vec2::new(t.m.feet.x, t.m.feet.y + (t.m.brow() - t.m.sunk()) * 280.0)),
        "clicks follow his head down",
    );
    t.m.ask(Mode::Yawn);
    t.run(1.6);
    let mouth_shown = {
        let c = t.m.stage.companion().unwrap();
        !c.base.graph.is_hidden(c.base.joints["mouth"])
    };
    t.need(t.m.face.mouth > 1.0 && mouth_shown && t.m.seated, "yawns without getting up");
    t.snap("yawn");
    t.run(2.2);
    t.m.ask(Mode::Chair);
    t.run(4.5);
    t.need(
        t.m.mode == Mode::Chair && !stump_hidden(t) && t.m.stage.chair.hidden(),
        "gets up on his stump, with no chair about",
    );
    t.snap("stump");
    let head_y = level(t, "head");
    let csize = t.m.stage.companion().unwrap().size();
    t.need(
        (head_y - (0.50 + STUMP - UNDER) * csize).abs() < 0.02 && t.m.sunk() < 0.0,
        "which lifts him",
    );
    t.m.ask(Mode::Chair);
    t.run(1.5);
    t.need(
        t.m.mode != Mode::Chair && stump_hidden(t) && level(t, "head") < head_y - 0.03,
        "gets off it again",
    );
    t.m.ask(Mode::Chair);
    t.run(2.5);
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + (t.m.brow() - t.m.sunk()) * 280.0);
    t.m.press(t.mouse);
    t.mouse.y += 40.0;
    t.m.drag(t.mouse);
    t.run(0.6);
    t.need(t.m.mode == Mode::Held && stump_hidden(t), "the stump goes when he is picked up");
    t.snap("held");
    t.m.release();
    t.run(1.5);
    t.need(t.m.feet.y == FLOOR.min_y(), "and he lands again");

    // Movements and habits.
    beside(t);
    t.m.perform(Mode::Idle);
    t.run(1.0);
    let low = level(t, "pawL").max(level(t, "pawR"));
    t.m.ask(Mode::Wave);
    t.run(1.0);
    t.need(level(t, "pawL") > low + 0.2, "waves a paw");
    t.snap("wave");
    t.run(2.0);
    t.m.ask(Mode::Stretch);
    t.run(1.4);
    t.need(level(t, "pawL") > low + 0.2 && level(t, "pawR") > low + 0.2, "stretches both up");
    t.snap("stretch");
    t.run(3.0);
    for (p, name) in [(Mode::Bow, "bow"), (Mode::Own, "hug"), (Mode::Spin, "spin")] {
        t.m.perform(Mode::Idle);
        t.run(0.6);
        t.m.ask(p);
        t.run(if p == Mode::Own { 3.4 } else { 1.0 });
        t.snap(name);
        let there = t.m.mode == p && sound(t);
        t.run(6.0);
        t.need(there && t.m.mode != p, &format!("finishes: {name}"));
    }
    t.m.perform(Mode::Idle);
    t.run(0.5);
    t.m.ask(Mode::Own);
    t.run(1.3);
    let wide = paw_pos(t, "pawL").distance(paw_pos(t, "pawR"));
    t.run(2.1);
    let close = paw_pos(t, "pawL").distance(paw_pos(t, "pawR"));
    t.need(wide > 0.5 && close < 0.2, "opens his arms, then hugs");
    t.run(3.0);
    t.need(
        !Gender::Companion.does(Mode::Hips) && !Gender::Companion.does(Mode::Think) && Gender::Female.does(Mode::Hips),
        "is not asked for poses that need hands",
    );

    let all: Vec<Habit> = Habit::ALL.into_iter().filter(|h| h.suits(Gender::Companion)).collect();
    let expected: HashSet<Habit> = all.iter().copied().filter(|&h| h != Habit::Listen && h != Habit::Popcorn).collect();
    let got: HashSet<Habit> = t.m.habits().into_iter().collect();
    t.need(got == expected && !all.contains(&Habit::Twirl) && !all.contains(&Habit::Phone), "has habits of his own");
    for h in all {
        t.m.perform(Mode::Idle);
        t.run(if h.seated() { 0.3 } else { 0.8 });
        beside(t);
        t.m.ask_habit(h);
        for _ in 0..60 {
            if t.m.mode == Mode::Habit {
                break;
            }
            t.run(0.1);
        }
        let there = t.m.mode == Mode::Habit && t.m.habit == h && t.m.seated == h.seated();
        t.run(2.4);
        t.snap(h.label(Gender::Companion));
        t.need(there && t.m.mode == Mode::Habit && sound(t), &format!("habit: {}", h.label(Gender::Companion)));
        let expect_hold = usize::from(matches!(h, Habit::Study | Habit::Popcorn | Habit::Acorn | Habit::Water));
        let expect_props = usize::from(h == Habit::Clock);
        let holding = t.m.stage.companion().unwrap().holding();
        let showing = t.m.stage.props.showing();
        t.need(holding == expect_hold && showing == expect_props, &format!("holds only what he needs: {}", h.label(Gender::Companion)));
        t.need(stump_hidden(t) != h.seated(), &format!("on his stump only for quiet things: {}", h.label(Gender::Companion)));
        t.run(h.length());
        t.need(t.m.mode != Mode::Habit || t.m.habit != h, &format!("finishes: {}", h.label(Gender::Companion)));
    }
    t.m.perform(Mode::Idle);
    t.run(1.5);
    t.need(
        t.m.stage.companion().unwrap().holding() == 0 && t.m.stage.props.showing() == 0,
        "puts everything away",
    );
    let dance_stage = t.m.feet;
    t.m.borrow = Box::new(|_| None);
    t.m.ask(Mode::Dance);
    t.run(3.0);
    t.need(t.m.mode == Mode::Dance && sound(t), "dances his own dance");
    t.snap("dance 1");
    t.run(2.4);
    t.snap("dance 2");
    t.run(6.0);
    t.need(t.m.mode != Mode::Dance && t.m.feet == dance_stage, "and finishes it where he started");

    // Keeping you company.
    let today = Rc::new(Cell::new(1_800_000_000.0f64));
    let rings = Rc::new(Cell::new(0u32));
    {
        let td = today.clone();
        t.m.now = Box::new(move || td.get());
        let rg = rings.clone();
        t.m.on_ring = Box::new(move || rg.set(rg.get() + 1));
    }
    t.m.count(300.0);
    t.run(2.5);
    let line = t.overlay.borrow().line.clone();
    let tm = t.overlay.borrow().time.clone();
    t.need(
        t.m.habit == Habit::Clock && t.m.mode == Mode::Habit && tm.as_deref() == Some("5:00") && look.notes().timer.contains(&line.as_str()),
        "holds up the clock for a timer",
    );
    t.snap("Timer");
    today.set(today.get() + 301.0);
    t.run(0.1);
    t.need(rings.get() == 1 && t.m.mode == Mode::Wave, "waves when time is up");
    t.run(4.0);
    t.m.focus();
    t.run(5.0);
    t.need(t.m.habit == Habit::Study && t.m.mode == Mode::Habit && t.m.seated, "reads while you focus");
    let mut reading = true;
    for _ in 0..90 {
        t.run(1.0);
        if t.m.mode != Mode::Habit || t.m.habit != Habit::Study {
            reading = false;
        }
    }
    t.need(reading, "for as long as you do");
    t.m.stop_counting();
    t.run(2.5);
    t.need(t.m.stage.companion().unwrap().holding() == 0, "and puts the book away");

    let scene = Rc::new(RefCell::new(Sight { sounding: HashSet::from([AppKind::Music]), ..Default::default() }));
    let sc = scene.clone();
    t.m.set_sight(Some(Box::new(move || sc.borrow().clone())));
    t.m.perform(Mode::Idle);
    t.run_with(32.0, 0.25, &today);
    t.need(t.m.listening && t.m.doing == Some(Activity::Music), "hears your music");
    *scene.borrow_mut() = Sight {
        front: AppKind::Browser,
        sounding: HashSet::from([AppKind::Browser]),
        awake: HashSet::from([AppKind::Browser]),
        ..Default::default()
    };
    t.run_with(60.0, 0.25, &today);
    t.need(
        t.m.habit == Habit::Popcorn && t.m.mode == Mode::Habit && t.m.stage.companion().unwrap().holding() == 1,
        "brings honey to a film",
    );
    t.overlay.borrow_mut().say("");
    *scene.borrow_mut() = Sight {
        front: AppKind::Slides,
        awake: HashSet::from([AppKind::Slides]),
        ..Default::default()
    };
    t.run_with(40.0, 0.25, &today);
    t.need(
        t.m.mode == Mode::Sit
            && (t.m.feet.x - FLOOR.min_x()).min(FLOOR.max_x() - t.m.feet.x) < 0.3 * 280.0
            && t.overlay.borrow().line.is_empty(),
        "sits quietly in a corner while you present",
    );
    t.m.set_sight(None);
    t.run(2.0);

    let social = Rc::new(Cell::new(true));
    let soc = social.clone();
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.m.set_feed(Some(Box::new(move || Feed { on: soc.get(), away: 0.0 })));
    for _ in 0..1300 {
        if t.m.scolding {
            break;
        }
        today.set(today.get() + 1.0);
        t.run(0.25);
        if t.m.mode == Mode::Habit {
            t.m.perform(Mode::Idle);
        }
    }
    t.run(1.0);
    let back_z = {
        let c = t.m.stage.companion().unwrap();
        c.base.graph.nodes[c.base.whole].orientation.mul_vec3(Vec3::Z).z
    };
    t.need(t.m.mode == Mode::Sulk && back_z < -0.8, "turns his mossy back after too much scrolling");
    t.snap("sulk");
    social.set(false);
    t.run(5.5);
    t.need(t.m.mode != Mode::Sulk, "and forgives you");
    t.m.set_feed(None);
    t.run(2.0);

    // Windows to climb.
    let wide = Pane { id: 1, frame: Rect::new(FLOOR.min_x() + 100.0, FLOOR.min_y() + 100.0, 1200.0, 420.0) };
    let house = Rc::new(RefCell::new(vec![wide]));
    let hs = house.clone();
    t.m.perform(Mode::Idle);
    t.run(1.5);
    beside(t);
    t.m.set_panes(Some(Box::new(move |_| hs.borrow().clone())));
    let climbed = t.m.climb();
    t.need(climbed, "finds a window");
    t.until(Mode::Hang, 400);
    t.need(t.m.mode == Mode::Hang, "jumps up and hangs from it");
    t.run(0.8);
    t.need((level(t, "pawL") * 280.0 + t.m.feet.y - wide.frame.max_y()).abs() < 25.0, "his paws are on its edge");
    t.snap("Hang");
    t.until(Mode::Ledge, 400);
    t.run(2.5);
    t.need(
        t.m.mode == Mode::Ledge && stump_hidden(t) && (t.m.feet.y + t.m.rest() - wide.frame.max_y()).abs() < 2.0,
        "sits down on the edge",
    );
    t.snap("Ledge");
    let mut kicks = Vec::new();
    let mut heights = Vec::new();
    for _ in 0..60 {
        t.run(0.05);
        let c = t.m.stage.companion().unwrap();
        let leg = c.base.graph.nodes[c.base.joints["legL"]].orientation.to_euler(glam::EulerRot::ZYX).2;
        kicks.push(leg);
        heights.push(level(t, "hips"));
    }
    let kick_span = kicks.iter().cloned().fold(f32::NEG_INFINITY, f32::max)
        - kicks.iter().cloned().fold(f32::INFINITY, f32::min);
    let h_span = heights.iter().cloned().fold(f32::NEG_INFINITY, f32::max)
        - heights.iter().cloned().fold(f32::INFINITY, f32::min);
    t.need(kick_span > 0.3 && h_span < 0.012, "swings his feet and nothing else");
    let was = t.m.feet;
    *house.borrow_mut() = vec![Pane { id: 1, frame: wide.frame.offset(60.0, -50.0) }];
    t.run(0.2);
    t.need((t.m.feet.x - was.x - 60.0).abs() < 1.0 && (t.m.feet.y - was.y + 50.0).abs() < 2.0, "rides along when it moves");
    t.m.ask(Mode::Bow);
    t.until(Mode::Bow, 100);
    t.need(t.m.mode == Mode::Bow && t.m.feet.y == FLOOR.min_y(), "comes down first when asked for something else");
    t.run(3.0);
    t.m.climb();
    t.until(Mode::Ledge, 400);
    t.run(1.0);
    house.borrow_mut().clear();
    t.run(0.1);
    t.need(t.m.mode == Mode::Fall, "falls when it is closed");
    t.run(1.5);
    t.m.set_panes(None);
    t.m.now = Box::new(crate::core::company::now_unix_secs);
    t.m.on_ring = Box::new(|| {});
    t.m.late = false;
    t.m.memory = Memory::default();

    // Touch & sleep.
    t.m.perform(Mode::Idle);
    t.run(1.0);
    let before = t.m.pats;
    for i in 0..40 {
        t.mouse = Vec2::new(t.m.feet.x + if i % 8 < 4 { -22.0 } else { 22.0 }, t.m.feet.y + t.m.brow() * 280.0);
        t.run(0.04);
    }
    let glad_shown = {
        let c = t.m.stage.companion().unwrap();
        !c.base.graph.is_hidden(c.base.joints["gladL"])
    };
    t.need(t.m.pats > before && t.m.face.happy && glad_shown, "rubbing his head is a pat");
    t.snap("pat");
    t.run(2.2);
    t.m.perform(Mode::Idle);
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 90.0);
    t.click();
    t.run(0.12);
    t.need(t.m.mode == Mode::Fall, "a click makes him jump");
    t.run(1.0);
    t.mouse = Vec2::new(-29900.0, -29200.0);
    let mut waited = 0usize;
    while t.m.mode != Mode::Sleep && waited < 420 {
        t.run(1.0);
        waited += 1;
    }
    t.need(
        t.m.mode == Mode::Sleep && t.m.seated && !t.m.on_chair && stump_hidden(t),
        "falls asleep on the floor when left alone",
    );
    t.run(2.0);
    t.snap("sleep");

    // Switching and dressing.
    t.m.perform(Mode::Idle);
    beside(t);
    t.run(1.0);
    let place = t.m.feet;
    let mut changed = true;
    for next in [Look::Original, Look::Bram, Look::Rei, Look::Bram] {
        t.m.become_look(next);
        t.run(1.5);
        if t.m.stage.style() != &next.style()
            || t.m.stage.being.is_companion() != (next == Look::Bram)
            || t.m.feet != place
        {
            changed = false;
        }
    }
    t.need(changed, "changes into people and back on the spot");
    t.m.become_look(Look::Original);
    t.run(1.0);
    t.m.ask_habit(Habit::Study);
    t.run(4.0);
    t.need(t.m.stage.props.showing() > 0, "a person at the desk");
    t.m.become_look(Look::Bram);
    t.run(0.05);
    t.need(t.m.stage.props.showing() == 0 && t.m.stage.chair.hidden(), "leaves no desk or chair behind for him");
    t.run(2.0);
    let mut s = look.style();
    let prev_gen = t.m.stage.generation;
    s.height = Height::Tall;
    t.m.wear(s.clone());
    t.need(t.m.stage.generation == prev_gen && t.m.stage.being.size() > 0.93, "grows without a new build");
    s.top_colour = ClothColour::Cream;
    s.skirt_colour = ClothColour::Pink;
    s.scarf = true;
    t.m.set_posing(true);
    t.m.wear(s.clone());
    t.run(0.5);
    t.need(t.m.stage.generation != prev_gen && t.m.stage.style() == &s, "wears other colours and a scarf");
    t.snap("colours");
    t.m.set_posing(false);
    t.m.wear(look.style());
    t.run(0.5);
}

pub fn run_moves_test(out: &Path, look: Look) -> i32 {
    let mut t = Harness::new(look);
    if look.gender() == Gender::Companion {
        test_companion(&mut t, look);
        t.save_sheet(out);
        println!("{}", if t.failures == 0 { "all passed".into() } else { format!("{} failed", t.failures) });
        return if t.failures == 0 { 0 } else { 1 };
    }

    t.m.place(Vec2::new(-29300.0, -29600.0), true);
    t.run(0.15);
    t.need(t.m.mode == Mode::Fall, "drops in from above");
    t.snap("fall");
    t.run(1.0);
    t.need(t.m.mode == Mode::Idle && t.m.feet.y == FLOOR.min_y(), "lands on the floor");
    t.mouse = Vec2::new(t.m.feet.x + 500.0, t.m.feet.y + 500.0);
    t.run(1.0);
    t.need(t.m.pose.head_yaw > 0.2 && t.m.pose.head_pitch < -0.1, "looks up at a pointer on the right");
    t.snap("look right");
    t.need(t.panel_ignores_mouse(), "clicks beside her pass through to other apps");
    t.mouse = Vec2::new(t.m.feet.x - 500.0, t.m.feet.y + 100.0);
    t.run(1.0);
    t.need(t.m.pose.head_yaw < -0.2, "looks left");
    t.snap("look left");
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 130.0);
    t.run(0.1);
    t.need(!t.panel_ignores_mouse(), "clicks on her reach her");

    let tall = look.style().height.scale();
    let start = t.m.feet.x;
    t.m.walk(start + 200.0);
    t.run(0.6);
    t.snap("walk 1");
    t.run(0.3);
    t.snap("walk 2");
    t.run(0.3);
    t.snap("walk 3");
    t.need(t.m.mode == Mode::Walk && t.m.feet.x > start + 40.0 && t.m.pose.yaw > 1.0, "turns and walks right");
    t.run(3.0);
    t.need((t.m.feet.x - start - 200.0).abs() < 1.0, "arrives where she was going");
    t.m.walk(start);
    t.run(0.8);
    t.need(t.m.pose.yaw < -1.0, "turns and walks left");
    t.snap("walk left");
    t.run(3.0);

    t.m.perform(Mode::Idle);
    let mut leans = Vec::new();
    for _ in 0..40 {
        t.run(1.0);
        if t.m.mode != Mode::Idle {
            t.m.perform(Mode::Idle);
        }
        leans.push(t.m.pose.tilt);
    }
    let lmax = leans.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let lmin = leans.iter().cloned().fold(f32::INFINITY, f32::min);
    if look == Look::Zephyr {
        t.need(lmax < 0.005 && lmin > -0.005, "stands planted on both feet");
    } else {
        let least = if look == Look::Sora { 0.01 } else { 0.02 };
        t.need(lmax > least && lmin < -least, "shifts weight from one leg to the other");
    }
    t.m.perform(Mode::Idle);
    t.run(1.0);
    {
        let out = t.m.pose.arm_out;
        let (fine, what) = match look {
            Look::Mira => (out.x < 0.0 && out.y > 0.5, "stands with one hand on her hip"),
            Look::Rei => (out.x.min(out.y) > 0.2, "stands with his hands at his pockets"),
            Look::Kaelen => (out.x > 0.2 && out.y < 0.0, "stands with one hand at his pocket"),
            Look::Zephyr => (out.x.min(out.y) > 0.0 && out.x.max(out.y) < 0.15, "stands with his arms a little out"),
            _ => (out.x.max(out.y) < 0.0, "arms hang loosely at the sides"),
        };
        t.need(t.m.mode != Mode::Idle || fine, what);
    }

    t.m.walk(start);
    t.run(2.0);
    t.m.perform(Mode::Wave);
    t.run(1.0);
    t.snap("wave");
    t.m.perform(Mode::Stretch);
    t.run(1.4);
    t.snap("stretch");
    t.m.perform(Mode::Spin);
    t.run(0.55);
    t.snap("spin");
    t.run(1.0);
    t.need(t.m.mode != Mode::Spin, "finishes a spin");
    t.m.perform(Mode::Idle);
    t.run(1.0);

    // Sitting, yawning, chair.
    let spot = t.m.feet.x;
    t.mouse = Vec2::new(spot, t.m.feet.y + t.m.brow() * 280.0);
    t.need(t.m.over(t.mouse), "her head is in reach standing up");
    t.mouse = Vec2::new(spot + 300.0, t.m.feet.y + 60.0);
    t.m.ask(Mode::Sit);
    t.run(0.5);
    t.snap("sitting down");
    t.run(1.5);
    t.need(t.m.mode == Mode::Sit && t.m.sunk() > 0.29 * tall, "kneels down");
    t.snap("sit");
    t.need(
        !t.m.over(Vec2::new(spot, t.m.feet.y + 0.9 * tall * 280.0))
            && t.m.over_head(Vec2::new(spot, t.m.feet.y + 0.57 * tall * 280.0)),
        "clicks follow her head down",
    );
    t.m.ask(Mode::Yawn);
    t.run(1.6);
    t.need(t.m.face.mouth > 1.0 && t.m.face.lid == 1.0 && t.m.sunk() > 0.29 * tall, "yawns without getting up");
    t.snap("sleepy sit");
    t.run(2.2);
    t.need(t.m.mode == Mode::Sit, "goes on sitting after a yawn");
    let fond = t.m.pats;
    for i in 0..40 {
        t.mouse = Vec2::new(spot + if i % 8 < 4 { -22.0 } else { 22.0 }, t.m.feet.y + 0.6 * tall * 280.0);
        t.run(0.04);
    }
    t.need(t.m.pats > fond && t.m.mode == Mode::Sit, "stays sitting when patted");
    t.mouse.x += 300.0;
    t.run(2.2);
    t.m.ask(Mode::Sit);
    t.run(1.2);
    t.need(t.m.mode == Mode::Idle && t.m.sunk() == 0.0, "gets back up");
    t.m.ask(Mode::Sit);
    t.run(1.5);
    t.mouse = Vec2::new(spot, t.m.feet.y + 0.57 * tall * 280.0);
    t.m.press(t.mouse);
    t.mouse.y += 40.0;
    t.m.drag(t.mouse);
    t.m.ask(Mode::Dance);
    t.run(0.6);
    t.need(t.m.mode == Mode::Held && t.m.sunk() == 0.0, "can be picked up while sitting");
    t.m.release();
    t.run(1.5);
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    t.run(0.5);

    // Chair.
    t.need(t.m.stage.chair.hidden(), "no chair until she wants one");
    t.m.ask(Mode::Chair);
    t.run(0.2);
    t.need(!t.m.stage.chair.hidden() && t.m.sunk() == 0.0, "the chair is there before she sits");
    t.run(2.0);
    t.need(t.m.mode == Mode::Chair && (t.m.sunk() - 0.227 * tall).abs() < 0.01, "sits on the chair");
    t.snap("chair");
    for i in 0..2 {
        let b = t.m.stage.body().unwrap();
        let hip = b.graph.world_position(b.thigh[i]);
        let knee = b.graph.world_position(b.shin[i]);
        t.need((hip.y - knee.y).abs() < 0.03 && hip.distance(knee) > 0.1, "her thigh lies level on the seat");
        t.need((hip.y - CHAIR_TOP).abs() < 0.06, "her weight is on the cushion");
    }
    let soles_ok = {
        let b = t.m.stage.body().unwrap();
        (0..2).all(|i| (b.graph.world_position(b.foot[i]).y - 0.085).abs() < 0.03)
    };
    t.need(soles_ok, "her feet reach the floor");
    t.m.ask(Mode::Yawn);
    t.run(4.2);
    t.need(t.m.mode == Mode::Chair && !t.m.stage.chair.hidden(), "stays on the chair for a yawn");
    t.m.ask(Mode::Sit);
    t.run(3.5);
    t.need(t.m.mode == Mode::Sit && t.m.sunk() > 0.29 * tall && t.m.stage.chair.hidden(), "gets up to kneel on the floor instead");
    t.m.ask(Mode::Chair);
    t.run(3.5);
    t.need(t.m.mode == Mode::Chair && (t.m.sunk() - 0.227 * tall).abs() < 0.01 && !t.m.stage.chair.hidden(), "and back to the chair");
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + (t.m.brow() - t.m.sunk()) * 280.0);
    t.need(t.m.over(t.mouse), "her head is in reach on the chair");
    t.m.press(t.mouse);
    t.mouse.y += 40.0;
    t.m.drag(t.mouse);
    t.run(0.6);
    t.need(t.m.mode == Mode::Held && t.m.stage.chair.hidden() && t.m.sunk() == 0.0, "the chair goes when she is picked up");
    t.m.release();
    t.run(1.5);
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    t.m.perform(Mode::Idle);
    t.run(0.5);
    t.m.ask(Mode::Chair);
    t.run(2.0);
    t.m.ask(Mode::Chair);
    t.run(1.5);
    t.need(t.m.mode != Mode::Chair && t.m.stage.chair.hidden(), "stands up and the chair goes");

    // Standing poses.
    for (p, name) in [
        (Mode::Bow, "bow"),
        (Mode::Think, "think"),
        (Mode::Hips, "hands on hips"),
        (Mode::Behind, "hands behind back"),
        (Mode::Own, "her own pose"),
    ] {
        t.m.perform(Mode::Idle);
        t.run(0.6);
        t.m.ask(p);
        t.run(1.3);
        t.snap(name);
        let there = t.m.mode == p;
        t.run(6.0);
        t.need(there && t.m.mode != p, &format!("finishes: {name}"));
    }

    // Little habits.
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    for h in Habit::ALL.into_iter().filter(|h| h.suits(Gender::Female)) {
        t.m.perform(Mode::Idle);
        t.run(if h.seated() { 0.3 } else { 0.8 });
        t.m.ask_habit(h);
        let mut waited = 0.0f32;
        while t.m.mode != Mode::Habit && waited < 6.0 {
            t.run(0.1);
            waited += 0.1;
        }
        let there = t.m.mode == Mode::Habit && t.m.habit == h && t.m.seated == h.seated();
        t.run(2.4);
        t.snap(h.label(look.gender()));
        let hands: Vec<Vec3> = {
            let b = t.m.stage.body().unwrap();
            let sz = b.size();
            (0..2).map(|i| b.graph.world_position(b.hand[i]) / sz).collect()
        };
        t.need(
            there && t.m.mode == Mode::Habit && hands.iter().all(|p| p.x.is_finite() && p.y > 0.2 && p.y < 1.15),
            &format!("habit: {}", h.label(look.gender())),
        );
        let phones_hidden = {
            let b = t.m.stage.body().unwrap();
            b.graph.is_hidden(b.phones)
        };
        t.need(phones_hidden == (h != Habit::Listen), &format!("headphones only for music: {}", h.label(look.gender())));
        let expected_showing = usize::from(matches!(
            h,
            Habit::Phone | Habit::Can | Habit::Turn | Habit::Examine | Habit::Paper | Habit::Clock | Habit::Popcorn
        )) + usize::from(h.desk())
            + if matches!(h, Habit::Pen | Habit::Study) { 2 } else { 0 };
        t.need(
            t.m.stage.props.showing() == expected_showing,
            &format!("holds only what she needs: {}", h.label(look.gender())),
        );
        if h.desk() {
            t.need(
                hands.iter().any(|p| p.y > DESK_TOP && p.y < DESK_TOP + 0.30) && hands.iter().all(|p| p.y > DESK_TOP),
                &format!("her hands stay above the desk: {}", h.label(look.gender())),
            );
        }
        t.run(h.length());
        t.need(t.m.mode != Mode::Habit || t.m.habit != h, &format!("finishes: {}", h.label(look.gender())));
    }
    t.m.ask_habit(Habit::Pen);
    t.run(3.0);
    t.m.perform(Mode::Idle);
    t.run(1.5);
    t.need(t.m.stage.props.showing() == 0 && t.m.sunk() == 0.0, "puts everything away and stands up");
    t.m.ask_habit(Habit::Prop);
    t.run(3.5);
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + (t.m.brow() - t.m.sunk()) * 280.0);
    t.m.press(t.mouse);
    t.mouse.y += 40.0;
    t.m.drag(t.mouse);
    t.run(0.6);
    t.need(t.m.mode == Mode::Held && t.m.stage.props.showing() == 0, "the desk goes when she is picked up");
    t.m.release();
    t.run(1.5);
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);

    // Newspaper peek.
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.m.ask_habit(Habit::Paper);
    t.run(4.0);
    let grip_y = |t: &Harness| {
        let b = t.m.stage.body().unwrap();
        b.graph.world_position(b.hand[0]).y
    };
    let reading = grip_y(&t);
    t.mouse = Vec2::new(t.m.feet.x + 90.0, t.m.feet.y + (t.m.brow() - t.m.sunk()) * 280.0);
    t.run(1.5);
    t.need(t.m.habit == Habit::Paper && t.m.mode == Mode::Habit && grip_y(&t) < reading - 0.02, "lowers her newspaper to look at you");
    t.snap("Peek");
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    t.run(2.5);
    t.need(grip_y(&t) > reading - 0.02 || t.m.mode != Mode::Habit, "and goes back to reading");

    // Timers & focus sessions.
    t.need(Countdown::read("10") == Some(600.0) && Countdown::read(" 1:30 ") == Some(90.0) && Countdown::read("0:05") == Some(5.0), "reads minutes, and minutes with seconds");
    t.need(Countdown::words(65.0) == "1:05" && Countdown::words(3725.0) == "1:02:05" && Countdown::words(0.2) == "0:01", "writes the time left");
    let today = Rc::new(Cell::new(1_800_000_000.0f64));
    let rings = Rc::new(Cell::new(0u32));
    {
        let td = today.clone();
        t.m.now = Box::new(move || td.get());
        let rg = rings.clone();
        t.m.on_ring = Box::new(move || rg.set(rg.get() + 1));
    }
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.m.count(300.0);
    t.run(2.5);
    t.need(
        t.m.habit == Habit::Clock && t.m.mode == Mode::Habit && t.overlay.borrow().time.as_deref() == Some("5:00"),
        "shows the clock when a timer starts",
    );
    t.snap("Timer");
    today.set(today.get() + 100.0);
    t.run(0.1);
    t.need(t.overlay.borrow().time.as_deref() == Some("3:20") && rings.get() == 0, "counts down by the real clock");
    t.m.perform(Mode::Idle);
    t.run(0.5);
    today.set(today.get() + 192.0);
    t.run(1.0);
    t.need(t.m.mode == Mode::Habit && t.m.habit == Habit::Clock && t.m.last_moments(), "holds the clock for the last seconds");
    t.run(12.0);
    t.need(t.m.mode == Mode::Habit && t.m.habit == Habit::Clock, "and keeps holding it until they are over");
    today.set(today.get() + 20.0);
    t.run(0.1);
    t.need(rings.get() == 1 && t.m.countdown.is_none() && t.m.mode == Mode::Wave && t.overlay.borrow().time.is_none(), "waves when time is up");
    t.run(4.0);
    t.m.chatty = false;
    t.m.count(5.0);
    today.set(today.get() + 6.0);
    t.run(0.1);
    let rline = t.overlay.borrow().line.clone();
    t.need(rings.get() == 2 && look.notes().ring.contains(&rline.as_str()), "says so even with speech bubbles off");
    t.m.chatty = true;
    t.run(4.0);
    t.m.count(300.0);
    t.m.stop_counting();
    today.set(today.get() + 400.0);
    t.run(0.1);
    t.need(rings.get() == 2 && t.m.countdown.is_none(), "a stopped timer stays quiet");
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.m.focus();
    t.run(4.0);
    t.need(t.m.focusing() && t.m.mode == Mode::Habit && t.m.habit == Habit::Study && t.m.seated, "sits down to study with you");
    t.snap("Focus");
    let mut at_desk = true;
    t.run(1.0);
    for _ in 0..90 {
        t.run(1.0);
        if t.m.mode != Mode::Habit || !t.m.habit.desk() {
            at_desk = false;
        }
    }
    t.need(at_desk && t.m.stage.props.showing() >= 1, "stays at her desk while you work");
    today.set(today.get() + Countdown::FOCUS + 1.0);
    t.run(0.1);
    t.need(rings.get() == 3 && t.m.countdown.as_ref().map(|c| c.kind) == Some(CountdownKind::Rest) && t.m.mode == Mode::Stretch, "calls a break and stretches");
    today.set(today.get() + Countdown::REST + 1.0);
    t.run(0.1);
    t.need(rings.get() == 4 && t.m.focusing(), "and starts again after it");
    t.m.stop_counting();
    t.run(2.0);
    t.need(t.m.countdown.is_none() && t.m.sunk() == 0.0 && t.m.stage.props.showing() == 0, "puts the desk away when you stop");

    // Day noticing.
    let base_day = 1_803_859_200.0f64; // 2027-03-01 00:00:00 UTC
    let at = |day: i64, hour: i64, min: i64| base_day + ((day - 1) * 86400 + hour * 3600 + min * 60) as f64;
    let see = |t: &mut Harness, now: f64, away: f64, battery: Option<i32>, plugged: bool| -> Option<String> {
        t.m.perform(Mode::Idle);
        t.overlay.borrow_mut().say("");
        t.m.notice(Senses { now, away, battery, plugged, utc_offset_secs: 0 });
        let l = t.overlay.borrow().line.clone();
        if l.is_empty() { None } else { Some(l) }
    };
    let notes = look.notes();
    t.m.memory = Memory::default();
    let r1 = see(&mut t, at(1, 8, 0), 0.0, None, true);
    let r2 = see(&mut t, at(1, 8, 1), 0.0, None, true);
    t.need(r1.as_deref().is_some_and(|s| notes.morning.contains(&s)) && r2.is_none(), "says good morning once");
    let r3 = see(&mut t, at(1, 8, 12), 700.0, None, true);
    let r4 = see(&mut t, at(1, 8, 13), 0.0, None, true);
    t.need(r3.is_none() && r4.as_deref().is_some_and(|s| notes.back.contains(&s)), "welcomes you back once");
    let r_sleep = see(&mut t, at(1, 8, 40), 0.0, None, true);
    t.need(r_sleep.as_deref().is_some_and(|s| notes.back.contains(&s)), "welcomes you back after sleep");
    let r5 = see(&mut t, at(1, 8, 41), 0.0, Some(18), false);
    let r6 = see(&mut t, at(1, 8, 42), 0.0, Some(17), false);
    t.need(r5.as_deref().is_some_and(|s| notes.battery.contains(&s)) && r6.is_none(), "asks once for a charger");
    let r7 = see(&mut t, at(1, 8, 43), 0.0, Some(17), true);
    t.need(r7.as_deref().is_some_and(|s| notes.charged.contains(&s)), "and is glad of it");
    t.m.memory.last = Some(at(1, 23, 9));
    let r8 = see(&mut t, at(1, 23, 10), 0.0, None, true);
    t.need(r8.as_deref().is_some_and(|s| notes.night.contains(&s)) && t.m.late, "tells you when it is late");
    t.m.memory.last = Some(at(2, 0, 9));
    let r_midnight = see(&mut t, at(2, 0, 10), 0.0, None, true);
    t.need(r_midnight.is_none(), "but not again after midnight");

    // Activities.
    let song = Sight { sounding: HashSet::from([AppKind::Music]), ..Default::default() };
    let film = Sight { front: AppKind::Browser, sounding: HashSet::from([AppKind::Browser]), awake: HashSet::from([AppKind::Browser]), ..Default::default() };
    let slides = Sight { front: AppKind::Slides, awake: HashSet::from([AppKind::Slides]), ..Default::default() };
    let mut mind = Attention::default();
    let mut tock = 1_800_000_000.0f64;
    for _ in 0..3 { tock += 5.0; mind.see(Some(&film), tock); }
    t.need(mind.first().is_none(), "waits before she believes it");
    for _ in 0..3 { tock += 5.0; mind.see(Some(&film), tock); }
    t.need(mind.first() == Some(Activity::Watching), "then sees you are watching something");

    let scene = Rc::new(RefCell::new(song));
    let sc = scene.clone();
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.overlay.borrow_mut().say("");
    t.m.set_sight(Some(Box::new(move || sc.borrow().clone())));
    t.run_with(32.0, 0.25, &today);
    let phones_on = !t.m.stage.body().unwrap().graph.is_hidden(t.m.stage.body().unwrap().phones);
    t.need(t.m.listening && phones_on && t.m.doing == Some(Activity::Music), "puts on headphones when there is music");
    t.snap("Music");
    *scene.borrow_mut() = film;
    t.run_with(60.0, 0.25, &today);
    t.need(t.m.doing == Some(Activity::Watching) && t.m.habit == Habit::Popcorn && t.m.seated, "sits down with popcorn for a film");
    t.snap("Film");
    t.overlay.borrow_mut().say("");
    *scene.borrow_mut() = slides.clone();
    t.run_with(40.0, 0.25, &today);
    t.need(t.m.mode == Mode::Sit && t.overlay.borrow().line.is_empty(), "goes and sits in a corner without a word");
    t.snap("Slides");
    t.m.set_sight(None);
    t.run(3.0);

    // Social media scolding.
    let mut tally = Scroll::default();
    let mut tick = today.get();
    for _ in 0..200 { tick += 5.0; tally.see(&Feed { on: true, away: 0.0 }, tick); }
    for _ in 0..40 { tick += 5.0; tally.see(&Feed { on: false, away: 0.0 }, tick); }
    for _ in 0..50 { tick += 5.0; tally.see(&Feed { on: true, away: 0.0 }, tick); }
    t.need(tally.enough(), "twenty minutes is enough");
    let social = Rc::new(Cell::new(true));
    let soc = social.clone();
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.overlay.borrow_mut().say("");
    t.m.set_feed(Some(Box::new(move || Feed { on: soc.get(), away: 0.0 })));
    for _ in 0..1300 {
        if t.m.scolding {
            break;
        }
        today.set(today.get() + 1.0);
        t.run(0.25);
        if matches!(t.m.mode, Mode::Habit | Mode::Routine) {
            t.m.perform(Mode::Idle);
        }
    }
    while t.m.scolding && t.m.mode != Mode::Sulk {
        t.run(0.1);
    }
    t.need(t.m.mode == Mode::Sulk && !t.overlay.borrow().line.is_empty(), "turns her back on you after too much scrolling");
    t.snap("Scrolling");
    social.set(false);
    t.run(5.5);
    t.need(t.m.mode != Mode::Sulk && !t.m.scolding, "and forgives you when you stop");
    t.m.set_feed(None);
    t.run(2.5);

    // Windows to climb (Windows right-side button exclusion).
    let wide = Pane { id: 1, frame: Rect::new(FLOOR.min_x() + 100.0, FLOOR.min_y() + 100.0, 1200.0, 420.0) };
    let front = Pane { id: 2, frame: Rect::new(FLOOR.min_x() + 500.0, FLOOR.min_y() + 200.0, 400.0, 500.0) };
    let seen = Ledge::all(&[front, wide], FLOOR, 40.0, Ledge::WIN_BUTTONS);
    t.need(
        seen.len() == 2 && seen[1].spans.len() == 2 && !seen[1].holds(FLOOR.min_x() + 700.0) && seen[1].holds(FLOOR.min_x() + 300.0) && seen[0].holds(FLOOR.min_x() + 700.0),
        "only the part of an edge that shows is for sitting",
    );
    t.need(!seen[1].holds(wide.frame.max_x() - 60.0), "keeps clear of Windows titlebar buttons on the right");

    let house = Rc::new(RefCell::new(vec![wide]));
    let hs = house.clone();
    t.m.perform(Mode::Idle);
    t.run(1.5);
    t.m.set_panes(Some(Box::new(move |_| hs.borrow().clone())));
    let climbed = t.m.climb();
    t.need(climbed, "finds a window");
    t.until(Mode::Hang, 400);
    t.need(t.m.mode == Mode::Hang, "jumps up and hangs from it");
    t.run(0.8);
    let hand_y = t.m.stage.body().unwrap().graph.world_position(t.m.stage.body().unwrap().hand[0]).y;
    t.need((hand_y * 280.0 + t.m.feet.y - wide.frame.max_y()).abs() < 25.0, "her hands are on its edge");
    t.snap("Hang");
    t.until(Mode::Ledge, 400);
    t.run(2.5);
    t.need(t.m.mode == Mode::Ledge && t.m.seated && t.m.stage.chair.hidden() && (t.m.feet.y + t.m.rest() - wide.frame.max_y()).abs() < 2.0, "sits down on the edge without a chair");
    t.snap("Ledge");
    let was = t.m.feet;
    *house.borrow_mut() = vec![Pane { id: 1, frame: wide.frame.offset(60.0, -50.0) }];
    t.run(0.2);
    t.need((t.m.feet.x - was.x - 60.0).abs() < 1.0 && (t.m.feet.y - was.y + 50.0).abs() < 2.0 && t.m.mode == Mode::Ledge, "rides along when it moves");
    t.m.ask(Mode::Bow);
    t.until(Mode::Bow, 100);
    t.need(t.m.mode == Mode::Bow && t.m.feet.y == FLOOR.min_y(), "comes down first when asked for something else");
    t.run(3.0);
    t.m.set_panes(None);
    t.m.now = Box::new(crate::core::company::now_unix_secs);
    t.m.on_ring = Box::new(|| {});
    t.m.late = false;
    t.m.memory = Memory::default();

    // Yawn & dance.
    t.m.perform(Mode::Idle);
    t.run(1.0);
    t.m.walk(spot);
    t.run(4.0);
    t.m.perform(Mode::Idle);
    t.m.ask(Mode::Yawn);
    t.run(1.6);
    t.snap("yawn");
    t.run(2.2);
    t.need(t.m.mode == Mode::Idle, "finishes a yawn");
    let dance_stage = t.m.feet;
    t.m.ask(Mode::Dance);
    t.run(2.3);
    t.snap("dance 1");
    t.run(3.0);
    t.snap("dance 2");
    t.run(3.6);
    t.snap("dance 3");
    t.run(1.4);
    t.snap("dance end");
    t.run(1.0);
    t.need(t.m.mode != Mode::Dance && t.m.feet == dance_stage, "finishes a dance where she started");

    // Touch, drag, poke, sulk, sleep.
    t.m.perform(Mode::Idle);
    let before = t.m.pats;
    for i in 0..40 {
        t.mouse = Vec2::new(t.m.feet.x + if i % 8 < 4 { -22.0 } else { 22.0 }, t.m.feet.y + 0.9 * tall * 280.0);
        t.run(0.04);
    }
    t.need(t.m.pats > before, "rubbing her head is a pat");
    t.snap("pat");
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 120.0);
    t.run(2.2);
    t.m.perform(Mode::Idle);
    t.click();
    t.run(0.12);
    t.need(t.m.mode == Mode::Fall, "a click makes her jump");
    t.snap("poke");
    t.run(1.0);
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 0.9 * tall * 280.0);
    t.m.press(t.mouse);
    for _ in 0..20 {
        t.mouse += Vec2::new(14.0, 14.0);
        t.m.drag(t.mouse);
        t.run(0.02);
    }
    t.need(t.m.mode == Mode::Held && t.m.feet.y > FLOOR.min_y() + 60.0, "dragging picks her up");
    t.snap("carried");
    t.m.release();
    t.run(0.02);
    t.need(t.m.mode == Mode::Fall, "letting go drops her");
    while t.m.mode == Mode::Fall {
        t.run(0.02);
    }
    t.run(1.0);
    t.need(t.m.feet.y == FLOOR.min_y(), "lands again");
    t.m.perform(Mode::Idle);
    t.mouse = Vec2::new(t.m.feet.x, t.m.feet.y + 120.0);
    for _ in 0..4 {
        if t.m.mode == Mode::Sulk {
            break;
        }
        t.run(0.9);
        t.mouse.x = t.m.feet.x;
        if t.m.mode != Mode::Idle {
            t.m.perform(Mode::Idle);
        }
        t.click();
    }
    t.need(t.m.mode == Mode::Sulk, "too many pokes and she turns her back");
    t.run(1.2);
    t.snap("sulk");
    t.run(6.0);
    t.mouse = Vec2::new(-29900.0, -29200.0);
    let mut waited = 0usize;
    while t.m.mode != Mode::Sleep && waited < 420 {
        t.run(1.0);
        waited += 1;
    }
    t.need(
        t.m.mode == Mode::Sleep && t.m.on_chair && t.m.seated && !t.m.stage.chair.hidden(),
        "takes a chair and falls asleep when left alone",
    );
    t.run(2.0);
    t.snap("sleep");

    // Switching, mix, closet & prefs.
    t.m.perform(Mode::Idle);
    t.mouse = Vec2::new(t.m.feet.x + 300.0, t.m.feet.y + 60.0);
    t.run(1.0);
    let place = t.m.feet;
    let mut changed = true;
    for next in Look::ALL.into_iter().filter(|&l| l != look).chain([look]) {
        t.m.become_look(next);
        t.run(0.5);
        if t.m.stage.style() != &next.style() || t.m.feet != place {
            changed = false;
        }
    }
    t.need(changed && t.m.stage.style() == &look.style(), "changes into every character on the spot");

    let mut mix = look.style();
    mix.hair = Hair::Buns;
    mix.top = Top::Duffle;
    mix.bottom = Bottom::Trousers;
    mix.headwear = Headwear::Beanie;
    mix.scarf = true;
    mix.legs = Legwear::Short;
    mix.shoes = Shoes::Boots;
    mix.top_colour = ClothColour::Wine;
    mix.height = Height::Tall;
    t.m.set_posing(true);
    t.m.wear(mix.clone());
    t.run(0.5);
    t.need(t.m.stage.style() == &mix && t.m.mode == Mode::Idle, "wears a mix of parts");
    t.snap("mix");
    let prev_gen = t.m.stage.generation;
    mix.eyes = EyeShape::Bright;
    mix.mouth = Mouth::Cat;
    mix.nature = Look::Bob;
    mix.height = Height::Short;
    t.m.wear(mix.clone());
    t.need(t.m.stage.generation == prev_gen && t.m.stage.style() == &mix, "changes face/height/personality without rebuild");
    t.m.set_posing(false);

    let mira = Look::Mira.style();
    t.m.wear(mira.clone());
    t.run(0.5);
    t.need(t.m.stage.style() == &mira && mira.nature == Look::Mira && mira.hair_colour == HairColour::Gold, "Mira is ready to pick");
    t.snap("Mira");
    t.m.wear(look.style());
    t.run(0.5);

    // Preferences & Closet temp dir check.
    let tmp = std::env::temp_dir().join(format!("openwaifu-test-{}", look.raw()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mut p = Preferences::load(&tmp);
    t.need((p.height - 280.0).abs() < 0.01 && p.chatty && p.notices && !p.activities && !p.nudges && p.climbs, "settings start with defaults");
    p.height = 380.0;
    p.chatty = false;
    p.save();
    let q = Preferences::load(&tmp);
    t.need((q.height - 380.0).abs() < 0.01 && !q.chatty, "settings persist");

    let mut c = Closet::load(&tmp);
    t.need(c.save("Mine", mix.clone()) && !c.save(&Look::Blazer.label().to_lowercase(), mix.clone()) && !c.save("  ", mix.clone()), "saves user presets safely");
    c.set_worn(mix.clone());
    let c2 = Closet::load(&tmp);
    t.need(c2.saved().len() == 1 && c2.worn() == &mix, "closet persists");
    let _ = std::fs::remove_dir_all(&tmp);

    // Distributed hair & garment stress build checks across all 11 people.
    let share = Look::PEOPLE.iter().position(|&l| l == look).unwrap_or(0);
    for (i, &tie) in Tied::ALL.iter().enumerate().filter(|(i, _)| i % Look::PEOPLE.len() == share) {
        for k in 0..4 {
            let mut s = look.style();
            s.tied = tie;
            s.hair = Hair::ALL[(i * 3 + k * 5 + share) % Hair::ALL.len()];
            s.fringe = Fringe::ALL[(i + k) % Fringe::ALL.len()];
            s.headwear = if k % 2 == 0 { Headwear::None } else { Headwear::Beanie };
            let mut made = Body::new(s.clone());
            made.hold(&Stance::default(), true);
            let (pts, ok) = body_stats(&made);
            t.need(pts > 20000 && ok, &format!("hair {:?}/{:?}/{:?}", s.hair, s.fringe, tie));
        }
    }
    for (i, &top) in Top::ALL.iter().enumerate().filter(|(i, _)| i % Look::PEOPLE.len() == share) {
        for (k, &bottom) in Bottom::ALL.iter().enumerate() {
            let mut s = Look::PEOPLE[(i * 4 + k) % Look::PEOPLE.len()].style();
            s.top = top;
            s.bottom = bottom;
            s.top_pattern = Pattern::ALL[(i + k) % Pattern::ALL.len()];
            s.bottom_pattern = Pattern::ALL[(i + 2 * k) % Pattern::ALL.len()];
            s.headwear = Headwear::ALL[(i * 3 + k) % Headwear::ALL.len()];
            s.glasses = k == 0;
            s.scarf = k == 1;
            s.apron = k == 2;
            let mut made = Body::new(s);
            made.hold(&Stance::default(), true);
            let (pts, ok) = body_stats(&made);
            t.need(pts > 20000 && ok, &format!("garment {:?}/{:?}", top, bottom));
        }
    }

    // Ensure Dance::here() runs without panicking.
    let _ = Dance::here();

    t.save_sheet(out);
    println!("{}", if t.failures == 0 { "all passed".into() } else { format!("{} failed", t.failures) });
    if t.failures == 0 { 0 } else { 1 }
}
