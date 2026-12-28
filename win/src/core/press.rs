//! Flat pictures for the things she holds: pages of a newspaper and the face of a clock, and the soft shadow under her.
//! Every picture is `(width, height, RGBA8)`: sRGB, straight alpha, top row first.

use std::f32::consts::{FRAC_PI_2, TAU};

use tiny_skia::{
    Color, FillRule, LineCap, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

fn tone(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::from_rgba(r / 255.0, g / 255.0, b / 255.0, a).unwrap_or(Color::TRANSPARENT)
}

fn ink() -> Color {
    tone(66.0, 60.0, 66.0, 1.0)
}

/// Draws with the origin at the bottom left and Y up, as AppKit does.
struct Sheet {
    pm: Pixmap,
    tf: Transform,
    clip: Option<Mask>,
}

impl Sheet {
    fn new(w: u32, h: u32, scale: f32) -> Self {
        Self {
            pm: Pixmap::new(w, h).expect("picture size"),
            tf: Transform::from_row(scale, 0.0, 0.0, -scale, 0.0, h as f32),
            clip: None,
        }
    }

    fn fill(&mut self, path: Option<Path>, col: Color) {
        let Some(path) = path else { return };
        let mut paint = Paint::default();
        paint.set_color(col);
        paint.anti_alias = true;
        self.pm.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            self.tf,
            self.clip.as_ref(),
        );
    }

    fn stroke(&mut self, path: Option<Path>, col: Color, width: f32, line_cap: LineCap) {
        let Some(path) = path else { return };
        let mut paint = Paint::default();
        paint.set_color(col);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap,
            ..Stroke::default()
        };
        self.pm
            .stroke_path(&path, &paint, &stroke, self.tf, self.clip.as_ref());
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        self.fill(rect_path(x, y, w, h), col);
    }

    fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, width: f32) {
        self.stroke(rect_path(x, y, w, h), ink(), width, LineCap::Butt);
    }

    fn oval(&mut self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        self.fill(
            Rect::from_xywh(x, y, w, h).and_then(PathBuilder::from_oval),
            col,
        );
    }

    fn done(self) -> (u32, u32, Vec<u8>) {
        let (w, h) = (self.pm.width(), self.pm.height());
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for p in self.pm.pixels() {
            let c = p.demultiply();
            out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
        (w, h, out)
    }
}

fn rect_path(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect)
}

// MARK: Newspaper

/// The letters of the title, 5 wide and 9 tall: two rows above the small letters and two below the line.
fn glyph(c: char) -> [&'static str; 9] {
    const O: &str = ".....";
    match c {
        'o' => [O, O, ".###.", "#...#", "#...#", "#...#", ".###.", O, O],
        'p' => [
            O, O, "####.", "#...#", "#...#", "#...#", "####.", "#....", "#....",
        ],
        'e' => [O, O, ".###.", "#...#", "#####", "#....", ".####", O, O],
        'n' => [O, O, "####.", "#...#", "#...#", "#...#", "#...#", O, O],
        'w' => [O, O, "#...#", "#...#", "#.#.#", "#.#.#", ".#.#.", O, O],
        'a' => [O, O, ".###.", "....#", ".####", "#...#", ".####", O, O],
        'i' => [
            "..#..", O, ".##..", "..#..", "..#..", "..#..", ".###.", O, O,
        ],
        'f' => [
            "..##.", ".#...", "####.", ".#...", ".#...", ".#...", ".#...", O, O,
        ],
        'u' => [O, O, "#...#", "#...#", "#...#", "#...#", ".####", O, O],
        _ => [O; 9],
    }
}

/// `text` centred on `x` with its baseline at `y`, in squares of `cell`.
fn write(g: &mut Sheet, text: &str, x: f32, y: f32, cell: f32) {
    let wide = (text.chars().count() * 6) as f32 - 1.0;
    // On whole half units, which are whole pixels at twice the size.
    let left = ((x - wide * cell / 2.0) * 2.0).round() / 2.0;
    for (i, c) in text.chars().enumerate() {
        for (row, line) in glyph(c).iter().enumerate() {
            for (col, _) in line.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                g.rect(
                    left + (i * 6 + col) as f32 * cell,
                    y + (6.0 - row as f32) * cell,
                    cell,
                    cell,
                    ink(),
                );
            }
        }
    }
}

fn bar(g: &mut Sheet, x: f32, y: f32, w: f32, h: f32) {
    g.rect(x, y, w, h, ink());
}

