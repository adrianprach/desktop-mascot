//! The first window a new user sees: choose who keeps them company, then a few things to know (port of `Welcome.swift`). Its
//! colours stay the same in dark mode on purpose.

use rune::{
    AppSpec, ColorScheme, Cursor, Cx, El, OverlayHandle, Titlebar, Tx, WindowOptions,
    WindowPlacement, WindowSpec, col, el, row,
};

use crate::app::floater::FloaterState;
use crate::app::room::{self, Paint, Room};
use crate::core::ledges::Rect;
use crate::core::prefs::Preferences;
use crate::core::style::{Gender, Look};
use crate::platform::screens;

const SIZE: (f32, f32) = (920.0, 660.0);
const WALL: f32 = 462.0;
const UNIT: f32 = 312.0;
const TITLE: &str = "Welcome to openwaifu";

pub struct WelcomeState {
    pub floater: Option<OverlayHandle<FloaterState>>,
    pub who: Look,
    pub arrived: bool,
    pub prefs: Preferences,
    placement: Option<WindowPlacement>,
}

impl WelcomeState {
    pub fn new(floater: Option<OverlayHandle<FloaterState>>, prefs: Preferences) -> Self {
        WelcomeState {
            floater,
            who: Look::Original,
            arrived: false,
            prefs,
            placement: None,
        }
    }

    /// Back to the first step, with whoever is on the desktop now.
    pub fn begin(&mut self, who: Look, prefs: Preferences) {
        self.who = who;
        self.prefs = prefs;
        self.arrived = false;
    }

    fn preview() -> Self {
        Self::new(
            None,
            Preferences::load(&std::env::temp_dir().join("openwaifu-preview")),
        )
    }

    fn preview_tips() -> Self {
        WelcomeState {
            arrived: true,
            ..Self::preview()
        }
    }
}

/// Where the window is in points from the bottom left of the main screen, so the one who comes over lands beside it.
fn window_rect(p: &WindowPlacement) -> Option<Rect> {
    let (w, h) = (p.content_size.0 as i32, p.content_size.1 as i32);
    if w <= 0 || h <= 0 {
        return None;
    }
    let (x, y) = p.content_position;
    let low = screens::px_to_bu(x, y + h);
    let high = screens::px_to_bu(x + w, y);
    Some(Rect::new(low.x, low.y, high.x - low.x, high.y - low.y))
}

fn bring(s: &mut WelcomeState, _tx: &mut Tx) {
    s.arrived = true;
    let (who, beside) = (s.who, s.placement.as_ref().and_then(window_rect));
    if let Some(floater) = &s.floater {
        floater.update(move |f, tx| f.bring_from_welcome(who, beside, tx));
    }
}

fn set_notices(s: &mut WelcomeState, on: bool, _tx: &mut Tx) {
    s.prefs.notices = on;
    if let Some(floater) = &s.floater {
        floater.update(move |f, _| f.update_prefs(|p| p.notices = on));
    }
}

fn set_login(s: &mut WelcomeState, on: bool, _tx: &mut Tx) {
    s.prefs.login = on;
    if let Some(floater) = &s.floater {
        floater.update(move |f, _| f.request_set_login_item(on));
    }
}

fn view(s: &WelcomeState, _cx: &mut Cx<WelcomeState>) -> El {
    let room = el()
        .size(SIZE.0, SIZE.1)
        .fill(Room::floor(s.who))
        .child(
            el().absolute(0.0, 0.0)
                .size(SIZE.0, WALL)
                .fill(Room::wall(s.who)),
        )
        .child(el().absolute(0.0, 0.0).size(SIZE.0, 32.0).window_drag());
    if s.arrived {
        tips(s, room)
    } else {
        choose(s, room)
    }
}

