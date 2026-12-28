//! Everything the user can choose, with the one on screen beside it (port of `Settings.swift`). What it says about privacy is
//! what `platform/{senses,lookout,spotter,browser}.rs` really read; change them together.

use std::time::{Duration, Instant};

use rune::{
    AppHandle, AppSpec, Cx, El, FileDialogOptions, FileDialogResult, OverlayHandle, Pixels,
    PopupItem, PopupMenu, ScrollSpec, Titlebar, Tx, WakeKey, WindowOptions, WindowSpec, col, el,
    row,
};

use crate::app::floater::FloaterState;
use crate::app::menu::AppAction;
use crate::app::room::{self, Paint, Pill, Room};
use crate::core::prefs::{FOCUS_CHOICES, Preferences, REST_CHOICES, SIZES};
use crate::core::style::{Closet, Gender, Look, Preset, Style};
use crate::platform::screens;

const WIDTH: f32 = 780.0;
const ROOM: f32 = 260.0;
const BAR: f32 = 32.0;
const TITLE: &str = "Settings";
/// Drawing a look takes a moment, so it waits until the user stops changing it.
const REDRAW: WakeKey = WakeKey::new(1);
const REDRAW_AFTER: Duration = Duration::from_millis(400);

pub struct SettingsState {
    pub floater: Option<OverlayHandle<FloaterState>>,
    pub me: Option<AppHandle<SettingsState>>,
    pub style: Style,
    pub presets: Vec<Preset>,
    pub prefs: Preferences,
    open: bool,
    /// The last look without a file that was drawn.
    drawn: Option<(Style, Pixels)>,
    redraw: Option<Instant>,
}

impl SettingsState {
    pub fn new(floater: Option<OverlayHandle<FloaterState>>, prefs: Preferences) -> Self {
        SettingsState {
            floater,
            me: None,
            style: Look::Original.style(),
            presets: Closet::starters(),
            prefs,
            open: false,
            drawn: None,
            redraw: None,
        }
    }

    fn preview() -> Self {
        Self::new(
            None,
            Preferences::load(&std::env::temp_dir().join("openwaifu-preview")),
        )
    }

    pub fn begin(&mut self, style: Style, presets: Vec<Preset>, prefs: Preferences, tx: &mut Tx) {
        self.open = true;
        self.presets = presets;
        self.prefs = prefs;
        self.dress(style, tx);
    }

    /// Follows a change of look made here or anywhere else.
    pub fn dress(&mut self, style: Style, tx: &mut Tx) {
        self.style = style;
        let known = file_look(&self.style).is_some()
            || self.drawn.as_ref().is_some_and(|(s, _)| *s == self.style);
        if known || !self.open {
            self.redraw = None;
            tx.cancel_wake(REDRAW);
        } else {
            self.redraw = Some(Instant::now() + REDRAW_AFTER);
            tx.wake_after_key(REDRAW, REDRAW_AFTER + Duration::from_millis(10));
        }
    }

    fn preset(&self) -> Option<usize> {
        self.presets.iter().position(|p| p.style == self.style)
    }

    /// Changes one setting here at once, and on the desktop right after.
    fn set(&mut self, edit: impl Fn(&mut Preferences) + Send + 'static) {
        edit(&mut self.prefs);
        if let Some(floater) = &self.floater {
            floater.update(move |f, _| f.update_prefs(|p| edit(p)));
        }
    }

    fn ask(&self, action: AppAction) {
        if let Some(floater) = &self.floater {
            floater.update(move |f, tx| f.dispatch_action(action, tx));
        }
    }
}

/// The one whose saved portrait shows this look.
fn file_look(style: &Style) -> Option<Look> {
    Look::ALL.into_iter().find(|l| l.style() == *style)
}

fn poll(s: &mut SettingsState, _clock: f64, _tx: &mut Tx) -> bool {
    if s.redraw.is_some_and(|due| Instant::now() >= due) {
        s.redraw = None;
        if let Some(me) = s.me.clone() {
            let style = s.style.clone();
            let unit = s.prefs.height * 1.15;
            room::draw_style(style.clone(), unit, move |pixels| {
                me.update(move |s, _| s.drawn = Some((style, pixels)));
            });
        }
    }
    false
}