fn column(g: &mut Sheet, x: f32, w: f32, from: f32, to: f32) {
    let (mut y, mut n) = (from, 0);
    while y > to {
        let last = n % 7 == 6;
        let long = if last { w * 0.55 } else { w };
        g.rect(x, y, long, 4.0, tone(66.0, 60.0, 66.0, 0.42));
        y -= if last { 15.0 } else { 9.0 };
        n += 1;
    }
}

/// One page, 296 by 384 at twice the size. Words are bars, since nobody could read them at her size; only the title is real.
fn sheet() -> Sheet {
    let mut g = Sheet::new(592, 768, 2.0);
    g.pm.fill(tone(236.0, 230.0, 216.0, 1.0));
    g
}

pub fn front_page() -> (u32, u32, Vec<u8>) {
    let mut g = sheet();
    write(&mut g, "openwaifu", 148.0, 336.0, 4.5);
    bar(&mut g, 16.0, 322.0, 264.0, 3.0);
    bar(&mut g, 16.0, 316.0, 264.0, 1.5);
    bar(&mut g, 16.0, 288.0, 250.0, 14.0);
    bar(&mut g, 16.0, 268.0, 180.0, 14.0);
    // The day's picture: a hill, a sun and a little cloud.
    let (x, y, w, h) = (16.0, 126.0, 160.0, 128.0);
    if let (Some(mut mask), Some(path)) = (Mask::new(592, 768), rect_path(x, y, w, h)) {
        mask.fill_path(&path, FillRule::Winding, true, g.tf);
        g.clip = Some(mask);
    }
    g.rect(x, y, w, h, tone(188.0, 206.0, 212.0, 1.0));
    g.oval(116.0, 200.0, 34.0, 34.0, tone(222.0, 150.0, 96.0, 1.0));
    g.oval(-20.0, 60.0, 170.0, 116.0, tone(134.0, 160.0, 138.0, 1.0));
    g.oval(80.0, 56.0, 170.0, 104.0, tone(104.0, 134.0, 118.0, 1.0));
    for (cx, cy, s) in [
        (40.0f32, 214.0f32, 22.0f32),
        (54.0, 218.0, 26.0),
        (72.0, 214.0, 20.0),
    ] {
        g.oval(cx, cy, s, s * 0.7, tone(246.0, 244.0, 238.0, 1.0));
    }
    g.clip = None;
    g.frame(x, y, w, h, 2.0);
    column(&mut g, 190.0, 90.0, 248.0, 20.0);
    column(&mut g, 16.0, 74.0, 110.0, 20.0);
    column(&mut g, 102.0, 74.0, 110.0, 20.0);
    g.done()
}

pub fn back_page() -> (u32, u32, Vec<u8>) {
    let mut g = sheet();
    // A crossword, half finished.
    bar(&mut g, 16.0, 352.0, 150.0, 14.0);
    column(&mut g, 190.0, 90.0, 360.0, 20.0);
    let dark = [0, 4, 9, 13, 20, 24, 28, 35, 39, 44, 48];
    let filled = [8, 10, 11, 12, 15, 22, 29];
    for i in 0..49 {
        let x = 16.0 + (i % 7) as f32 * 23.0;
        let y = 316.0 - (i / 7) as f32 * 23.0;
        let col = if dark.contains(&i) {
            ink()
        } else {
            tone(250.0, 247.0, 240.0, 1.0)
        };
        g.rect(x, y, 23.0, 23.0, col);
        g.frame(x, y, 23.0, 23.0, 1.5);
        if filled.contains(&i) {
            bar(&mut g, x + 8.0, y + 6.0, 7.0, 11.0);
        }
    }
    column(&mut g, 16.0, 74.0, 156.0, 20.0);
    column(&mut g, 102.0, 74.0, 156.0, 20.0);
    g.done()
}

pub fn inside_page() -> (u32, u32, Vec<u8>) {
    let mut g = sheet();
    bar(&mut g, 16.0, 352.0, 200.0, 14.0);
    for x in [16.0, 108.0, 200.0] {
        column(&mut g, x, 80.0, 334.0, 20.0);
    }
    g.done()
}

// MARK: Clock

/// Where the hands point, in radians with Y up: `PI / 2` is twelve o'clock and they run down from there.
/// A countdown has one hand. The time of day has the hour hand first and then the minute hand.
pub fn clock_hand_angles(left: Option<f32>, hour: u32, minute: u32) -> (f32, Option<f32>) {
    let angle = |turn: f32| FRAC_PI_2 - turn * TAU;
    match left {
        Some(left) => (angle(left), None),
        None => {
            let m = hour % 12 * 60 + minute;
            (angle(m as f32 / 720.0), Some(angle((m % 60) as f32 / 60.0)))
        }
    }
}

