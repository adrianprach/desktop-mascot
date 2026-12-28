//! Mixing a look from parts and keeping it as a preset (port of `Customise.swift`), and the small window that asks for a timer
//! (`main.swift`).

use rune::{
    AppHandle, AppSpec, Color, Cx, El, OverlayHandle, ScrollSpec, TextEdit, TextStyle, Tx,
    WindowOptions, WindowSpec, col, el, row, text_input,
};

use crate::app::floater::FloaterState;
use crate::app::room::{self, Paint, Pill};
use crate::core::company::Countdown;
use crate::core::mesh::V3;
use crate::core::style::*;

const SIZE: (f32, f32) = (640.0, 640.0);
const SIDE: f32 = 196.0;
const FOOT: f32 = 76.0;

pub struct CustomiseState {
    pub floater: Option<OverlayHandle<FloaterState>>,
    pub me: Option<AppHandle<CustomiseState>>,
    pub style: Style,
    pub presets: Vec<Preset>,
    pub name: TextEdit,
    /// The preset whose bin was pressed, until the user is sure.
    deleting: Option<String>,
    /// Changes on their way to the desktop. News of an earlier one must not undo a later one.
    pending: u32,
}

impl CustomiseState {
    pub fn new(floater: Option<OverlayHandle<FloaterState>>) -> Self {
        CustomiseState {
            floater,
            me: None,
            style: Look::Original.style(),
            presets: Closet::starters(),
            name: TextEdit::new(""),
            deleting: None,
            pending: 0,
        }
    }

    fn preview() -> Self {
        Self::new(None)
    }

    pub fn begin(&mut self, style: Style, presets: Vec<Preset>) {
        self.presets = presets;
        self.follow(style);
    }

    /// Takes over a change of look made elsewhere.
    pub fn follow(&mut self, style: Style) {
        if self.pending == 0 {
            self.style = style;
        }
    }

    /// Dresses whoever is on the desktop in place, without the hop of changing character.
    fn wear(&mut self, style: Style) {
        if style == self.style {
            return;
        }
        self.style = style.clone();
        let (Some(floater), Some(me)) = (&self.floater, &self.me) else {
            return;
        };
        self.pending += 1;
        let me = me.clone();
        floater.update(move |f, _| {
            f.wear_style(style);
            let worn = f.mascot.stage.style().clone();
            me.update(move |s, _| {
                s.pending = s.pending.saturating_sub(1);
                s.follow(worn);
            });
        });
    }

    fn edit(&mut self, change: impl FnOnce(&mut Style)) {
        let mut style = self.style.clone();
        change(&mut style);
        self.wear(style);
    }

    fn trimmed(&self) -> &str {
        self.name.text.trim()
    }

    fn taken(&self) -> bool {
        let name = self.trimmed();
        Closet::starters()
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(name))
    }

    fn replaces(&self) -> bool {
        let name = self.trimmed();
        !self.taken()
            && self
                .presets
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(name))
    }

    fn save(&mut self) {
        if self.trimmed().is_empty() || self.taken() {
            return;
        }
        let (name, style) = (self.trimmed().to_string(), self.style.clone());
        if let Some(floater) = &self.floater {
            floater.update(move |f, _| {
                f.save_preset(&name, style);
            });
        }
        self.name = TextEdit::new("");
    }

    fn delete(&mut self, name: String) {
        self.deleting = None;
        self.presets
            .retain(|p| Closet::is_starter(p) || !p.name.eq_ignore_ascii_case(&name));
        if let Some(floater) = &self.floater {
            floater.update(move |f, _| f.remove_preset(&name));
        }
    }
}

