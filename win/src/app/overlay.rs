use glam::Vec2;
use rune::{Color, El, TextStyle, el, text};

fn font_style(size: f32, weight: f32, features: &'static str) -> TextStyle {
    TextStyle::new(size, weight).features(features)
}

use crate::core::company::CountdownKind;

#[derive(Clone, Debug)]
enum ParticleKind {
    Star,
    Cloud,
    Letter(&'static str, Color),
}

#[derive(Clone, Debug)]
struct Particle {
    kind: ParticleKind,
    origin: Vec2,
    delta: Vec2,
    age: f32,
    delay: f32,
    duration: f32,
    grow: f32,
    turn: f32,
}

/// 2D speech bubble, countdown badge, stars, snores, sigh cloud and music notes.
/// Exact port of `mac/Sources/Overlay.swift`, operating in bottom-up window coordinates
/// (converted to top-down Rune layout inside `view`).
#[derive(Clone, Debug)]
pub struct OverlayState {
    pub line: String,
    bubble_age: f32,
    bubble_dur: f32,
    bubble_pos: Vec2,
    bubble_size: Vec2,
    pub time: Option<String>,
    badge_kind: Option<CountdownKind>,
    badge_pos: Vec2,
    badge_size: Vec2,
    particles: Vec<Particle>,
    snore_acc: f32,
    tune_acc: f32,
    notes: u32,
    puffed: bool,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self::new()
    }
}

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::srgba_u8(
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

impl OverlayState {
    pub fn new() -> Self {
        Self {
            line: String::new(),
            bubble_age: 0.0,
            bubble_dur: 0.0,
            bubble_pos: Vec2::ZERO,
            bubble_size: Vec2::ZERO,
            time: None,
            badge_kind: None,
            badge_pos: Vec2::ZERO,
            badge_size: Vec2::ZERO,
            particles: Vec::new(),
            snore_acc: 0.0,
            tune_acc: 0.0,
            notes: 0,
            puffed: false,
        }
    }

    pub fn say(&mut self, line: &str) {
        self.line = line.to_string();
        if line.is_empty() {
            self.bubble_dur = 0.0;
            self.bubble_age = 0.0;
            return;
        }
        // Approximate wrapped bounding box for 13px bold font with 200px max text width.
        let est_chars_per_line = 26usize;
        let mut lines = 0usize;
        let mut longest = 0usize;
        for para in line.split('\n') {
            let n = para.chars().count();
            if n == 0 {
                lines += 1;
                continue;
            }
            let wrapped = n.div_ceil(est_chars_per_line);
            lines += wrapped;
            longest = longest.max(n.min(est_chars_per_line));
        }
        let text_w = (longest as f32 * 7.6).clamp(24.0, 200.0);
        let text_h = (lines.max(1) as f32 * 18.0).min(400.0);
        self.bubble_size = Vec2::new(text_w.ceil() + 30.0, text_h.ceil() + 18.0);
        self.bubble_age = 0.0;
        self.bubble_dur = 2.4 + line.chars().count() as f32 * 0.05;
    }

    pub fn bubble_visible(&self) -> bool {
        self.bubble_dur > 0.0 && self.bubble_age < self.bubble_dur
    }

    pub fn place(&mut self, head: Vec2, visible: (f32, f32), win_w: f32) {
        if !self.bubble_visible() {
            return;
        }
        let half = self.bubble_size.x * 0.5 + 2.0;
        let low = half.max(visible.0 + half);
        let high = (win_w - half).min(visible.1 - half);
        let px = if low < high {
            head.x.clamp(low, high)
        } else {
            head.x
        };
        let py = head.y + self.bubble_size.y * 0.5 + 10.0;
        self.bubble_pos = Vec2::new(px.round(), py.round());
    }

    pub fn count(
        &mut self,
        words: Option<String>,
        kind: Option<CountdownKind>,
        head: Vec2,
        gap: f32,
        visible: (f32, f32),
        win_w: f32,
    ) {
        if words != self.time {
            self.time = words.clone();
            self.badge_kind = kind;
            if let Some(ref w) = words {
                let text_w = (w.chars().count() as f32 * 8.2).ceil();
                self.badge_size = Vec2::new(text_w + 18.0, 23.0);
            }
        }
        if words.is_none() {
            return;
        }
        let half = self.badge_size.x * 0.5;
        let right = head.x + gap + half;
        let side = if right + half + 2.0 > visible.1.min(win_w) {
            -1.0
        } else {
            1.0
        };
        self.badge_pos = Vec2::new((head.x + side * (gap + half)).round(), head.y.round());
    }

    pub fn stars(&mut self, at: Vec2) {
        for i in 0..3 {
            let k = (i - 1) as f32;
            self.particles.push(Particle {
                kind: ParticleKind::Star,
                origin: Vec2::new(at.x + k * 34.0, at.y),
                delta: Vec2::new(k * 12.0, 42.0),
                age: 0.0,
                delay: i as f32 * 0.12,
                duration: 1.0,
                grow: 1.0,
                turn: 0.8,
            });
        }
    }

    pub fn snoring(&mut self, on: bool, at: Vec2, dt: f32) {
        if !on {
            self.snore_acc = 0.0;
            return;
        }
        self.snore_acc += dt;
        if self.snore_acc <= 1.1 {
            return;
        }
        self.snore_acc = 0.0;
        self.particles.push(Particle {
            kind: ParticleKind::Letter("z", rgba(0.62, 0.55, 0.85, 1.0)),
            origin: at,
            delta: Vec2::new(24.0, 46.0),
            age: 0.0,
            delay: 0.0,
            duration: 2.4,
            grow: 1.7,
            turn: 0.0,
        });
    }

    pub fn puff(&mut self, on: bool, at: Vec2) {
        let fire = on && !self.puffed;
        self.puffed = on;
        if !fire {
            return;
        }
        self.particles.push(Particle {
            kind: ParticleKind::Cloud,
            origin: at,
            delta: Vec2::new(-26.0, 6.0),
            age: 0.0,
            delay: 0.0,
            duration: 1.5,
            grow: 1.7,
            turn: 0.0,
        });
    }

    pub fn music(&mut self, on: bool, at: Vec2, spread: f32, dt: f32) {
        if !on {
            self.tune_acc = 0.0;
            return;
        }
        self.tune_acc += dt;
        if self.tune_acc <= 0.9 {
            return;
        }
        self.tune_acc = 0.0;
        self.notes += 1;
        let side = if self.notes % 2 == 0 { 1.0 } else { -1.0 };
        let glyph = if self.notes % 3 == 0 { "♫" } else { "♪" };
        self.particles.push(Particle {
            kind: ParticleKind::Letter(glyph, rgba(0.80, 0.27, 0.36, 1.0)),
            origin: Vec2::new(at.x + side * spread, at.y - spread * 0.6),
            delta: Vec2::new(side * 14.0, 48.0),
            age: 0.0,
            delay: 0.0,
            duration: 1.8,
            grow: 1.3,
            turn: 0.0,
        });
    }

    pub fn tick(&mut self, dt: f32) {
        if self.bubble_visible() {
            self.bubble_age += dt;
        }
        for p in &mut self.particles {
            p.age += dt;
        }
        self.particles.retain(|p| p.age < p.delay + p.duration);
    }

    fn bubble_opacity(&self) -> f32 {
        if !self.bubble_visible() {
            return 0.0;
        }
        let d = self.bubble_dur;
        let a = self.bubble_age;
        if a < 0.15 {
            (a / 0.15).clamp(0.0, 1.0)
        } else if a > d - 0.3 {
            ((d - a) / 0.3).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    pub fn view(&self, win_h: f32, shift_x: f32, shift_y: f32) -> El {
        let mut root = el().w_full().h_full();
        let paper = rgba(1.0, 0.99, 0.97, 1.0);
        let border = rgba(0.10, 0.07, 0.09, 1.0);
        let ink = rgba(0.20, 0.17, 0.20, 1.0);

        // Countdown badge
        if let Some(ref digits) = self.time {
            let fill = match self.badge_kind {
                Some(CountdownKind::Rest) => rgba(0.27, 0.47, 0.38, 1.0),
                Some(CountdownKind::Focus) => rgba(0.29, 0.36, 0.55, 1.0),
                _ => rgba(0.62, 0.16, 0.23, 1.0),
            };
            let left = self.badge_pos.x + shift_x - self.badge_size.x * 0.5;
            let top = win_h - (self.badge_pos.y + shift_y) - self.badge_size.y * 0.5;
            root = root.child(
                el().key("countdown-badge")
                    .absolute(left, top)
                    .size(self.badge_size.x, self.badge_size.y)
                    .radius(self.badge_size.y * 0.5)
                    .fill(fill)
                    .border(1.5, border)
                    .center()
                    .child(text(digits.clone()).font(font_style(12.0, 700.0, "'tnum' 1")).color(Color::WHITE)),
            );
        }

        // Speech bubble
        let op = self.bubble_opacity();
        if op > 0.01 && !self.line.is_empty() {
            let left = self.bubble_pos.x + shift_x - self.bubble_size.x * 0.5;
            let top = win_h - (self.bubble_pos.y + shift_y) - self.bubble_size.y * 0.5;
            root = root.child(
                el().key("speech-bubble")
                    .absolute(left, top)
                    .px(14.0)
                    .py(8.0)
                    .radius(14.0)
                    .fill(rgba(paper.r, paper.g, paper.b, op))
                    .border(1.5, rgba(border.r, border.g, border.b, op))
                    .child(
                        text(self.line.clone())
                            .font(font_style(13.0, 600.0, ""))
                            .color(rgba(ink.r, ink.g, ink.b, op)),
                    ),
            );
        }

        // Drifting particles
        for (i, p) in self.particles.iter().enumerate() {
            if p.age < p.delay {
                continue;
            }
            let t = ((p.age - p.delay) / p.duration).clamp(0.0, 1.0);
            let alpha = if t < 0.6 { 1.0 } else { (1.0 - (t - 0.6) / 0.4).clamp(0.0, 1.0) };
            let scale = if t < 0.15 {
                0.2 + (t / 0.15) * 0.8
            } else {
                1.0 + ((t - 0.15) / 0.85) * (p.grow - 1.0)
            };
            let pos = p.origin + p.delta * t;
            let left = pos.x + shift_x;
            let top = win_h - (pos.y + shift_y);
            match p.kind {
                ParticleKind::Star => {
                    let s = 16.0 * scale;
                    root = root.child(
                        el().key(format!("star-{i}"))
                            .absolute(left - s * 0.5, top - s * 0.5)
                            .size(s, s)
                            .center()
                            .child(
                                text("★")
                                    .font(font_style(s, 600.0, ""))
                                    .color(rgba(1.0, 0.78, 0.30, alpha)),
                            ),
                    );
                }
                ParticleKind::Cloud => {
                    let fill = rgba(0.93, 0.95, 0.98, 0.95 * alpha);
                    for (j, (dx, dy, r)) in [(0.0f32, 0.0f32, 5.0f32), (-6.0, 2.0, 3.8), (5.5, 2.5, 3.4)]
                        .into_iter()
                        .enumerate()
                    {
                        let rr = r * 2.0 * scale;
                        root = root.child(
                            el().key(format!("cloud-{i}-{j}"))
                                .absolute(left + dx * scale - rr * 0.5, top + dy * scale - rr * 0.5)
                                .size(rr, rr)
                                .radius(rr * 0.5)
                                .fill(fill),
                        );
                    }
                }
                ParticleKind::Letter(glyph, col) => {
                    let s = 15.0 * scale;
                    root = root.child(
                        el().key(format!("letter-{i}"))
                            .absolute(left - 10.0 * scale, top - 12.0 * scale)
                            .child(
                                text(glyph)
                                    .font(font_style(s, 700.0, ""))
                                    .color(rgba(col.r, col.g, col.b, alpha)),
                            ),
                    );
                }
            }
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_and_badge_clamping_and_particles() {
        let mut o = OverlayState::new();
        o.say("Hello there!");
        assert!(o.bubble_visible());
        o.place(Vec2::new(5.0, 200.0), (0.0, 400.0), 400.0);
        assert!(o.bubble_pos.x >= o.bubble_size.x * 0.5);
        o.count(Some("5:00".into()), Some(CountdownKind::Timer), Vec2::new(200.0, 200.0), 40.0, (0.0, 400.0), 400.0);
        assert_eq!(o.time.as_deref(), Some("5:00"));
        o.stars(Vec2::new(200.0, 250.0));
        o.puff(true, Vec2::new(180.0, 200.0));
        o.puff(true, Vec2::new(180.0, 200.0)); // rising edge only
        o.snoring(true, Vec2::new(220.0, 240.0), 1.2);
        o.music(true, Vec2::new(200.0, 240.0), 40.0, 1.0);
        assert_eq!(o.particles.len(), 6);
        o.tick(5.0);
        assert!(!o.bubble_visible());
        assert!(o.particles.is_empty());
    }
}
