use tiny_skia::{
    FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point,
    RadialGradient, SpreadMode, Stroke, LineCap, LineJoin, Transform,
};

use crate::core::style::{EyeShape, Gender, Mouth, Style};

pub const FACE_SIZE: u32 = 768;

/// Everything the face can do. Drawn as clean vector shapes so it stays sharp at any size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expression {
    /// 0 is her usual half-lidded look, 1 is shut.
    pub lid: f32,
    /// Surprise.
    pub wide: f32,
    pub happy: bool,
    /// How far open.
    pub mouth: f32,
    pub smile: f32,
    /// -1..=1.
    pub gaze: [f32; 2],
}

impl Default for Expression {
    fn default() -> Self {
        Self {
            lid: 0.0,
            wide: 0.0,
            happy: false,
            mouth: 0.0,
            smile: 0.0,
            gaze: [0.0, 0.0],
        }
    }
}

impl Expression {
    /// Quantized cache key for face texture reuse.
    pub fn key(&self) -> (i32, i32, bool, i32, i32, i32, i32) {
        let q = |v: f32| (v * 100.0).round() as i32;
        (
            q(self.lid),
            q(self.wide),
            self.happy,
            q(self.mouth),
            q(self.smile),
            q(self.gaze[0]),
            q(self.gaze[1]),
        )
    }
}

/// Coordinate helper mapping Swift's bottom-up patch `x ∈ [-0.1, 0.1], y ∈ [0.75, 0.95]`
/// into tiny-skia's top-down pixel space `[0, 768] × [0, 768]`.
/// `Body.swift` assigns `uv = ((p.x + 0.1) / 0.2, 1.0 - (p.y - 0.75) / 0.2)`.
#[derive(Clone, Copy)]
struct FaceCtx {
    s: f32,
    mouth_y: f32,
    mouth_sx: f32,
    mouth_sy: f32,
    in_mouth: bool,
}

impl FaceCtx {
    fn new() -> Self {
        Self {
            s: FACE_SIZE as f32 / 0.2,
            mouth_y: 0.0,
            mouth_sx: 1.0,
            mouth_sy: 1.0,
            in_mouth: false,
        }
    }

    fn pt(&self, x: f32, y: f32) -> (f32, f32) {
        let (mx, my) = if self.in_mouth {
            (x * self.mouth_sx, self.mouth_y + (y - 0.7950) * self.mouth_sy)
        } else {
            (x, y)
        };
        ((mx + 0.1) * self.s, (0.95 - my) * self.s)
    }

    fn stroke_w(&self, w: f32) -> f32 {
        w * self.s
    }
}

fn color(r: f32, g: f32, b: f32, a: f32) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba(r / 255.0, g / 255.0, b / 255.0, a.clamp(0.0, 1.0))
        .unwrap_or(tiny_skia::Color::TRANSPARENT)
}

fn tone(c: [f32; 3], a: f32) -> tiny_skia::Color {
    color(c[0], c[1], c[2], a)
}

fn line(
    pm: &mut Pixmap,
    ctx: &FaceCtx,
    mask: Option<&Mask>,
    a: (f32, f32),
    c: (f32, f32),
    b: (f32, f32),
    width: f32,
    col: tiny_skia::Color,
) {
    let mut pb = PathBuilder::new();
    let (ax, ay) = ctx.pt(a.0, a.1);
    let (cx, cy) = ctx.pt(c.0, c.1);
    let (bx, by) = ctx.pt(b.0, b.1);
    pb.move_to(ax, ay);
    pb.quad_to(cx, cy, bx, by);
    let Some(path) = pb.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color(col);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: ctx.stroke_w(width),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), mask);
}