fn view(s: &CustomiseState, cx: &mut Cx<CustomiseState>) -> El {
    let p = Paint::new(cx.system_dark());
    let height = cx.window_height();
    row()
        .size(SIZE.0, height)
        .fill(p.back)
        .child(sidebar(s, p, height))
        .child(el().w(1.0).h(height).fill(p.line))
        .child(
            col()
                .w(SIZE.0 - SIDE - 1.0)
                .h(height)
                .child(
                    col()
                        .key("editor")
                        .w_full()
                        .h((height - FOOT).max(0.0))
                        .scroll(ScrollSpec::default())
                        .child(
                            col()
                                .w_full()
                                .padding(16.0)
                                .gap(18.0)
                                .children(editor(&s.style, p)),
                        ),
                )
                .child(el().w_full().h(1.0).fill(p.line))
                .child(footer(s, p)),
        )
}

// MARK: Presets

fn sidebar(s: &CustomiseState, p: Paint, height: f32) -> El {
    let mut list = col().w_full().px(8.0).pb(8.0).gap(2.0);
    for (i, preset) in s.presets.iter().enumerate() {
        list = list.child(if s.deleting.as_deref() == Some(preset.name.as_str()) {
            sure(p, i, &preset.name)
        } else {
            preset_row(s, p, i, preset)
        });
    }
    col()
        .w(SIDE)
        .h(height)
        .fill(p.side)
        .child(
            row()
                .w_full()
                .h(40.0)
                .px(14.0)
                .items_center()
                .child(room::line("Presets", 13.0, 650.0, p.text).role("heading")),
        )
        .child(
            col()
                .key("presets")
                .w_full()
                .h((height - 40.0 - 50.0).max(0.0))
                .scroll(ScrollSpec::default())
                .child(list),
        )
        .child(row().w_full().h(50.0).center().child(room::pill_button(
            p,
            "surprise",
            "Surprise Me",
            Pill::Plain,
            true,
            |s: &mut CustomiseState, _: &mut Tx| {
                let style = Style::surprise(s.style.gender);
                s.wear(style);
            },
        )))
}