fn hand(g: &mut Sheet, a: f32, from: f32, to: f32, w: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(128.0 + a.cos() * from, 128.0 + a.sin() * from);
    pb.line_to(128.0 + a.cos() * to, 128.0 + a.sin() * to);
    g.stroke(pb.finish(), ink(), w, LineCap::Round);
}

/// The clock's face: a red slice for what is left of a countdown (`left` from 1 to 0), or hands for the time of day.
pub fn clock_face(left: Option<f32>, hour: u32, minute: u32) -> (u32, u32, Vec<u8>) {
    let mut g = Sheet::new(256, 256, 1.0);
    g.oval(2.0, 2.0, 252.0, 252.0, tone(250.0, 246.0, 236.0, 1.0));

    if let Some(left) = left.filter(|&l| l > 0.0) {
        let sweep = left.min(0.9999) * TAU;
        let steps = ((left.min(1.0) * 180.0).ceil() as usize).max(2);
        let mut pb = PathBuilder::new();
        pb.move_to(128.0, 128.0);
        for i in 0..=steps {
            let a = FRAC_PI_2 - sweep * i as f32 / steps as f32;
            pb.line_to(128.0 + a.cos() * 92.0, 128.0 + a.sin() * 92.0);
        }
        pb.close();
        g.fill(pb.finish(), tone(206.0, 70.0, 78.0, 1.0));
    }
    for i in 0..12 {
        let (from, w) = if i % 3 == 0 {
            (98.0, 11.0)
        } else {
            (106.0, 6.0)
        };
        hand(&mut g, FRAC_PI_2 - i as f32 / 12.0 * TAU, from, 114.0, w);
    }
    match clock_hand_angles(left, hour, minute) {
        (a, None) => hand(&mut g, a, 0.0, 90.0, 10.0),
        (h, Some(m)) => {
            hand(&mut g, h, 0.0, 56.0, 13.0);
            hand(&mut g, m, 0.0, 88.0, 9.0);
        }
    }
    g.oval(117.0, 117.0, 22.0, 22.0, ink());
    g.done()
}

// MARK: Shadow

/// The soft shadow on the floor (`Stage.swift`): black, thinning from the middle to the edge.
pub fn shadow_texture() -> (u32, u32, Vec<u8>) {
    const N: u32 = 64;
    let half = N as f32 / 2.0;
    let mut out = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let d = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half) / half;
            let a = if d < 0.5 {
                0.38 + (0.26 - 0.38) * d * 2.0
            } else {
                0.26 * (2.0 - d * 2.0).max(0.0)
            };
            out.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    (N, N, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(p: &(u32, u32, Vec<u8>), x: u32, y: u32) -> [u8; 4] {
        let i = ((y * p.0 + x) * 4) as usize;
        [p.2[i], p.2[i + 1], p.2[i + 2], p.2[i + 3]]
    }

    #[test]
    fn pages_are_upright_and_differ() {
        let (f, i, b) = (front_page(), inside_page(), back_page());
        for p in [&f, &i, &b] {
            assert_eq!((p.0, p.1, p.2.len()), (592, 768, 592 * 768 * 4));
            assert_eq!(at(p, 2, 2), [236, 230, 216, 255]);
        }
        assert!(f.2 != i.2 && i.2 != b.2 && f.2 != b.2);
        // The bar under the title is near the top.
        assert_eq!(at(&f, 300, 121), [66, 60, 66, 255]);
    }

    #[test]
    fn clock_shows_what_is_left_or_the_time() {
        let quarter = clock_face(Some(0.25), 0, 0);
        assert_eq!(at(&quarter, 168, 88), [206, 70, 78, 255]); // upper right
        assert_eq!(at(&quarter, 88, 88), [250, 246, 236, 255]); // upper left
        assert_eq!(at(&quarter, 0, 0)[3], 0);
        let three = clock_face(None, 15, 0);
        assert_eq!(at(&three, 170, 128), [66, 60, 66, 255]);
        assert_eq!(at(&three, 128, 60), [66, 60, 66, 255]);
        let (h, m) = clock_hand_angles(None, 3, 30);
        assert!((h - (FRAC_PI_2 - 3.5 / 12.0 * TAU)).abs() < 1e-5);
        assert!((m.unwrap() + FRAC_PI_2).abs() < 1e-5);
    }

    #[test]
    fn shadow_fades_out() {
        let s = shadow_texture();
        assert!(at(&s, 32, 32)[3] > 90 && at(&s, 0, 0)[3] == 0);
    }
}