fn choose(s: &WelcomeState, mut room: El) -> El {
    let who = s.who;
    let kind = who.gender();
    let cast: Vec<Look> = Look::ALL
        .into_iter()
        .filter(|l| l.gender() == kind)
        .collect();
    let slot = if cast.len() > 5 { 118.0 } else { 170.0 };
    let left = (SIZE.0 - slot * cast.len() as f32) / 2.0;
    let middle = |i: usize| left + slot * (i as f32 + 0.5);
    let at = cast.iter().position(|&l| l == who).unwrap_or(0);

    room = room
        .child(
            row()
                .absolute(0.0, 24.0)
                .w(SIZE.0)
                .justify_center()
                .window_drag()
                .child(
                    room::line("Who should keep you company?", 46.0, 700.0, Room::ink())
                        .font(room::display(46.0))
                        .role("heading"),
                ),
        )
        .child(
            row().absolute((SIZE.0 - 330.0) / 2.0, 88.0).w(330.0).child(
                room::segmented(
                    Paint::paper(),
                    "kind",
                    "Type",
                    &room::gender_names(),
                    Gender::ALL.iter().position(|&g| g == kind),
                    |s: &mut WelcomeState, i: usize, _: &mut Tx| {
                        if s.who.gender() != Gender::ALL[i] {
                            s.who = room::first_of(Gender::ALL[i]);
                        }
                    },
                )
                .grow(1.0),
            ),
        );

    // The chosen one goes last, in front of the others.
    let others = (0..cast.len()).filter(|&i| i != at);
    for i in others.chain(std::iter::once(at)) {
        let on = i == at;
        let picture = room::portrait(cast[i], on, UNIT);
        let feet = (middle(i), if on { 504.0 } else { 488.0 });
        room = room.child(
            room::figure(&picture, UNIT, feet).key(format!("figure-{}-{on}", cast[i].raw())),
        );
    }

    // Above the tallest head nearby, so the words never cover a neighbour.
    let near = cast[at.saturating_sub(1)..(at + 2).min(cast.len())]
        .iter()
        .map(|l| l.style().crown())
        .fold(0.0, f32::max);
    room = room.child(room::bubble(
        who.lines().hello.first().copied().unwrap_or("Hi!"),
        (middle(at).clamp(123.0, 797.0), 504.0 - UNIT * near - 30.0),
    ));

    let mut names = row()
        .key("cast")
        .role("radiogroup")
        .label("Characters")
        .absolute(left, 150.0)
        .h(390.0);
    for look in cast.iter().copied() {
        let on = look == who;
        names = names.child(
            col()
                .key(format!("pick-{}", look.raw()))
                .role("radio")
                .label(format!("{}, {}", look.label(), look.temper()))
                .checked(on)
                .size(slot, 390.0)
                .items_center()
                .justify_end()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .press_on_return()
                .on_press(move |s: &mut WelcomeState, _: &mut Tx| s.who = look)
                .child(
                    col()
                        .gap(3.0)
                        .a11y_hidden()
                        .child(room::line(
                            look.label(),
                            15.0,
                            if on { 700.0 } else { 500.0 },
                            rune::Color::WHITE,
                        ))
                        .child(el().w_full().h(2.0).fill(if on {
                            rune::Color::WHITE
                        } else {
                            rune::Color::TRANSPARENT
                        })),
                ),
        );
    }

    room.child(names).child(
        row()
            .absolute(0.0, 584.0)
            .w(SIZE.0)
            .px(48.0)
            .gap(24.0)
            .items_center()
            .justify_between()
            .child(
                room::line(
                    "You can switch characters or change outfits whenever you like.",
                    14.0,
                    400.0,
                    rune::Color::WHITE,
                )
                .grow(1.0)
                .shrink()
                .wrap(),
            )
            .child(room::paper_button(
                "bring",
                &format!("Bring {} Over", kind.them_cap()),
                bring,
            )),
    )
}