fn preset_row(s: &CustomiseState, p: Paint, i: usize, preset: &Preset) -> El {
    let on = preset.style == s.style;
    let mut dots = row().items_center().a11y_hidden();
    for (k, c) in preset.style.dots().into_iter().enumerate() {
        let dot = el()
            .size(13.0, 13.0)
            .radius(6.5)
            .fill(room::colour(c))
            .border(1.0, p.line);
        dots = dots.child(if k > 0 { dot.ml(-4.0) } else { dot });
    }
    let style = preset.style.clone();
    let mut wear = row()
        .key(format!("preset-{i}"))
        .role("button")
        .label(&preset.name)
        .a11y_selected(on)
        .grow(1.0)
        .shrink()
        .h(28.0)
        .px(7.0)
        .gap(8.0)
        .items_center()
        .radius(6.0)
        .focusable(true)
        .press_on_return()
        .on_press(move |s: &mut CustomiseState, _: &mut Tx| {
            s.deleting = None;
            s.wear(style.clone());
        })
        .child(dots)
        .child(
            room::line(&preset.name, 13.0, 450.0, p.text)
                .shrink()
                .truncate()
                .a11y_hidden(),
        );
    wear = if on {
        wear.fill(p.accent.alpha(0.22))
    } else {
        wear.hover(p.hover)
    };
    let mut line = row().w_full().items_center().child(wear);
    if !Closet::is_starter(preset) {
        let name = preset.name.clone();
        line = line.child(
            row()
                .key(format!("delete-{i}"))
                .role("button")
                .label(format!("Delete {}", preset.name))
                .help(format!("Delete {}", preset.name))
                .size(26.0, 28.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .focusable(true)
                .press_on_return()
                .on_press(move |s: &mut CustomiseState, _: &mut Tx| {
                    s.deleting = Some(name.clone());
                })
                .child(bin(p.soft)),
        );
    }
    line
}

/// A small bin: a lid, its handle and the can.
fn bin(c: Color) -> El {
    el().size(12.0, 14.0)
        .a11y_hidden()
        .child(el().absolute(4.0, 0.0).size(4.0, 1.5).fill(c))
        .child(el().absolute(0.0, 2.0).size(12.0, 1.5).radius(0.75).fill(c))
        .child(
            el().absolute(1.5, 4.5)
                .size(9.0, 9.5)
                .radius(1.5)
                .border(1.4, c),
        )
}

fn sure(p: Paint, i: usize, name: &str) -> El {
    let gone = name.to_string();
    col()
        .key(format!("sure-{i}"))
        .role("group")
        .label(format!("Delete {name}?"))
        .w_full()
        .padding(9.0)
        .gap(6.0)
        .radius(8.0)
        .fill(p.card)
        .border(1.0, p.line)
        .child(room::line(format!("Delete “{name}”?"), 13.0, 600.0, p.text).wrap())
        .child(room::line("This can’t be undone.", 12.0, 400.0, p.soft).wrap())
        .child(
            row()
                .gap(6.0)
                .child(room::pill_button(
                    p,
                    "keep-preset",
                    "Cancel",
                    Pill::Plain,
                    true,
                    |s: &mut CustomiseState, _: &mut Tx| s.deleting = None,
                ))
                .child(room::pill_button(
                    p,
                    "delete-preset",
                    "Delete",
                    Pill::Danger,
                    true,
                    move |s: &mut CustomiseState, _: &mut Tx| s.delete(gone.clone()),
                )),
        )
}

fn footer(s: &CustomiseState, p: Paint) -> El {
    let taken = s.taken();
    let ready = !s.trimmed().is_empty() && !taken;
    let mut foot = col()
        .w_full()
        .h(FOOT - 1.0)
        .px(16.0)
        .justify_center()
        .gap(5.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    field(
                        p,
                        &s.name,
                        "preset-name",
                        "Name this look",
                        |s: &mut CustomiseState| &mut s.name,
                        |s: &mut CustomiseState, _: &mut Tx| s.save(),
                    )
                    .grow(1.0)
                    .shrink(),
                )
                .child(room::pill_button(
                    p,
                    "save-preset",
                    if s.replaces() {
                        "Replace Preset"
                    } else {
                        "Save Preset"
                    },
                    Pill::Main,
                    ready,
                    |s: &mut CustomiseState, _: &mut Tx| s.save(),
                )),
        );
    if taken {
        foot = foot.child(
            room::line(
                "That name belongs to a starting preset. Pick another.",
                12.0,
                400.0,
                p.danger,
            )
            .role("status"),
        );
    }
    foot
}

/// A text field of one line.
fn field<S: 'static>(
    p: Paint,
    edit: &TextEdit,
    key: &'static str,
    hint: &str,
    model: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    done: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .h(30.0)
        .px(9.0)
        .items_center()
        .radius(6.0)
        .fill(p.card)
        .border(1.0, p.track)
        .child(
            text_input(edit, TextStyle::new(13.5, 400.0))
                .key(key)
                .label(hint)
                .placeholder(hint, p.soft)
                .color(p.text)
                .grow(1.0)
                .shrink()
                .single_line()
                .max_len(40)
                .select_all_on_focus(true)
                .on_edit(model)
                .on_submit(done),
        )
}

// MARK: Parts

/// One of a list of parts, in a drop-down menu.
fn choice<T: Copy + PartialEq + 'static>(
    p: Paint,
    key: &'static str,
    name: &str,
    all: &[T],
    now: T,
    label: fn(T) -> &'static str,
    set: fn(&mut Style, T),
) -> El {
    let all = all.to_vec();
    room::field_row(
        p,
        name,
        room::picker(
            p,
            key,
            name,
            all.iter().map(|&v| label(v).to_string()).collect(),
            all.iter().position(|&v| v == now).unwrap_or(0),
            move |s: &mut CustomiseState, i: usize, _: &mut Tx| {
                if let Some(&v) = all.get(i) {
                    s.edit(|style| set(style, v));
                }
            },
        ),
    )
}

