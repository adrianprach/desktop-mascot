//! What the welcome, settings and customise windows share: the pictures of everyone, the colours of the room behind them, the
//! speech bubble and the controls (port of `Room.swift`).

use std::io::BufReader;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, OnceLock};

use glam::Vec2;
use rune::render::Gpu;
use rune::tok::Family;
use rune::{
    Align, Color, Cursor, El, HasPopup, Pixels, PopupMenu, SurfaceFit, TextStyle, Tx, col, el, row,
    text,
};

use crate::core::ledges::Rect;
use crate::core::mascot::Mascot;
use crate::core::mesh::V3;
use crate::core::pose::Mode;
use crate::core::stage::SceneStage;
use crate::core::style::{Gender, Look, Style};
use crate::platform::screens;
use crate::render::stage::GpuStage;

// MARK: Portraits

/// Body heights shown, how far under the floor it starts, and width over height (`Portrait` in `Room.swift`).
pub const TALL: f32 = 1.35;
pub const BELOW: f32 = 0.08;
pub const SHAPE: f32 = 25.0 / 26.0;
const PICTURE: (u32, u32) = (1200, 1248);

type Then = Box<dyn FnOnce(Pixels) + Send>;

enum Job {
    /// The picture of one of the cast, from its file or drawn when there is none.
    Cast {
        look: Look,
        waving: bool,
        factor: u32,
        into: Pixels,
    },
    /// A look the user put together, for which there is no file.
    Style {
        style: Style,
        factor: u32,
        then: Then,
    },
    /// Answers once everything asked for before it is done.
    Settle(Sender<()>),
}

struct Shelved {
    look: Look,
    waving: bool,
    factor: u32,
    pixels: Pixels,
}

static SHELF: Mutex<Vec<Shelved>> = Mutex::new(Vec::new());

fn shelf() -> MutexGuard<'static, Vec<Shelved>> {
    SHELF.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reading and drawing pictures takes tens of milliseconds each, so one thread does it for all windows.
fn painter() -> &'static Sender<Job> {
    static PAINTER: OnceLock<Sender<Job>> = OnceLock::new();
    PAINTER.get_or_init(|| {
        let (tx, rx) = channel();
        let started = std::thread::Builder::new()
            .name("openwaifu-portraits".into())
            .stack_size(8 << 20)
            .spawn(move || paint_all(rx));
        if let Err(e) = started {
            eprintln!("no thread for the portraits: {e}");
        }
        tx
    })
}

fn paint_all(jobs: Receiver<Job>) {
    let mut studio: Option<Studio> = None;
    while let Ok(job) = jobs.recv() {
        match job {
            Job::Cast {
                look,
                waving,
                factor,
                into,
            } => {
                let picture = portrait_files(look, waving)
                    .iter()
                    .find_map(|p| read_png(p))
                    .or_else(|| draw(&mut studio, look.style(), waving));
                if let Some((w, h, rgba)) = picture {
                    let (w, h, rgba) = tidy(w, h, &rgba, factor);
                    into.set(w, h, rgba);
                }
            }
            Job::Style {
                style,
                factor,
                then,
            } => {
                if let Some((w, h, rgba)) = draw(&mut studio, style, false) {
                    let (w, h, rgba) = tidy(w, h, &rgba, factor);
                    then(Pixels::from_rgba(w, h, rgba));
                }
            }
            Job::Settle(done) => {
                let _ = done.send(());
            }
        }
    }
}

/// Next to the program first, then where `--pictures` puts them by default.
fn portrait_files(look: Look, waving: bool) -> Vec<PathBuf> {
    let name = format!(
        "{}-{}.png",
        if waving { "wave" } else { "stand" },
        look.raw()
    );
    let mut files = Vec::with_capacity(2);
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        files.push(dir.join("portraits").join(&name));
    }
    files.push(Path::new("openwaifu").join("portraits").join(&name));
    files
}

fn read_png(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let file = std::fs::File::open(path).ok()?;
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut rgba).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    rgba.truncate(info.buffer_size());
    Some((info.width, info.height, rgba))
}

/// A device of its own, so drawing never waits for a window or holds one up.
struct Studio {
    gpu: Gpu,
    stage: Option<GpuStage>,
}

fn draw(studio: &mut Option<Studio>, style: Style, waving: bool) -> Option<(u32, u32, Vec<u8>)> {
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        let studio = studio.get_or_insert_with(|| {
            rune::gpu::register_wgsl_compiler();
            Studio {
                gpu: Gpu::new(Gpu::instance(), None),
                stage: None,
            }
        });
        studio.portrait(style, waving)
    }));
    match drawn {
        Ok(rgba) => Some((PICTURE.0, PICTURE.1, rgba)),
        Err(_) => {
            *studio = None;
            None
        }
    }
}