fn view(s: &SettingsState, cx: &mut Cx<SettingsState>) -> El {
    let p = Paint::new(cx.system_dark());
    let height = cx.window_height();
    row()
        .size(WIDTH, height)
        .fill(p.back)
        .child(preview(s, height))
        .child(
            col()
                .w(WIDTH - ROOM)
                .h(height)
                .child(
                    row()
                        .w_full()
                        .h(BAR)
                        .px(20.0)
                        .items_center()
                        .window_drag()
                        .child(room::line(TITLE, 13.0, 600.0, p.text)),
                )
                .child(
                    col()
                        .key("form")
                        .w_full()
                        .h((height - BAR).max(0.0))
                        .scroll(ScrollSpec::default())
                        .child(
                            col()
                                .w_full()
                                .px(20.0)
                                .pt(8.0)
                                .pb(24.0)
                                .gap(20.0)
                                .children(form(s, p)),
                        ),
                ),
        )
}

fn preview(s: &SettingsState, height: f32) -> El {
    let look = s.style.nature;
    let unit = s.prefs.height * 1.15;
    let feet = height - 126.0;
    let picture = match (file_look(&s.style), &s.drawn) {
        (Some(known), _) => room::portrait(known, false, unit),
        // An older drawing of the same one is closer than the preset.
        (None, Some((style, pixels))) if style.nature == look => pixels.clone(),
        _ => room::portrait(look, false, unit),
    };
    let name = match s.preset() {
        Some(i) => s.presets[i].name.clone(),
        None => "Your Look".to_string(),
    };
    let mut wall = el()
        .key("room")
        .role("img")
        .label(format!("{name}, {}", look.temper()))
        .size(ROOM, height)
        .clip_rounded(0.0)
        .fill(Room::wall(look))
        .child(
            el().absolute(0.0, height - 190.0)
                .size(ROOM, 190.0)
                .fill(Room::floor(look)),
        )
        .child(room::figure(&picture, unit, (ROOM / 2.0, feet)));
    if s.prefs.chatty {
        wall = wall.child(room::bubble(
            look.lines().hello.first().copied().unwrap_or("Hi!"),
            (ROOM / 2.0, feet - unit * s.style.crown() - 14.0),
        ));
    }
    let size = if name.chars().count() > 16 {
        20.0
    } else {
        28.0
    };
    wall.child(
        col()
            .absolute(16.0, height - 78.0)
            .w(228.0)
            .items_center()
            .gap(2.0)
            .a11y_hidden()
            .child(
                room::line(name, size, 700.0, rune::Color::WHITE)
                    .font(room::display(size))
                    .max_w(228.0)
                    .truncate(),
            )
            .child(room::line(look.temper(), 14.0, 400.0, rune::Color::WHITE)),
    )
    .child(el().absolute(0.0, 0.0).size(ROOM, BAR).window_drag())
}

/// The menu of everyone, their outfits and the user's own looks, with a heading for each kind.
fn character_menu(s: &SettingsState) -> PopupMenu {
    let now = s.preset();
    let mut menu = PopupMenu::new();
    if now.is_none() {
        menu = menu
            .item(PopupItem::new("yours", "Your Look").checked(true))
            .separator();
    }
    let (cast, starters) = (Look::ALL.len(), Closet::starters().len());
    for (i, preset) in s.presets.iter().enumerate() {
        let heading = if i < cast {
            let kind = Look::ALL[i].gender();
            (i == 0 || Look::ALL[i - 1].gender() != kind).then(|| kind.label())
        } else if i == cast {
            Some("Outfits")
        } else if i == starters {
            Some("Your Presets")
        } else {
            None
        };
        if let Some(words) = heading {
            if i > 0 {
                menu = menu.separator();
            }
            menu = menu.item(PopupItem::new(format!("heading-{i}"), words).enabled(false));
        }
        menu = menu.item(PopupItem::new(i.to_string(), &preset.name).checked(now == Some(i)));
    }
    menu
}

fn pick_character(s: &mut SettingsState, id: Option<&str>, tx: &mut Tx) {
    let Some(preset) = id
        .and_then(|id| id.parse::<usize>().ok())
        .and_then(|i| s.presets.get(i))
    else {
        return;
    };
    let style = preset.style.clone();
    s.dress(style.clone(), tx);
    if let Some(floater) = &s.floater {
        floater.update(move |f, _| f.change_style(style));
    }
}