/// Colours to press, ten on a line.
#[allow(clippy::too_many_arguments)]
fn swatches<T: Copy + PartialEq + 'static>(
    p: Paint,
    key: &'static str,
    name: &str,
    all: &[T],
    now: T,
    label: fn(T) -> &'static str,
    dot: impl Fn(T) -> V3,
    set: fn(&mut Style, T),
) -> El {
    let mut lines = col()
        .key(key)
        .role("radiogroup")
        .label(name)
        .gap(4.0)
        .items_end();
    for (n, part) in all.chunks(10).enumerate() {
        let mut line = row().gap(5.0);
        for (i, &v) in part.iter().enumerate() {
            let on = v == now;
            line = line.child(
                row()
                    .key(format!("{key}-{}", n * 10 + i))
                    .role("radio")
                    .label(label(v))
                    .help(label(v))
                    .checked(on)
                    .size(22.0, 22.0)
                    .center()
                    .radius(11.0)
                    .border(2.0, if on { p.accent } else { Color::TRANSPARENT })
                    .focusable(true)
                    .press_on_return()
                    .on_press(move |s: &mut CustomiseState, _: &mut Tx| {
                        s.edit(|style| set(style, v));
                    })
                    .child(
                        el().size(17.0, 17.0)
                            .radius(8.5)
                            .fill(room::colour(dot(v)))
                            .border(1.0, p.text.alpha(0.18)),
                    ),
            );
        }
        lines = lines.child(line);
    }
    room::field_row(p, name, lines)
}

fn flag(p: Paint, key: &'static str, name: &str, on: bool, set: fn(&mut Style, bool)) -> El {
    room::toggle_row(
        p,
        key,
        name,
        None,
        on,
        move |s: &mut CustomiseState, on: bool, _: &mut Tx| s.edit(|style| set(style, on)),
    )
}

/// Cloth that always has a colour of its own has no "as designed".
fn plain_cloth() -> Vec<ClothColour> {
    ClothColour::ALL
        .into_iter()
        .filter(|c| *c != ClothColour::Original)
        .collect()
}

fn tone(c: ClothColour) -> V3 {
    c.tone().unwrap_or(V3::ONE)
}

fn set_kind(s: &mut CustomiseState, i: usize, _: &mut Tx) {
    let Some(&kind) = Gender::ALL.get(i) else {
        return;
    };
    let was = s.style.gender;
    if kind == was {
        return;
    }
    if kind == Gender::Companion || was == Gender::Companion {
        s.wear(room::first_of(kind).style());
    } else {
        s.edit(|style| style.gender = kind);
    }
}

fn body(s: &Style, p: Paint) -> El {
    room::section(
        p,
        "Body",
        vec![
            room::field_row(
                p,
                "Type",
                room::segmented(
                    p,
                    "kind",
                    "Type",
                    &room::gender_names(),
                    Gender::ALL.iter().position(|&g| g == s.gender),
                    set_kind,
                )
                .w(270.0),
            ),
            room::field_row(
                p,
                "Height",
                room::segmented(
                    p,
                    "height",
                    "Height",
                    &Height::ALL.map(Height::label),
                    Height::ALL.iter().position(|&h| h == s.height),
                    |s: &mut CustomiseState, i: usize, _: &mut Tx| {
                        s.edit(|style| style.height = Height::ALL[i]);
                    },
                )
                .w(230.0),
            ),
        ],
    )
}

fn editor(s: &Style, p: Paint) -> Vec<El> {
    if s.gender == Gender::Companion {
        companion(s, p)
    } else {
        person(s, p)
    }
}