impl Studio {
    /// The same picture `--pictures` saves: a second of standing, and one more of waving.
    fn portrait(&mut self, style: Style, waving: bool) -> Vec<u8> {
        let floor = -30000.0;
        let mut stage = SceneStage::new(style);
        stage.shadow_hidden = true;
        stage.frame(BELOW, TALL);
        let mut mascot = Mascot::new(stage);
        mascot.height = 700.0;
        mascot.chatty = false;
        let area = Rect::new(-32000.0, floor, 9000.0, 1500.0);
        mascot.place(Vec2::new(-28000.0, floor), false);
        // Straight ahead.
        let pointer = Vec2::new(mascot.feet.x, floor + 560.0);
        for _ in 0..30 {
            mascot.tick(1.0 / 30.0, pointer, area);
        }
        if waving {
            mascot.perform(Mode::Wave);
            for _ in 0..30 {
                mascot.tick(1.0 / 30.0, pointer, area);
            }
        }
        mascot.stage.frame(BELOW, TALL);
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        self.stage
            .get_or_insert_with(|| {
                GpuStage::new(device, queue, &mut mascot.stage, PICTURE.0, PICTURE.1)
            })
            .capture_rgba(device, queue, &mut mascot.stage)
    }
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Makes a picture `factor` times smaller, with straight alpha. The stage draws colours already multiplied by their alpha and
/// the saved files keep them so, but Rune wants them straight; as they are, every outline would get a dark fringe. A file that
/// is straight already is recognised by colours brighter than their alpha allows.
fn tidy(w: u32, h: u32, rgba: &[u8], factor: u32) -> (u32, u32, Vec<u8>) {
    let linear: Vec<f32> = (0..256).map(|i| to_linear(i as f32 / 255.0)).collect();
    let steps = 4095.0;
    let coded: Vec<u8> = (0..4096)
        .map(|i| (to_srgb(i as f32 / steps) * 255.0).round() as u8)
        .collect();
    let multiplied = rgba.chunks_exact(4).all(|p| {
        let bright = p[0].max(p[1]).max(p[2]);
        linear[bright as usize] <= f32::from(p[3]) / 255.0 + 0.02
    });

    let factor = factor.max(1);
    let (nw, nh) = (w / factor, h / factor);
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    let count = (factor * factor) as f32;
    for y in 0..nh {
        for x in 0..nw {
            let (mut sum, mut alpha) = ([0.0f32; 3], 0.0f32);
            for dy in 0..factor {
                for dx in 0..factor {
                    let at = (((y * factor + dy) * w + x * factor + dx) * 4) as usize;
                    let a = f32::from(rgba[at + 3]) / 255.0;
                    let weight = if multiplied { 1.0 } else { a };
                    for (k, s) in sum.iter_mut().enumerate() {
                        *s += linear[rgba[at + k] as usize] * weight;
                    }
                    alpha += a;
                }
            }
            if alpha <= 0.0 {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            for s in sum {
                out.push(coded[((s / alpha).clamp(0.0, 1.0) * steps).round() as usize]);
            }
            out.push((alpha / count * 255.0).round() as u8);
        }
    }
    (nw, nh, out)
}

/// How much smaller a picture can be and still be sharp for a body `unit` points tall.
fn factor_for(unit: f32) -> u32 {
    let shown = unit * TALL * screens::primary_screen().scale.max(1.0);
    ((PICTURE.1 as f32 / shown.max(1.0)) as u32).clamp(1, 4)
}

/// One of the cast, for a body `unit` points tall. Comes back at once and fills in when it is ready, which redraws whatever
/// shows it. Kept until [`forget_portraits`].
pub fn portrait(look: Look, waving: bool, unit: f32) -> Pixels {
    let factor = factor_for(unit);
    let mut shelf = shelf();
    if let Some(p) = shelf
        .iter()
        .find(|p| p.look == look && p.waving == waving && p.factor == factor)
    {
        return p.pixels.clone();
    }
    let pixels = Pixels::new();
    let _ = painter().send(Job::Cast {
        look,
        waving,
        factor,
        into: pixels.clone(),
    });
    shelf.push(Shelved {
        look,
        waving,
        factor,
        pixels: pixels.clone(),
    });
    pixels
}

/// Draws a look that has no file on the portrait thread and hands it to `then` there.
pub fn draw_style(style: Style, unit: f32, then: impl FnOnce(Pixels) + Send + 'static) {
    let _ = painter().send(Job::Style {
        style,
        factor: factor_for(unit),
        then: Box::new(then),
    });
}

/// Waits until every portrait asked for so far is there. For snapshots only; windows never wait.
pub fn settle_portraits() {
    let (tx, rx) = channel();
    if painter().send(Job::Settle(tx)).is_ok() {
        let _ = rx.recv();
    }
}

/// Lets go of the pictures, a few megabytes each, once a window that shows them closes.
pub fn forget_portraits() {
    shelf().clear();
}

// MARK: Colours

/// sRGB channels from 0 to 1, as the characters' colours are written. Rune's own are linear.
pub fn colour(c: V3) -> Color {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::srgb_u8(byte(c.x), byte(c.y), byte(c.z))
}

/// The warm room. These stay the same in dark mode on purpose.
pub struct Room;

impl Room {
    pub fn wall(look: Look) -> Color {
        colour(look.room().0)
    }
    pub fn floor(look: Look) -> Color {
        colour(look.room().1)
    }
    pub fn ink() -> Color {
        colour(V3::new(0.14, 0.10, 0.13))
    }
    pub fn paper() -> Color {
        colour(V3::new(1.0, 0.99, 0.97))
    }
    pub fn wine() -> Color {
        colour(V3::new(0.65, 0.20, 0.27))
    }
}

/// The colours of the plain parts of a window.
#[derive(Clone, Copy)]
pub struct Paint {
    pub back: Color,
    pub side: Color,
    pub card: Color,
    pub line: Color,
    pub text: Color,
    pub soft: Color,
    pub control: Color,
    pub track: Color,
    pub hover: Color,
    pub accent: Color,
    pub danger: Color,
}

impl Paint {
    pub fn new(dark: bool) -> Self {
        if dark {
            Paint {
                back: Color::srgb(0x201e1f),
                side: Color::srgb(0x1a1819),
                card: Color::srgb(0x2b292a),
                line: Color::WHITE.alpha(0.10),
                text: Color::srgb(0xf4f1f2),
                soft: Color::srgb(0xb8b2b4),
                control: Color::srgb(0x3a3738),
                track: Color::srgb(0x6c6668),
                hover: Color::WHITE.alpha(0.06),
                accent: Color::srgb(0xc44a5b),
                danger: Color::srgb(0xff8f9c),
            }
        } else {
            Paint {
                back: Color::srgb(0xf4f2f2),
                side: Color::srgb(0xeae6e7),
                card: Color::WHITE,
                line: Color::BLACK.alpha(0.09),
                text: Color::srgb(0x241a21),
                soft: Color::srgb(0x655b61),
                control: Color::srgb(0xece8e9),
                track: Color::srgb(0x8c8387),
                hover: Color::BLACK.alpha(0.04),
                accent: Room::wine(),
                danger: Color::srgb(0xa81c30),
            }
        }
    }

    /// Dark ink on paper whatever Windows is set to, for the welcome window.
    pub fn paper() -> Self {
        Paint {
            text: Room::ink(),
            soft: Room::ink().alpha(0.75),
            line: Room::ink().alpha(0.14),
            ..Paint::new(false)
        }
    }
}

// MARK: Text

/// The heavy, narrow face of the titles. Bahnschrift comes with Windows 10 and later.
pub fn display(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0)
        .family(Family::Named("Bahnschrift"))
        .variations("'wght' 700, 'wdth' 75")
        .lh((size * 1.12).round())
}

pub fn line(words: impl Into<String>, size: f32, weight: f32, c: Color) -> El {
    text(words.into())
        .font(TextStyle::new(size, weight))
        .color(c)
}

// MARK: Pieces

/// A portrait standing with its feet on a point.
pub fn figure(picture: &Pixels, unit: f32, feet: (f32, f32)) -> El {
    let h = unit * TALL;
    let w = h * SHAPE;
    el().absolute(feet.0 - w / 2.0, feet.1 + unit * BELOW - h)
        .size(w, h)
        .pixels_fit(picture, SurfaceFit::Fit)
        .a11y_hidden()
}

/// A line of speech whose lower edge sits on a point.
pub fn bubble(words: &str, foot: (f32, f32)) -> El {
    col()
        .absolute(foot.0 - 107.0, foot.1 - 120.0)
        .size(214.0, 120.0)
        .items_center()
        .justify_end()
        .a11y_hidden()
        .child(
            col()
                .max_w(214.0)
                .px(14.0)
                .py(9.0)
                .radius(14.0)
                .fill(Room::paper())
                .border(1.5, Room::ink())
                .child(
                    line(words, 14.0, 600.0, Room::ink())
                        .wrap()
                        .align(Align::Center),
                ),
        )
}

/// The large button of the welcome window, which Return presses.
pub fn paper_button<S: 'static>(
    key: &'static str,
    label: &str,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .h(44.0)
        .px(26.0)
        .center()
        .radius(10.0)
        .fill(Room::paper())
        .hover(Room::ink().alpha(0.05))
        .press(Room::ink().alpha(0.14))
        .cursor(Cursor::Pointer)
        .focusable(true)
        .default_button()
        .on_press(move |s: &mut S, tx: &mut Tx| press(s, tx))
        .child(line(label, 16.0, 600.0, Room::ink()).a11y_hidden())
}