fn minutes(p: Paint, key: &'static str, name: &'static str, choices: &[u32], now: u32) -> El {
    let mut all = choices.to_vec();
    if !all.contains(&now) {
        all.push(now);
        all.sort_unstable();
    }
    let names = all
        .iter()
        .map(|m| {
            if *m == 1 {
                "1 minute".to_string()
            } else {
                format!("{m} minutes")
            }
        })
        .collect();
    let chosen = all.iter().position(|&m| m == now).unwrap_or(0);
    let focus = key == "focus";
    room::field_row(
        p,
        name,
        room::picker(
            p,
            key,
            name,
            names,
            chosen,
            move |s: &mut SettingsState, i: usize, _: &mut Tx| {
                let Some(&m) = all.get(i) else { return };
                s.set(move |p| {
                    if focus {
                        p.focus = m;
                    } else {
                        p.rest = m;
                    }
                });
            },
        ),
    )
}

fn dance_words(s: &SettingsState) -> String {
    let kind = s.style.gender;
    let they = kind.they();
    match (kind, s.prefs.dances_count) {
        (Gender::Companion, _) => format!(
            "{} has {} own dance. These are for the women and men.",
            s.style.nature.label(),
            kind.their()
        ),
        (_, 0) => format!("No dances {they} knows were found."),
        (_, 1) => format!("1 dance {they} knows."),
        (_, n) => format!("{n} dances {they} knows."),
    }
}

fn choose_dances(s: &mut SettingsState, tx: &mut Tx) {
    let mut options = FileDialogOptions::new();
    options.title = "Choose the folder with your dances".to_string();
    options.directory = s.prefs.motions_dir.clone().filter(|d| d.is_dir());
    options.confirm_label = Some("Choose".to_string());
    tx.open_folder(
        options,
        |s: &mut SettingsState, picked: FileDialogResult, _: &mut Tx| {
            if let Ok(Some(dir)) = picked {
                s.set(move |p| p.motions_dir = Some(dir.clone()));
            }
        },
    );
}