fn tips(s: &WelcomeState, room: El) -> El {
    let who = s.who;
    let kind = who.gender();
    let (they, them, their) = (kind.they_cap(), kind.them(), kind.their());
    let furry = kind == Gender::Companion;
    let ink = Room::ink();
    let paper = Paint::paper();

    let tip = |title: String, words: String| {
        col()
            .w_full()
            .gap(3.0)
            .child(room::line(title, 17.0, 700.0, ink).wrap())
            .child(room::line(words, 15.0, 400.0, ink).wrap())
    };
    let day = format!(
        "{they} uses the time, your battery and how long you’ve been away. Nothing is stored or leaves your PC."
    );
    let mut card = col()
        .absolute(400.0, 368.0)
        .w(472.0)
        .px(20.0)
        .py(16.0)
        .gap(12.0)
        .radius(14.0)
        .fill(Room::paper())
        .child(room::toggle_row(
            paper,
            "notices",
            &format!("Let {them} notice your day"),
            Some(&day),
            s.prefs.notices,
            set_notices,
        ))
        .child(el().w_full().h(1.0).fill(paper.line));
    let note = s.prefs.login_note.as_deref().map(room::login_words);
    card = card.child(room::toggle_row(
        paper,
        "login",
        "Open when you log in",
        note.as_deref(),
        s.prefs.login,
        set_login,
    ));

    let picture = room::portrait(who, true, 461.0);
    room.child(room::figure(&picture, 461.0, (236.0, 565.0)).key(format!("arrived-{}", who.raw())))
        .child(
            col()
                .absolute(400.0, 58.0)
                .w(472.0)
                .gap(18.0)
                .child(
                    room::line(format!("{they}’s on your desktop"), 46.0, 700.0, ink)
                        .font(room::display(46.0))
                        .role("heading")
                        .pb(4.0),
                )
                .child(tip(
                    format!("Stroke {their} head"),
                    format!(
                        "Move the pointer over {their} {}. Click to poke {them} instead.",
                        if furry { "moss" } else { "hair" }
                    ),
                ))
                .child(tip(
                    format!("Pick {them} up"),
                    format!("Drag {them} anywhere on the screen and let go."),
                ))
                .child(tip(
                    format!("Right-click {them} for the rest"),
                    format!(
                        "{}, timers and settings. It’s in the system tray too.",
                        if furry {
                            "Colours, moves"
                        } else {
                            "Outfits, dances"
                        }
                    ),
                )),
        )
        .child(card)
        .child(
            row()
                .absolute(400.0, 584.0)
                .w(472.0)
                .items_center()
                .justify_between()
                .child(
                    col()
                        .key("someone-else")
                        .role("button")
                        .label("Choose Someone Else")
                        .h(44.0)
                        .justify_center()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .press_on_return()
                        .on_press(|s: &mut WelcomeState, _: &mut Tx| s.arrived = false)
                        .child(
                            col()
                                .gap(1.0)
                                .a11y_hidden()
                                .child(room::line(
                                    "Choose Someone Else",
                                    15.0,
                                    600.0,
                                    rune::Color::WHITE,
                                ))
                                .child(el().w_full().h(1.0).fill(rune::Color::WHITE)),
                        ),
                )
                .child(room::paper_button(
                    "done",
                    "Done",
                    |_: &mut WelcomeState, tx: &mut Tx| tx.close_window(),
                )),
        )
}

/// Closing the window early still brings someone over.
fn closed(s: &mut WelcomeState, _tx: &mut Tx) {
    if let Some(floater) = &s.floater {
        floater.update(|f, tx| {
            f.mark_welcomed();
            f.arrive(tx);
        });
    }
    room::forget_portraits();
}

fn placed(s: &mut WelcomeState, p: WindowPlacement, _tx: &mut Tx) -> bool {
    s.placement = Some(p);
    false
}

fn app_spec(init: fn() -> WelcomeState) -> AppSpec<WelcomeState> {
    AppSpec::new(TITLE, SIZE, init, view)
}

pub fn welcome_spec(floater: OverlayHandle<FloaterState>) -> WindowSpec<WelcomeState> {
    WindowSpec::new("welcome", app_spec(WelcomeState::preview))
        .options(
            WindowOptions::default()
                .visible(false)
                .resizable(false)
                .min_size(SIZE),
        )
        .centered()
        .titlebar(Titlebar::new(32.0))
        .color_scheme(ColorScheme::Light)
        .init(move || WelcomeState::new(Some(floater), Preferences::load_default()))
        .on_placement(placed)
        .on_close(closed)
        .map_app(|app| app.windowless())
}

pub fn render_welcome_preview() -> AppSpec<WelcomeState> {
    app_spec(WelcomeState::preview)
}

/// The second step, for snapshots.
pub fn render_welcome_tips_preview() -> AppSpec<WelcomeState> {
    app_spec(WelcomeState::preview_tips)
}