fn brush(
    pm: &mut Pixmap,
    ctx: &FaceCtx,
    a: (f32, f32),
    c: (f32, f32),
    b: (f32, f32),
    width: f32,
    col: tiny_skia::Color,
) {
    let mut pb = PathBuilder::new();
    let (ax, ay) = ctx.pt(a.0, a.1);
    let (c1x, c1y) = ctx.pt(c.0, c.1 + width);
    let (bx, by) = ctx.pt(b.0, b.1);
    let (c2x, c2y) = ctx.pt(c.0, c.1 - width);
    pb.move_to(ax, ay);
    pb.quad_to(c1x, c1y, bx, by);
    pb.quad_to(c2x, c2y, ax, ay);
    pb.close();
    let Some(path) = pb.finish() else { return };
    let mut paint = Paint::default();
    paint.set_color(col);
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    let stroke = Stroke {
        width: ctx.stroke_w(0.0008),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

fn rounded_rect_path(ctx: &FaceCtx, x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) -> Option<Path> {
    let (x0, y1) = ctx.pt(x, y);
    let (x1, y0) = ctx.pt(x + w, y + h);
    let rx_px = (rx * ctx.s).min((x1 - x0) * 0.5).max(0.0);
    let ry_px = (ry * ctx.s).min((y1 - y0) * 0.5).max(0.0);
    const K: f32 = 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(x0 + rx_px, y0);
    pb.line_to(x1 - rx_px, y0);
    pb.cubic_to(x1 - rx_px * (1.0 - K), y0, x1, y0 + ry_px * (1.0 - K), x1, y0 + ry_px);
    pb.line_to(x1, y1 - ry_px);
    pb.cubic_to(x1, y1 - ry_px * (1.0 - K), x1 - rx_px * (1.0 - K), y1, x1 - rx_px, y1);
    pb.line_to(x0 + rx_px, y1);
    pb.cubic_to(x0 + rx_px * (1.0 - K), y1, x0, y1 - ry_px * (1.0 - K), x0, y1 - ry_px);
    pb.line_to(x0, y0 + ry_px);
    pb.cubic_to(x0, y0 + ry_px * (1.0 - K), x0 + rx_px * (1.0 - K), y0, x0 + rx_px, y0);
    pb.close();
    pb.finish()
}

fn ellipse_path(ctx: &FaceCtx, cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    let (px, py) = ctx.pt(cx, cy);
    PathBuilder::from_oval(tiny_skia::Rect::from_ltrb(
        px - rx * ctx.s,
        py - ry * ctx.s,
        px + rx * ctx.s,
        py + ry * ctx.s,
    )?)
}

fn fill_rect(pm: &mut Pixmap, ctx: &FaceCtx, mask: Option<&Mask>, x: f32, y: f32, w: f32, h: f32, col: tiny_skia::Color) {
    let (x0, y1) = ctx.pt(x, y);
    let (x1, y0) = ctx.pt(x + w, y + h);
    let Some(rect) = tiny_skia::Rect::from_ltrb(x0, y0, x1, y1) else { return };
    let mut paint = Paint::default();
    paint.set_color(col);
    paint.anti_alias = true;
    pm.fill_rect(rect, &paint, Transform::identity(), mask);
}

fn fill_ellipse(pm: &mut Pixmap, ctx: &FaceCtx, mask: Option<&Mask>, x: f32, y: f32, w: f32, h: f32, col: tiny_skia::Color) {
    let Some(path) = ellipse_path(ctx, x + w * 0.5, y + h * 0.5, w * 0.5, h * 0.5) else { return };
    let mut paint = Paint::default();
    paint.set_color(col);
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), mask);
}