fn form(s: &SettingsState, p: Paint) -> Vec<El> {
    let kind = s.style.gender;
    let they = kind.they_cap();
    let prefs = &s.prefs;
    let name = match s.preset() {
        Some(i) => s.presets[i].name.as_str(),
        None => "Your Look",
    };

    let body = room::section(
        p,
        kind.them_cap(),
        vec![
            room::field_row(
                p,
                "Character",
                row()
                    .gap(8.0)
                    .items_center()
                    .child(room::drop_button(
                        p,
                        "character",
                        "Character",
                        name,
                        |s: &mut SettingsState, tx: &mut Tx| {
                            tx.popup_menu(character_menu(s), "character", pick_character);
                        },
                    ))
                    .child(room::pill_button(
                        p,
                        "customise",
                        "Customise…",
                        Pill::Plain,
                        true,
                        |s: &mut SettingsState, _: &mut Tx| s.ask(AppAction::Customise),
                    )),
            ),
            room::field_row(
                p,
                "Size",
                room::segmented(
                    p,
                    "size",
                    "Size",
                    &SIZES.map(|(name, _)| name),
                    SIZES
                        .iter()
                        .position(|(_, h)| (h - prefs.height).abs() < 0.5),
                    |s: &mut SettingsState, i: usize, _: &mut Tx| {
                        s.set(move |p| p.height = SIZES[i].1);
                    },
                )
                .w(240.0),
            ),
            room::toggle_row(
                p,
                "chatty",
                "Speech bubbles",
                None,
                prefs.chatty,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.chatty = on),
            ),
            room::toggle_row(
                p,
                "climbs",
                "Climb on windows",
                Some(&format!(
                    "{they} sits on the top edge of your windows. Uses only where they are, not what’s in them."
                )),
                prefs.climbs,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.climbs = on),
            ),
        ],
    );

    let day = room::section(
        p,
        "Your Day",
        vec![
            room::toggle_row(
                p,
                "notices",
                "Notice my day",
                Some(&format!(
                    "{they} greets you, mentions a low battery and tells you when it’s late. Uses only the time, your battery and how long you’ve been away. Nothing is stored or leaves your PC."
                )),
                prefs.notices,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.notices = on),
            ),
            room::toggle_row(
                p,
                "activities",
                "Join in with what I’m doing",
                Some(&format!(
                    "{they} listens to music, watches films and works beside you, and stays out of the way in calls and presentations. Uses only what kind of app is in front and whether it fills the screen, what kinds of app play sound or use the microphone, whether Windows says a video is playing, and how long you’ve been away. Names of apps are never kept, and titles of windows, songs and films are never read. Nothing leaves your PC."
                )),
                prefs.activities,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.activities = on),
            ),
            room::toggle_row(
                p,
                "nudges",
                "Nudge me off social media",
                Some(&format!(
                    "{they} sulks after 20 minutes of scrolling. While a browser is in front (Chrome, Edge, Brave, Vivaldi, Opera, Arc, Firefox, Zen and a few like them), the address in its address bar is compared on this PC with a short list of social sites and forgotten straight away. Pages are not read. Private windows are recognised by their title and left alone. Social apps such as TikTok and Instagram count too. Nothing is stored or sent."
                )),
                prefs.nudges,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.nudges = on),
            ),
        ],
    );

    let timers = room::section(
        p,
        "Timers",
        vec![
            minutes(p, "focus", "Focus for", &FOCUS_CHOICES, prefs.focus),
            minutes(
                p,
                "rest",
                "Then take a break for",
                &REST_CHOICES,
                prefs.rest,
            ),
            room::toggle_row(
                p,
                "chime",
                "Play a sound when time is up",
                None,
                prefs.chime,
                |s: &mut SettingsState, on: bool, _: &mut Tx| s.set(move |p| p.chime = on),
            ),
        ],
    );

    let note = prefs.login_note.as_deref().map(room::login_words);
    let mut folder = row().gap(8.0);
    if prefs.motions_dir.is_some() {
        folder = folder.child(room::pill_button(
            p,
            "default-dances",
            "Reset to Default",
            Pill::Plain,
            true,
            |s: &mut SettingsState, _: &mut Tx| s.set(|p| p.motions_dir = None),
        ));
    }
    folder = folder.child(room::pill_button(
        p,
        "choose-dances",
        "Choose…",
        Pill::Plain,
        true,
        choose_dances,
    ));
    let mut dances = col()
        .grow(1.0)
        .shrink()
        .gap(3.0)
        .child(room::line("Dances folder", 13.5, 500.0, p.text))
        .child(room::line(dance_words(s), 12.0, 400.0, p.soft).wrap());
    if let Some(dir) = &prefs.motions_dir {
        dances = dances.child(
            room::line(dir.display().to_string(), 12.0, 400.0, p.soft)
                .max_w(220.0)
                .truncate(),
        );
    }
    let app = room::section(
        p,
        "App",
        vec![
            room::toggle_row(
                p,
                "login",
                "Open when you log in",
                note.as_deref(),
                prefs.login,
                |s: &mut SettingsState, on: bool, _: &mut Tx| {
                    s.prefs.login = on;
                    if let Some(floater) = &s.floater {
                        floater.update(move |f, _| f.request_set_login_item(on));
                    }
                },
            ),
            row()
                .w_full()
                .gap(12.0)
                .items_center()
                .child(dances)
                .child(folder),
            row().w_full().child(room::pill_button(
                p,
                "welcome",
                "Show Welcome Again",
                Pill::Plain,
                true,
                |s: &mut SettingsState, _: &mut Tx| s.ask(AppAction::OpenWelcome),
            )),
        ],
    );

    vec![body, day, timers, app]
}

fn closed(s: &mut SettingsState, tx: &mut Tx) {
    s.open = false;
    s.drawn = None;
    s.redraw = None;
    tx.cancel_wake(REDRAW);
    room::forget_portraits();
}

/// As tall as the screen allows, so nothing needs scrolling on a large one.
fn size() -> (f32, f32) {
    (
        WIDTH,
        (screens::primary_screen().work.h - 20.0).clamp(420.0, 900.0),
    )
}

fn app_spec(size: (f32, f32)) -> AppSpec<SettingsState> {
    let mut spec = AppSpec::new(TITLE, size, SettingsState::preview, view);
    spec.poll = Some(poll);
    spec
}

pub fn settings_spec(floater: OverlayHandle<FloaterState>) -> WindowSpec<SettingsState> {
    let size = size();
    WindowSpec::new("settings", app_spec(size))
        .options(
            WindowOptions::default()
                .visible(false)
                .resizable(false)
                .min_size(size),
        )
        .centered()
        .titlebar(Titlebar::new(BAR))
        .init(move || SettingsState::new(Some(floater), Preferences::load_default()))
        .on_close(closed)
        .map_app(|app| app.windowless())
}

pub fn render_settings_preview() -> AppSpec<SettingsState> {
    app_spec((WIDTH, 900.0))
}