/// How a [`pill_button`] looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pill {
    Plain,
    Main,
    Danger,
}

pub fn pill_button<S: 'static>(
    p: Paint,
    key: &'static str,
    label: &str,
    kind: Pill,
    enabled: bool,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let (fill, ink) = match kind {
        Pill::Plain => (p.control, p.text),
        Pill::Main => (p.accent, Color::WHITE),
        Pill::Danger => (p.control, p.danger),
    };
    let button = row()
        .key(key)
        .role("button")
        .label(label)
        .h(30.0)
        .px(14.0)
        .center()
        .radius(7.0)
        .fill(fill)
        .child(line(label, 13.0, 500.0, ink).a11y_hidden());
    if enabled {
        button
            .hover(p.text.alpha(0.06))
            .press(p.text.alpha(0.14))
            .focusable(true)
            .press_on_return()
            .on_press(move |s: &mut S, tx: &mut Tx| press(s, tx))
    } else {
        button.opacity(0.45).disabled(true)
    }
}

fn switch(p: Paint, on: bool) -> El {
    el().size(38.0, 20.0)
        .radius(10.0)
        .fill(if on { p.accent } else { p.track })
        .child(
            el().absolute(if on { 20.0 } else { 2.0 }, 2.0)
                .size(16.0, 16.0)
                .radius(8.0)
                .fill(Color::WHITE),
        )
}