fn stroke_ellipse(pm: &mut Pixmap, ctx: &FaceCtx, x: f32, y: f32, w: f32, h: f32, width: f32, col: tiny_skia::Color) {
    let Some(path) = ellipse_path(ctx, x + w * 0.5, y + h * 0.5, w * 0.5, h * 0.5) else { return };
    let mut paint = Paint::default();
    paint.set_color(col);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: ctx.stroke_w(width),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

/// Returns `FACE_SIZE * FACE_SIZE * 4` straight-alpha RGBA8 bytes (sRGB).
pub fn draw(e: &Expression, style: &Style) -> Vec<u8> {
    let mut pm = Pixmap::new(FACE_SIZE, FACE_SIZE).expect("face pixmap");
    let mut ctx = FaceCtx::new();
    let man = style.gender == Gender::Male;
    let ink = color(38.0, 28.0, 28.0, 1.0);
    let form = style.eyes.form();
    let (iris, rim) = style.eye_colour.tones();
    let lifted = style.brows.lift();

    // Base skin fill.
    pm.fill(color(236.0, 220.0, 208.0, 1.0));

    // Shade cast by the fringe (y=0.902..0.872, draws before start location).
    {
        let (_, y_start) = ctx.pt(0.0, 0.902);
        let (_, y_end) = ctx.pt(0.0, 0.872);
        let stops = vec![
            GradientStop::new(0.0, color(196.0, 160.0, 154.0, 0.55)),
            GradientStop::new(1.0, color(196.0, 160.0, 154.0, 0.0)),
        ];
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(0.0, y_start),
            Point::from_xy(0.0, y_end),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint {
                shader,
                anti_alias: true,
                ..Paint::default()
            };
            // Cover y from top of image (0.95) down to 0.872.
            let (_, y_top) = ctx.pt(0.0, 0.95);
            if let Some(rect) = tiny_skia::Rect::from_ltrb(0.0, y_top, FACE_SIZE as f32, y_end) {
                pm.fill_rect(rect, &paint, Transform::identity(), None);
            }
            paint.shader = tiny_skia::Shader::SolidColor(color(0.0, 0.0, 0.0, 0.0));
        }
    }

    // Faint flush on the cheeks (radial ellipse scaled y by 0.58).
    for side in [-1.0f32, 1.0f32] {
        let (cx, cy) = ctx.pt(side * 0.046, 0.8190);
        let r_px = 0.0185 * ctx.s;
        let stops = vec![
            GradientStop::new(0.0, color(226.0, 150.0, 142.0, if man { 0.08 } else { 0.34 })),
            GradientStop::new(1.0, color(226.0, 150.0, 142.0, 0.0)),
        ];
        if let Some(shader) = RadialGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(0.0, 0.0),
            r_px,
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let tf = Transform::from_scale(1.0, 0.58).post_translate(cx, cy);
            let paint = Paint {
                shader,
                anti_alias: true,
                ..Paint::default()
            };
            if let Some(path) = PathBuilder::from_circle(0.0, 0.0, r_px) {
                pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
            }
        }
    }

    // Eyes and brows.
    for side in [-1.0f32, 1.0f32] {
        let cx = side * 0.0425;
        let low = 0.8362f32;
        let at = |o: f32, y: f32| (cx + side * o, y);
        let top = if man { 0.8545 } else { 0.8600 } + form.tall + e.wide * 0.005;
        let shut = if e.happy {
            1.0
        } else {
            e.lid.max(form.droop * (1.0 - e.wide.min(1.0)))
        };

        // Tired shadow underneath.
        for i in 0..9 {
            let k = i as f32 / 8.0;
            line(
                &mut pm,
                &ctx,
                None,
                at(-0.011 - 0.003 * k, low),
                at(0.002, low - 0.0065),
                at(0.018 + 0.002 * k, low - 0.0005),
                0.0012 + 0.0062 * k,
                color(118.0, 84.0, 76.0, if man { 0.05 } else { 0.10 } * form.tired),
            );
        }
        for i in 0..4 {
            let d = i as f32 * 0.0016;
            brush(
                &mut pm,
                &ctx,
                at(-0.013 + d * 1.2, low + 0.0010 - d),
                at(0.002, low - 0.0056 - d),
                at(0.020 - d * 1.4, low + 0.0004 - d),
                0.0006,
                color(84.0, 58.0, 54.0, if man { 0.15 } else { 0.55 } * form.tired),
            );
        }

        if style.eyes == EyeShape::Dots && shut < 0.95 {
            let tall = 0.0150 * (1.0 - shut * 0.8) + e.wide * 0.003;
            let ex = cx - side * 0.004 + e.gaze[0] * 0.004;
            let ey = 0.8470 + e.gaze[1] * 0.003;
            fill_ellipse(&mut pm, &ctx, None, ex - 0.0062, ey - tall, 0.0124, tall * 2.0, ink);
            fill_ellipse(
                &mut pm,
                &ctx,
                None,
                ex - 0.0034,
                ey + tall * 0.30,
                0.0036,
                tall * 0.36,
                color(255.0, 252.0, 250.0, 0.9),
            );
        } else if shut < 0.95 {
            let lid = top - (top - low - 0.002) * shut;
            let arch = 0.0118 * (1.0 - shut);
            let inner = at(-0.0200, lid - 0.0012);
            let slant = form.tilt * (1.0 - shut);
            let outer = at(0.0260, lid - 0.0012 - 0.0060 * (1.0 - shut) + slant);
            let peak = at(0.0, lid + arch);

            let mut pb = PathBuilder::new();
            let (ix0, iy0) = ctx.pt(inner.0, inner.1);
            let (px0, py0) = ctx.pt(peak.0, peak.1);
            let (ox0, oy0) = ctx.pt(outer.0, outer.1);
            let (c1x, c1y) = ctx.pt(cx + side * 0.021, low - 0.0050 + slant * 0.45);
            let (c2x, c2y) = ctx.pt(cx - side * 0.014, low - 0.0050);
            pb.move_to(ix0, iy0);
            pb.quad_to(px0, py0, ox0, oy0);
            pb.cubic_to(c1x, c1y, c2x, c2y, ix0, iy0);
            pb.close();
            if let Some(eye_path) = pb.finish() {
                let mut eye_mask = Mask::new(FACE_SIZE, FACE_SIZE).expect("eye mask");
                eye_mask.fill_path(&eye_path, FillRule::Winding, true, Transform::identity());

                fill_rect(&mut pm, &ctx, Some(&eye_mask), cx - 0.03, 0.80, 0.06, 0.08, color(250.0, 246.0, 243.0, 1.0));

                let ix = cx - side * 0.0012 + e.gaze[0] * 0.0052;
                let iy = 0.8508 + e.gaze[1] * 0.003 + e.wide * 0.002;
                let bx = ix - 0.0138 * form.iris;
                let by = iy - 0.0128 * form.iris;
                let bw = 0.0276 * form.iris;
                let bh = 0.034 * form.iris;
                let crx = 0.0137 * form.iris;
                let cry = 0.0165 * form.iris;

                if let Some(ball_path) = rounded_rect_path(&ctx, bx, by, bw, bh, crx, cry) {
                    let mut p = Paint::default();
                    p.set_color(tone(rim, 1.0));
                    p.anti_alias = true;
                    pm.fill_path(&ball_path, &p, FillRule::Winding, Transform::identity(), Some(&eye_mask));
                }

                // Inner iris clipped to eye AND inner rounded rect.
                let inset = 0.0024;
                if let Some(inner_path) = rounded_rect_path(
                    &ctx,
                    bx + inset,
                    by + inset,
                    bw - inset * 2.0,
                    bh - inset * 2.0,
                    crx - inset,
                    cry - inset,
                ) {
                    let mut iris_mask = Mask::new(FACE_SIZE, FACE_SIZE).expect("iris mask");
                    iris_mask.fill_path(&inner_path, FillRule::Winding, true, Transform::identity());
                    iris_mask.intersect_path(&eye_path, FillRule::Winding, true, Transform::identity());

                    let (gx, gy0) = ctx.pt(ix, by);
                    let (_, gy1) = ctx.pt(ix, lid + 0.002);
                    let stops = vec![
                        GradientStop::new(0.0, tone(iris[0], 1.0)),
                        GradientStop::new(0.5, tone(iris[1], 1.0)),
                        GradientStop::new(1.0, tone(iris[2], 1.0)),
                    ];
                    if let Some(shader) = LinearGradient::new(
                        Point::from_xy(gx, gy0),
                        Point::from_xy(gx, gy1),
                        stops,
                        SpreadMode::Pad,
                        Transform::identity(),
                    ) {
                        let p = Paint {
                            shader,
                            anti_alias: true,
                            ..Paint::default()
                        };
                        pm.fill_path(&inner_path, &p, FillRule::Winding, Transform::identity(), Some(&iris_mask));
                    }
                    let pupil_col = [iris[2][0] - 4.0, iris[2][1] - 4.0, iris[2][2] - 4.0];
                    fill_ellipse(&mut pm, &ctx, Some(&iris_mask), ix - 0.006, iy - 0.004, 0.012, 0.014, tone(pupil_col, 0.4));
                }

                // Soft glow low in iris + small catchlight.
                let glow_col = [iris[0][0] + 46.0, iris[0][1] + 46.0, iris[0][2] + 46.0];
                fill_ellipse(&mut pm, &ctx, Some(&eye_mask), ix - 0.0066, by + 0.0032, 0.0132, 0.0062, tone(glow_col, 0.45));
                let cl_y = (iy + 0.0052).min(lid + arch * 0.4 - 0.0062);
                fill_ellipse(&mut pm, &ctx, Some(&eye_mask), ix - 0.0078, cl_y, 0.0040, 0.0050, color(255.0, 252.0, 250.0, 0.82));

                // Lid shadow inside eye.
                line(
                    &mut pm,
                    &ctx,
                    Some(&eye_mask),
                    at(-0.0200, lid - 0.0035),
                    at(0.0, lid + arch - 0.0030),
                    at(0.0260, lid - 0.0095 + slant),
                    0.0050,
                    color(60.0, 48.0, 58.0, 0.26),
                );
            }

            brush(&mut pm, &ctx, inner, peak, outer, if man { 0.0046 } else { 0.0064 }, ink);
            brush(
                &mut pm,
                &ctx,
                at(0.004, lid + arch * 0.46),
                at(0.017, lid + arch * 0.42),
                at(0.0285, lid - 0.0070 * (1.0 - shut) + slant * 1.25),
                if man { 0.0018 } else { 0.0046 },
                ink,
            );
            brush(&mut pm, &ctx, at(-0.0215, lid + 0.0012), at(-0.017, lid + 0.0020), at(-0.012, lid + 0.0030), 0.0010, ink);
            brush(
                &mut pm,
                &ctx,
                at(0.0245, lid - 0.0030 * (1.0 - shut) + slant),
                at(0.0265, lid - 0.0090 * (1.0 - shut) + slant),
                at(0.0255, lid - 0.0150 * (1.0 - shut) + slant * 0.5),
                0.0006,
                color(70.0, 50.0, 48.0, 1.0),
            );
            brush(
                &mut pm,
                &ctx,
                at(0.008, low + 0.0010),
                at(0.015, low + 0.0014),
                at(0.021, low + 0.0055),
                0.0004,
                color(80.0, 60.0, 58.0, 0.7),
            );
            brush(
                &mut pm,
                &ctx,
                at(-0.008, top + 0.0108),
                at(0.004, top + 0.0136),
                at(0.016, top + 0.0108),
                0.0006,
                color(140.0, 108.0, 100.0, 0.8),
            );
        } else if e.happy {
            brush(&mut pm, &ctx, at(-0.020, 0.8430), at(0.0, 0.8690), at(0.022, 0.8430), 0.0034, ink);
        } else {
            brush(&mut pm, &ctx, at(-0.020, 0.8450), at(0.0, 0.8330), at(0.0255, 0.8440), 0.0034, ink);
        }

        // Brows.
        let lift = if man { 0.8765 } else { 0.8895 } + e.wide * 0.004;
        brush(
            &mut pm,
            &ctx,
            at(-0.018, lift + 0.0006 + lifted),
            at(0.002, lift + 0.0040 + lifted * 0.5),
            at(0.022, lift + if man { 0.0002 } else { -0.0022 }),
            if man { 0.0036 } else { 0.0011 },
            if man { color(64.0, 46.0, 40.0, 1.0) } else { color(74.0, 62.0, 58.0, 1.0) },
        );
    }

    // Nose.
    if man {
        line(&mut pm, &ctx, None, (-0.0010, 0.8330), (-0.0050, 0.8215), (-0.0014, 0.8180), 0.0022, color(196.0, 150.0, 138.0, 0.5));
    } else {
        line(&mut pm, &ctx, None, (-0.0012, 0.8245), (-0.0040, 0.8205), (-0.0014, 0.8185), 0.0016, color(196.0, 150.0, 138.0, 0.5));
    }
    brush(&mut pm, &ctx, (-0.0012, 0.8205), (-0.0026, 0.8180), (-0.0002, 0.8160), 0.0008, color(84.0, 58.0, 54.0, 1.0));

    // Mouth.
    ctx.in_mouth = true;
    ctx.mouth_y = if man { 0.7990 } else { 0.8005 };
    ctx.mouth_sx = if man { 1.12 } else { 0.90 };
    ctx.mouth_sy = if man { 1.0 } else { 0.90 };
    if e.mouth > 0.08 {
        let h = 0.0035 + e.mouth * 0.010;
        let w = 0.0085 + (e.mouth - 1.0).max(0.0) * 0.0015;
        fill_ellipse(&mut pm, &ctx, None, -w, 0.7950 - h * 0.6, w * 2.0, h, color(150.0, 78.0, 80.0, 1.0));
        stroke_ellipse(&mut pm, &ctx, -w, 0.7950 - h * 0.6, w * 2.0, h, 0.0013, ink);
    } else {
        let bend = 0.0014 - e.smile * 0.0075;
        let smiling = e.smile > 0.2;
        if style.mouth == Mouth::Grin || (style.mouth == Mouth::Smirk && smiling) {
            let up = if smiling { 0.0022 } else { 0.0006 };
            let mut pb = PathBuilder::new();
            let (x0, y0) = ctx.pt(-0.0165, 0.7965 + up);
            let (x1, y1) = ctx.pt(0.0175, 0.7980 + up);
            let (c1x, c1y) = ctx.pt(0.001, 0.7925);
            let (c2x, c2y) = ctx.pt(0.002, 0.7815 - up);
            pb.move_to(x0, y0);
            pb.quad_to(c1x, c1y, x1, y1);
            pb.quad_to(c2x, c2y, x0, y0);
            pb.close();
            if let Some(grin) = pb.finish() {
                let mut p = Paint::default();
                p.set_color(color(250.0, 244.0, 238.0, 1.0));
                p.anti_alias = true;
                pm.fill_path(&grin, &p, FillRule::Winding, Transform::identity(), None);
                let mut mask = Mask::new(FACE_SIZE, FACE_SIZE).expect("grin mask");
                mask.fill_path(&grin, FillRule::Winding, true, Transform::identity());
                for i in -3..=3 {
                    let gx = i as f32 * 0.0042;
                    line(&mut pm, &ctx, Some(&mask), (gx, 0.800), (gx, 0.793), (gx, 0.784), 0.0005, color(150.0, 120.0, 114.0, 0.6));
                }
                p.set_color(ink);
                let st = Stroke {
                    width: ctx.stroke_w(0.0012),
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Stroke::default()
                };
                pm.stroke_path(&grin, &p, &st, Transform::identity(), None);
            }
        } else if style.mouth == Mouth::Smirk {
            brush(&mut pm, &ctx, (-0.0165, 0.7955), (0.001, 0.7885), (0.0175, 0.7990), 0.0009, color(70.0, 44.0, 44.0, 1.0));
            brush(&mut pm, &ctx, (0.0165, 0.8005), (0.0185, 0.7995), (0.0188, 0.7970), 0.0004, color(70.0, 44.0, 44.0, 1.0));
        } else if style.mouth == Mouth::Frown && !smiling {
            brush(&mut pm, &ctx, (-0.0115, 0.7915), (0.0, 0.7995), (0.0115, 0.7915), 0.0008, color(84.0, 56.0, 52.0, 1.0));
        } else if style.mouth == Mouth::Small && !smiling {
            brush(&mut pm, &ctx, (-0.0070, 0.7940), (0.0, 0.7962), (0.0070, 0.7940), 0.0007, color(84.0, 56.0, 52.0, 1.0));
        } else if style.mouth == Mouth::Cat {
            for s in [-1.0f32, 1.0f32] {
                brush(&mut pm, &ctx, (0.0, 0.7962), (s * 0.0052, 0.7886 - e.smile * 0.0012), (s * 0.0108, 0.7968), 0.0007, color(84.0, 56.0, 52.0, 1.0));
            }
        } else if style.mouth == Mouth::Smile && !smiling {
            brush(&mut pm, &ctx, (-0.0108, 0.7962), (0.0, 0.7912), (0.0108, 0.7962), 0.0007, color(84.0, 56.0, 52.0, 1.0));
        } else if smiling {
            brush(&mut pm, &ctx, (-0.0105, 0.7950 - bend * 0.3), (0.0, 0.7950 + bend), (0.0105, 0.7950 - bend * 0.3), 0.0007, color(84.0, 56.0, 52.0, 1.0));
        } else {
            // At rest the line breaks in the middle, turning down a little at the corners.
            brush(&mut pm, &ctx, (-0.0112, 0.7938), (-0.0070, 0.7958), (-0.0024, 0.7950), 0.0007, color(84.0, 56.0, 52.0, 1.0));
            brush(&mut pm, &ctx, (0.0024, 0.7950), (0.0065, 0.7958), (0.0104, 0.7938), 0.0007, color(84.0, 56.0, 52.0, 1.0));
        }
    }
    if style.plaster {
        // Flattened to suit the slope of her cheek, so it keeps its shape from the side too.
        let across = glam::Vec3::new(1.0, 0.0, -0.80);
        let up = glam::Vec3::new(0.0, 1.0, 0.25);
        let n = across.cross(up).normalize();
        let e = across.normalize();
        let f = n.cross(e);
        // Bottom-up face coordinates -> top-down tiny-skia coordinates:
        // x_px = (x + 0.1) * s, y_px = (0.95 - y) * s.
        // Local (lx, ly) -> face: (0.0390, 0.8060) + rot(-0.65)(lx, ly) transformed by [e.xy, f.xy].
        let s = FACE_SIZE as f32 / 0.2;
        let ang = -0.65f32;
        let (sa, ca) = ang.sin_cos();
        let local_to_px = |lx: f32, ly: f32| -> (f32, f32) {
            let rx = lx * ca - ly * sa;
            let ry = lx * sa + ly * ca;
            let fx = 0.0390 + e.x * rx + f.x * ry;
            let fy = 0.8060 + e.y * rx + f.y * ry;
            ((fx + 0.1) * s, (0.95 - fy) * s)
        };
        let build_rounded = |hx: f32, hy: f32, r: f32| {
            let mut pb = PathBuilder::new();
            let k = r * 0.5522848;
            let p = |x: f32, y: f32| local_to_px(x, y);
            let (x0, y0) = p(-hx + r, -hy);
            pb.move_to(x0, y0);
            let (x, y) = p(hx - r, -hy);
            pb.line_to(x, y);
            let (c1x, c1y) = p(hx - r + k, -hy);
            let (c2x, c2y) = p(hx, -hy + r - k);
            let (ex, ey) = p(hx, -hy + r);
            pb.cubic_to(c1x, c1y, c2x, c2y, ex, ey);
            let (x, y) = p(hx, hy - r);
            pb.line_to(x, y);
            let (c1x, c1y) = p(hx, hy - r + k);
            let (c2x, c2y) = p(hx - r + k, hy);
            let (ex, ey) = p(hx - r, hy);
            pb.cubic_to(c1x, c1y, c2x, c2y, ex, ey);
            let (x, y) = p(-hx + r, hy);
            pb.line_to(x, y);
            let (c1x, c1y) = p(-hx + r - k, hy);
            let (c2x, c2y) = p(-hx, hy - r + k);
            let (ex, ey) = p(-hx, hy - r);
            pb.cubic_to(c1x, c1y, c2x, c2y, ex, ey);
            let (x, y) = p(-hx, -hy + r);
            pb.line_to(x, y);
            let (c1x, c1y) = p(-hx, -hy + r - k);
            let (c2x, c2y) = p(-hx + r - k, -hy);
            let (ex, ey) = p(-hx + r, -hy);
            pb.cubic_to(c1x, c1y, c2x, c2y, ex, ey);
            pb.close();
            pb.finish()
        };
        if let Some(strip) = build_rounded(0.0115, 0.0056, 0.003) {
            let mut p = Paint::default();
            p.set_color(color(214.0, 170.0, 140.0, 1.0));
            p.anti_alias = true;
            pm.fill_path(&strip, &p, FillRule::Winding, Transform::identity(), None);
            let mut pad = PathBuilder::new();
            let (ax, ay) = local_to_px(-0.0044, -0.0052);
            let (bx, by) = local_to_px(0.0044, -0.0052);
            let (cx, cy) = local_to_px(0.0044, 0.0052);
            let (dx, dy) = local_to_px(-0.0044, 0.0052);
            pad.move_to(ax, ay);
            pad.line_to(bx, by);
            pad.line_to(cx, cy);
            pad.line_to(dx, dy);
            pad.close();
            if let Some(pad_path) = pad.finish() {
                p.set_color(color(232.0, 200.0, 174.0, 1.0));
                pm.fill_path(&pad_path, &p, FillRule::Winding, Transform::identity(), None);
            }
            p.set_color(color(96.0, 62.0, 54.0, 1.0));
            let st = Stroke {
                width: ctx.stroke_w(0.0009),
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pm.stroke_path(&strip, &p, &st, Transform::identity(), None);
        }
    }
    pm.data().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_768_rgba_with_features() {
        let px = draw(&Expression::default(), &Style::sailor());
        assert_eq!(px.len(), (FACE_SIZE * FACE_SIZE * 4) as usize);
        // Bottom-left corner (uv = 0, 1 = y = 0.75) should be plain skin (236, 220, 208, 255)
        let bl = ((FACE_SIZE - 1) * FACE_SIZE * 4) as usize;
        assert_eq!(&px[bl..bl + 4], &[236, 220, 208, 255]);
        // Top-left corner (y = 0.95) has the cast fringe shadow over skin
        assert!(px[0] < 236 && px[1] < 220 && px[3] == 255);
        // There should be dark ink pixels from eyes/brows/mouth
        let dark = px
            .chunks_exact(4)
            .filter(|p| p[0] < 60 && p[1] < 50 && p[2] < 50)
            .count();
        assert!(dark > 500, "expected eye/brow/mouth ink pixels, got {dark}");
        // Eye region should contain white sclera and bluish-slate iris
        let sclera = px
            .chunks_exact(4)
            .filter(|p| p[0] > 245 && p[1] > 240 && p[2] > 238)
            .count();
        assert!(sclera > 500, "expected sclera pixels, got {sclera}");
    }
}