/// An animal has fur, moss and at most a scarf.
fn companion(s: &Style, p: Paint) -> Vec<El> {
    let [fur, moss, _] = s.nature.style().dots();
    let mut extras = vec![flag(p, "scarf", "Scarf", s.scarf, |s, on| s.scarf = on)];
    if s.scarf {
        extras.push(swatches(
            p,
            "extra-colour",
            "Scarf colour",
            &plain_cloth(),
            s.extra_colour,
            ClothColour::label,
            tone,
            |s, v| s.extra_colour = v,
        ));
    }
    vec![
        body(s, p),
        room::section(
            p,
            "Fur and Moss",
            vec![
                swatches(
                    p,
                    "fur",
                    "Fur",
                    &ClothColour::ALL,
                    s.top_colour,
                    ClothColour::label,
                    |c| c.tone().unwrap_or(fur),
                    |s, v| s.top_colour = v,
                ),
                swatches(
                    p,
                    "moss",
                    "Moss",
                    &ClothColour::ALL,
                    s.skirt_colour,
                    ClothColour::label,
                    |c| c.tone().unwrap_or(moss),
                    |s, v| s.skirt_colour = v,
                ),
            ],
        ),
        room::section(p, "Accessories", extras),
    ]
}

fn person(s: &Style, p: Paint) -> Vec<El> {
    let hair = room::section(
        p,
        "Hair",
        vec![
            choice(p, "cut", "Cut", &Hair::ALL, s.hair, Hair::label, |s, v| {
                s.hair = v
            }),
            choice(
                p,
                "fringe",
                "Fringe",
                &Fringe::ALL,
                s.fringe,
                Fringe::label,
                |s, v| s.fringe = v,
            ),
            choice(
                p,
                "tied",
                "Tied",
                &Tied::ALL,
                s.tied,
                Tied::label,
                |s, v| s.tied = v,
            ),
            flag(p, "tufts", "Double cowlick", s.tufts, |s, on| s.tufts = on),
            swatches(
                p,
                "hair-colour",
                "Colour",
                &HairColour::ALL,
                s.hair_colour,
                HairColour::label,
                HairColour::dot,
                |s, v| s.hair_colour = v,
            ),
        ],
    );

    let face = room::section(
        p,
        "Face",
        vec![
            choice(
                p,
                "eyes",
                "Eyes",
                &EyeShape::ALL,
                s.eyes,
                EyeShape::label,
                |s, v| s.eyes = v,
            ),
            swatches(
                p,
                "eye-colour",
                "Eye colour",
                &EyeColour::ALL,
                s.eye_colour,
                EyeColour::label,
                EyeColour::dot,
                |s, v| s.eye_colour = v,
            ),
            choice(
                p,
                "brows",
                "Brows",
                &Brows::ALL,
                s.brows,
                Brows::label,
                |s, v| s.brows = v,
            ),
            choice(
                p,
                "mouth",
                "Mouth",
                &Mouth::ALL,
                s.mouth,
                Mouth::label,
                |s, v| s.mouth = v,
            ),
            flag(p, "plaster", "Plaster and scrapes", s.plaster, |s, on| {
                s.plaster = on
            }),
        ],
    );

    let mut top = vec![choice(
        p,
        "top",
        "Style",
        &Top::ALL,
        s.top,
        Top::label,
        |s, v| s.top = v,
    )];
    if s.top == Top::Pinafore {
        top.push(
            room::line(
                "The dress takes the skirt’s colour and pattern. Top colour is the shirt under it.",
                12.0,
                400.0,
                p.soft,
            )
            .wrap(),
        );
    }
    let cloth = s.top.cloth();
    top.push(swatches(
        p,
        "top-colour",
        "Colour",
        &ClothColour::ALL,
        s.top_colour,
        ClothColour::label,
        |c| c.tone().unwrap_or(cloth),
        |s, v| s.top_colour = v,
    ));
    top.push(choice(
        p,
        "top-pattern",
        "Pattern",
        &Pattern::ALL,
        s.top_pattern,
        Pattern::label,
        |s, v| s.top_pattern = v,
    ));

    let mut bottom = vec![
        choice(
            p,
            "bottom",
            "Style",
            &Bottom::ALL,
            s.bottom,
            Bottom::label,
            |s, v| s.bottom = v,
        ),
        swatches(
            p,
            "bottom-colour",
            "Colour",
            &plain_cloth(),
            s.skirt_colour,
            ClothColour::label,
            tone,
            |s, v| s.skirt_colour = v,
        ),
        choice(
            p,
            "bottom-pattern",
            "Pattern",
            &Pattern::ALL,
            s.bottom_pattern,
            Pattern::label,
            |s, v| s.bottom_pattern = v,
        ),
    ];
    if s.bottom == Bottom::Skirt {
        bottom.push(flag(p, "worn-hem", "Worn hem", s.worn_hem, |s, on| {
            s.worn_hem = on
        }));
    }

    let mut legs = Vec::new();
    if s.bottom != Bottom::Trousers {
        legs.push(choice(
            p,
            "legs",
            "Legs",
            &Legwear::ALL,
            s.legs,
            Legwear::label,
            |s, v| s.legs = v,
        ));
        legs.push(swatches(
            p,
            "leg-colour",
            if s.legs == Legwear::Tights {
                "Tights colour"
            } else {
                "Sock colour"
            },
            &LegColour::ALL,
            s.leg_colour,
            LegColour::label,
            LegColour::dot,
            |s, v| s.leg_colour = v,
        ));
        if s.legs != Legwear::Tights && s.bottom == Bottom::Skirt {
            legs.push(flag(p, "bandage", "Knee bandage", s.bandage, |s, on| {
                s.bandage = on
            }));
        }
    }
    legs.push(choice(
        p,
        "shoes",
        "Shoes",
        &Shoes::ALL,
        s.shoes,
        Shoes::label,
        |s, v| s.shoes = v,
    ));
    legs.push(swatches(
        p,
        "shoe-colour",
        "Shoe colour",
        &ShoeColour::ALL,
        s.shoe_colour,
        ShoeColour::label,
        ShoeColour::dot,
        |s, v| s.shoe_colour = v,
    ));

    let mut extras = vec![
        choice(
            p,
            "headwear",
            "Headwear",
            &Headwear::ALL,
            s.headwear,
            Headwear::label,
            |s, v| s.headwear = v,
        ),
        flag(p, "glasses", "Glasses", s.glasses, |s, on| s.glasses = on),
    ];
    if s.glasses {
        extras.push(flag(p, "shades", "Dark lenses", s.shades, |s, on| {
            s.shades = on
        }));
    }
    extras.push(flag(p, "gloves", "Gloves", s.gloves, |s, on| s.gloves = on));
    extras.push(flag(p, "scarf", "Scarf", s.scarf, |s, on| s.scarf = on));
    if s.top.long_top() {
        extras.push(flag(p, "apron", "Apron", s.apron, |s, on| s.apron = on));
    }
    extras.push(swatches(
        p,
        "extra-colour",
        "Accessory colour",
        &plain_cloth(),
        s.extra_colour,
        ClothColour::label,
        tone,
        |s, v| s.extra_colour = v,
    ));

    vec![
        body(s, p),
        hair,
        face,
        room::section(p, "Top", top),
        room::section(p, "Skirt and Trousers", bottom),
        room::section(p, "Legs and Shoes", legs),
        room::section(p, "Accessories", extras),
        room::section(
            p,
            "Character",
            vec![choice(
                p,
                "nature",
                "Personality",
                &Look::PEOPLE,
                s.nature,
                Look::temper,
                |s, v| s.nature = v,
            )],
        ),
    ]
}