/// A switch with its name and, under it, what it does. The whole row turns it.
pub fn toggle_row<S: 'static>(
    p: Paint,
    key: &'static str,
    title: &str,
    detail: Option<&str>,
    on: bool,
    set: impl Fn(&mut S, bool, &mut Tx) + 'static,
) -> El {
    let label = match detail {
        Some(d) => format!("{title}. {d}"),
        None => title.to_string(),
    };
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(3.0)
        .a11y_hidden()
        .child(line(title, 13.5, 500.0, p.text).wrap());
    if let Some(d) = detail {
        words = words.child(line(d, 12.0, 400.0, p.soft).wrap());
    }
    row()
        .key(key)
        .role("switch")
        .label(label)
        .checked(on)
        .w_full()
        .gap(14.0)
        .items_center()
        .focusable(true)
        .press_on_return()
        .on_press(move |s: &mut S, tx: &mut Tx| set(s, !on, tx))
        .child(words)
        .child(switch(p, on).a11y_hidden())
}

/// A few choices side by side.
pub fn segmented<S: 'static>(
    p: Paint,
    key: &'static str,
    label: &str,
    choices: &[&'static str],
    chosen: Option<usize>,
    pick: impl Fn(&mut S, usize, &mut Tx) + 'static,
) -> El {
    let pick = Rc::new(pick);
    let mut bar = row()
        .key(key)
        .role("radiogroup")
        .label(label)
        .h(30.0)
        .padding(2.0)
        .gap(2.0)
        .radius(8.0)
        .fill(p.control);
    for (i, &name) in choices.iter().enumerate() {
        let on = chosen == Some(i);
        let pick = Rc::clone(&pick);
        let mut part = row()
            .key(format!("{key}-{i}"))
            .role("radio")
            .label(name)
            .checked(on)
            .grow(1.0)
            .h_full()
            .px(12.0)
            .center()
            .radius(6.0)
            .focusable(true)
            .press_on_return()
            .on_press(move |s: &mut S, tx: &mut Tx| pick(s, i, tx))
            .child(
                line(
                    name,
                    13.0,
                    if on { 600.0 } else { 450.0 },
                    if on { Color::WHITE } else { p.text },
                )
                .a11y_hidden(),
            );
        part = if on {
            part.fill(p.accent)
        } else {
            part.hover(p.hover)
        };
        bar = bar.child(part);
    }
    bar
}

/// The closed face of a drop-down menu. `open` shows the menu, anchored to `key`.
pub fn drop_button<S: 'static>(
    p: Paint,
    key: &'static str,
    label: &str,
    shown: &str,
    open: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(format!("{label}: {shown}"))
        .has_popup(HasPopup::Menu)
        .h(28.0)
        .min_w(120.0)
        .max_w(230.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .radius(6.0)
        .fill(p.control)
        .hover(p.hover)
        .press(p.text.alpha(0.10))
        .focusable(true)
        .press_on_return()
        .on_press(move |s: &mut S, tx: &mut Tx| open(s, tx))
        .child(
            line(shown, 13.0, 450.0, p.text)
                .shrink()
                .truncate()
                .a11y_hidden(),
        )
        .child(line("▾", 11.0, 500.0, p.soft).a11y_hidden())
}

/// A drop-down menu of plain names. Windows draws the open menu.
pub fn picker<S: 'static>(
    p: Paint,
    key: &'static str,
    label: &str,
    choices: Vec<String>,
    chosen: usize,
    pick: impl Fn(&mut S, usize, &mut Tx) + 'static,
) -> El {
    let pick = Rc::new(pick);
    let shown = choices.get(chosen).cloned().unwrap_or_default();
    drop_button(p, key, label, &shown, move |_: &mut S, tx: &mut Tx| {
        let menu = PopupMenu::picker(
            choices
                .iter()
                .enumerate()
                .map(|(i, name)| (i.to_string(), name.clone())),
            &chosen.to_string(),
        );
        let pick = Rc::clone(&pick);
        tx.popup_menu(
            menu,
            key,
            move |s: &mut S, id: Option<&str>, tx: &mut Tx| {
                if let Some(i) = id.and_then(|id| id.parse::<usize>().ok()) {
                    pick(s, i, tx);
                }
            },
        );
    })
}

/// A name on the left and its control on the right.
pub fn field_row(p: Paint, name: &str, control: El) -> El {
    row()
        .w_full()
        .min_h(28.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .child(line(name, 13.5, 450.0, p.text).shrink().wrap())
        .child(control)
}

/// Rows on one card under a heading, as in a grouped form.
pub fn section(p: Paint, title: &str, rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .radius(9.0)
        .fill(p.card)
        .border(1.0, p.line)
        .px(12.0);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().w_full().h(1.0).fill(p.line));
        }
        card = card.child(col().w_full().py(9.0).child(r));
    }
    col()
        .key(format!("section-{title}"))
        .role("group")
        .label(title)
        .w_full()
        .gap(6.0)
        .child(line(title, 13.0, 650.0, p.text).pl(4.0).role("heading"))
        .child(card)
}

// MARK: Words

pub fn gender_names() -> [&'static str; 3] {
    Gender::ALL.map(Gender::label)
}

/// The first of each kind, for when the kind changes.
pub fn first_of(kind: Gender) -> Look {
    Look::ALL
        .into_iter()
        .find(|l| l.gender() == kind)
        .unwrap_or(Look::Original)
}

/// What stands in the way of opening at login, said in full.
pub fn login_words(note: &str) -> String {
    if note.starts_with("Allow openwaifu") {
        "Windows is holding this back. Turn openwaifu on in Settings > Apps > Startup, or in Task Manager under Startup apps."
            .to_string()
    } else {
        note.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_divides_out_alpha_once() {
        // Half covered white: stored multiplied, linear 0.5 is 188 in sRGB.
        let (_, _, out) = tidy(1, 1, &[188, 188, 188, 128], 1);
        assert!(out[0] >= 253 && out[3] == 128, "{out:?}");
        // The same pixel stored straight stays as it is.
        let (_, _, out) = tidy(1, 1, &[255, 255, 255, 128], 1);
        assert_eq!(out, [255, 255, 255, 128]);
    }

    #[test]
    fn tidy_averages_blocks_without_dark_edges() {
        let picture = [
            255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0,
        ];
        let (w, h, out) = tidy(2, 2, &picture, 2);
        assert_eq!((w, h), (1, 1));
        assert_eq!(out, [255, 255, 255, 128]);
    }

    #[test]
    fn everyone_has_a_kind_to_start_with() {
        for kind in Gender::ALL {
            assert_eq!(first_of(kind).gender(), kind);
        }
    }
}