/// Whoever stood still to be dressed moves again.
fn closed(s: &mut CustomiseState, _tx: &mut Tx) {
    s.deleting = None;
    if let Some(floater) = &s.floater {
        floater.update(|f, _| f.set_posing(false));
    }
}

fn app_spec() -> AppSpec<CustomiseState> {
    AppSpec::new("Customise", SIZE, CustomiseState::preview, view)
}

pub fn customise_spec(floater: OverlayHandle<FloaterState>) -> WindowSpec<CustomiseState> {
    WindowSpec::new("customise", app_spec())
        .options(
            WindowOptions::default()
                .visible(false)
                .resizable(false)
                .min_size(SIZE),
        )
        .centered()
        .init(move || CustomiseState::new(Some(floater)))
        .on_close(closed)
        .map_app(|app| app.windowless())
}

pub fn render_customise_preview() -> AppSpec<CustomiseState> {
    app_spec()
}

// MARK: Timer

const TIMER_SIZE: (f32, f32) = (360.0, 175.0);

pub struct TimerState {
    pub floater: Option<OverlayHandle<FloaterState>>,
    pub length: TextEdit,
    wrong: bool,
}

impl TimerState {
    pub fn new(floater: Option<OverlayHandle<FloaterState>>) -> Self {
        TimerState {
            floater,
            length: TextEdit::new("10"),
            wrong: false,
        }
    }

    fn preview() -> Self {
        Self::new(None)
    }

    pub fn begin(&mut self, tx: &mut Tx) {
        self.length = TextEdit::new("10");
        self.wrong = false;
        tx.focus_when_shown("timer-length", true);
    }
}

fn start(s: &mut TimerState, tx: &mut Tx) {
    let Some(secs) = Countdown::read(&s.length.text) else {
        s.wrong = true;
        tx.focus("timer-length", true);
        return;
    };
    s.wrong = false;
    if let Some(floater) = &s.floater {
        floater.update(move |f, _| f.start_timer_secs(secs));
    }
    tx.close_window();
}

fn timer_view(s: &TimerState, cx: &mut Cx<TimerState>) -> El {
    let p = Paint::new(cx.system_dark());
    let (words, ink) = if s.wrong {
        (
            "That isn’t a time I can count. Try minutes, like 10, or 1:30, up to 10 hours.",
            p.danger,
        )
    } else {
        (
            "Type minutes, like 10, or minutes and seconds, like 1:30.",
            p.text,
        )
    };
    col()
        .size(cx.window_width(), cx.window_height())
        .fill(p.back)
        .padding(18.0)
        .justify_between()
        .on_escape(|_: &mut TimerState, tx: &mut Tx| tx.close_window())
        .child(
            room::line(words, 13.5, 400.0, ink)
                .w_full()
                .wrap()
                .role("status"),
        )
        .child(
            field(
                p,
                &s.length,
                "timer-length",
                "Length",
                |s: &mut TimerState| &mut s.length,
                start,
            )
            .w_full(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .justify_end()
                .child(room::pill_button(
                    p,
                    "cancel",
                    "Cancel",
                    Pill::Plain,
                    true,
                    |_: &mut TimerState, tx: &mut Tx| tx.close_window(),
                ))
                .child(
                    room::pill_button(p, "start", "Start", Pill::Main, true, start)
                        .default_button(),
                ),
        )
}

fn timer_app_spec() -> AppSpec<TimerState> {
    AppSpec::new("Set a timer", TIMER_SIZE, TimerState::preview, timer_view)
}

pub fn timer_spec(floater: OverlayHandle<FloaterState>) -> WindowSpec<TimerState> {
    WindowSpec::new("timer", timer_app_spec())
        .options(
            WindowOptions::default()
                .visible(false)
                .resizable(false)
                .min_size(TIMER_SIZE),
        )
        .centered()
        .init(move || TimerState::new(Some(floater)))
        .map_app(|app| app.windowless())
}

pub fn render_timer_preview() -> AppSpec<TimerState> {
    timer_app_spec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_starting_presets_are_taken() {
        let mut s = CustomiseState::new(None);
        s.name = TextEdit::new(" noa ");
        assert!(s.taken() && !s.replaces());
        s.name = TextEdit::new("Mine");
        assert!(!s.taken() && !s.replaces());
        s.presets.push(Preset {
            name: "mine".into(),
            style: Style::sailor(),
        });
        assert!(s.replaces());
    }

    #[test]
    fn news_of_an_older_change_does_not_undo_a_newer_one() {
        let mut s = CustomiseState::new(None);
        s.pending = 1;
        let mine = s.style.clone();
        s.follow(Look::Pip.style());
        assert_eq!(s.style, mine);
        s.pending = 0;
        s.follow(Look::Pip.style());
        assert_eq!(s.style, Look::Pip.style());
    }
}
