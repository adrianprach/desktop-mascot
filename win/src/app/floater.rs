use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use glam::Vec2;
use rune::{
    App, AppHandle, AppSpec, Cx, DesktopPointerEvent, DesktopPointerSubscription, DisplayTarget,
    Drag, El, KeyPolicy, NativeDisplayId, OverlayHandle, OverlayInput, OverlayLevel,
    OverlayOptions, OverlayPlacement, OverlaySpec, Phase, PointerPress, Tx, WakeKey, el,
    observe_desktop_pointer,
};

use crate::app::menu::{self, AppAction, MenuSnapshot, build_popup_menu, decode_action};
use crate::app::overlay::OverlayState;
use crate::app::tray::{self, AppTray};
use crate::core::company::{Countdown, now_unix_secs};
use crate::core::ledges::Rect;
use crate::core::mascot::Mascot;
use crate::core::motion::Dance;
use crate::core::pose::Mode;
use crate::core::prefs::{Preferences, SIZES};
use crate::core::scrolling::Feed;
use crate::core::stage::SceneStage;
use crate::core::style::{Closet, Look, Preset, Style, app_data_dir};
use crate::platform::browser::SiteReader;
use crate::platform::lookout::Lookout;
use crate::platform::screens;
use crate::platform::senses;
use crate::platform::sound;
use crate::platform::spotter::Spotter;
use crate::render::compositor::{MASCOT_SLOT, MascotCompositor, MascotHost};

const TICK_WAKE_KEY: WakeKey = WakeKey::new(1);

/// Snapshot and handles passed to [`FloaterHooks`] callbacks so secondary windows
/// (Welcome, Settings, Customise, OtherTimer) can open and talk back to the floater.
#[derive(Clone)]
pub struct FloaterContext {
    pub style: Style,
    pub presets: Vec<Preset>,
    pub prefs: Preferences,
    pub handle: OverlayHandle<FloaterState>,
    pub actions: Arc<Mutex<VecDeque<AppAction>>>,
}

/// Optional callbacks plugged in by secondary UI windows (Welcome, Settings, Customise, Timer).
#[derive(Default)]
pub struct FloaterHooks {
    pub open_welcome: Option<Box<dyn FnMut(&FloaterContext) + Send>>,
    pub open_settings: Option<Box<dyn FnMut(&FloaterContext) + Send>>,
    pub open_customise: Option<Box<dyn FnMut(&FloaterContext) + Send>>,
    pub open_other_timer: Option<Box<dyn FnMut(&FloaterContext) + Send>>,
    pub on_style_changed: Option<Box<dyn FnMut(&Style) + Send>>,
    pub on_presets_changed: Option<Box<dyn FnMut(&[Preset]) + Send>>,
    pub on_prefs_changed: Option<Box<dyn FnMut(&Preferences) + Send>>,
}

#[derive(Default)]
struct MascotEvents {
    said: Vec<String>,
    patted: u32,
    rang: u32,
}

/// Hidden root window state for the windowless [`rune::App`].
#[derive(Default)]
pub struct RootState;

fn root_view(_: &RootState, _: &mut Cx<RootState>) -> El {
    el()
}

/// Live desktop mascot overlay state (exact Windows counterpart of `Floater` + `App` in macOS).
pub struct FloaterState {
    pub mascot: Mascot,
    pub overlay: OverlayState,
    pub prefs: Preferences,
    pub closet: Closet,
    pub actions: Arc<Mutex<VecDeque<AppAction>>>,
    pub shared_snapshot: Arc<Mutex<MenuSnapshot>>,
    pub handle: Option<OverlayHandle<FloaterState>>,
    pub app_handle: Option<AppHandle<RootState>>,
    pub hooks: FloaterHooks,

    lookout: Option<Rc<Lookout>>,
    spotter: Option<Rc<Spotter>>,
    sites: Option<Rc<SiteReader>>,
    pointer_sub: Option<DesktopPointerSubscription>,
    pointer_sub_tried: bool,
    latest_pointer: Arc<Mutex<Option<Vec2>>>,
    events: Arc<Mutex<MascotEvents>>,
    dances: Vec<Dance>,

    last_tick: Instant,
    last_countdown_sync: Instant,
    pub arrived: bool,
    quitting: bool,
    pub home: Vec2,
    pub shift: Vec2,
    pub win_size: Vec2,
    pub target_hmonitor: isize,
    dpi_ratio: f32,
    last_rect: Option<(isize, f32, f32, f32, f32)>,
}

impl MascotHost for FloaterState {
    fn stage_mut(&mut self) -> &mut SceneStage {
        &mut self.mascot.stage
    }

    fn camera_frame(&self) -> (f32, f32) {
        let h = self.mascot.height.max(1.0);
        let win_h = self.win_size.y.max(h * 1.2 + 90.0);
        (0.08, win_h / h)
    }
}

fn kept(v: f32, low: f32, high: f32) -> f32 {
    if high > low { v.clamp(low, high) } else { v }
}

fn window_size_for(height: f32) -> Vec2 {
    Vec2::new((height * 1.9).max(300.0), height * 1.2 + 90.0)
}

fn dance_pairs(dances: &[Dance]) -> Vec<(String, String)> {
    dances
        .iter()
        .map(|d| (d.title.to_string(), d.credit.to_string()))
        .collect()
}

fn drag_point_bu(d: &Drag) -> Vec2 {
    if let Some((px, py)) = d.screen_point() {
        screens::px_to_bu(px, py)
    } else {
        screens::cursor_pos_bu()
    }
}

impl FloaterState {
    fn new(
        prefs: Preferences,
        closet: Closet,
        actions: Arc<Mutex<VecDeque<AppAction>>>,
        shared_snapshot: Arc<Mutex<MenuSnapshot>>,
    ) -> Self {
        let style = closet.worn().clone();
        let height = prefs.height;
        let win_size = window_size_for(height);
        let events = Arc::new(Mutex::new(MascotEvents::default()));

        let mut mascot = Mascot::new(SceneStage::new(style));
        mascot.height = height;
        mascot.utc_offset = Box::new(senses::local_utc_offset_secs);
        mascot.clock_24h = senses::uses_24h_clock();

        let ev_say = Arc::clone(&events);
        mascot.on_say = Box::new(move |line| {
            ev_say
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .said
                .push(line.to_string());
        });

        let ev_pat = Arc::clone(&events);
        mascot.on_pat = Box::new(move || {
            ev_pat.lock().unwrap_or_else(|e| e.into_inner()).patted += 1;
        });

        let ev_ring = Arc::clone(&events);
        mascot.on_ring = Box::new(move || {
            ev_ring.lock().unwrap_or_else(|e| e.into_inner()).rang += 1;
        });

        let mut rng_state = (now_unix_secs() * 1e6) as u64 | 1;
        mascot.borrow = Box::new(move |short| {
            let mut pool: Vec<Dance> = Dance::here()
                .into_iter()
                .filter(|d| !(short && d.long))
                .collect();
            if pool.is_empty() {
                return None;
            }
            rng_state ^= rng_state << 13;
            rng_state ^= rng_state >> 7;
            rng_state ^= rng_state << 17;
            let idx = (rng_state as usize) % pool.len();
            pool.swap_remove(idx).load()
        });

        Dance::set_folder(prefs.motions_dir.clone());
        let dances = Dance::here();
        let primary = screens::primary_screen();
        let now = Instant::now();

        let mut state = Self {
            mascot,
            overlay: OverlayState::new(),
            prefs,
            closet,
            actions,
            shared_snapshot,
            handle: None,
            app_handle: None,
            hooks: FloaterHooks::default(),
            lookout: None,
            spotter: None,
            sites: None,
            pointer_sub: None,
            pointer_sub_tried: false,
            latest_pointer: Arc::new(Mutex::new(Some(screens::cursor_pos_bu()))),
            events,
            dances,
            last_tick: now,
            last_countdown_sync: now,
            arrived: false,
            quitting: false,
            home: Vec2::ZERO,
            shift: Vec2::ZERO,
            win_size,
            target_hmonitor: primary.hmonitor,
            dpi_ratio: 1.0,
            last_rect: None,
        };
        state.resize(height);
        state.follow_prefs();
        state
    }

    fn floor_gap(&self) -> f32 {
        self.mascot.height * 0.08
    }

    fn head_top(&self) -> Vec2 {
        Vec2::new(
            self.win_size.x * 0.5,
            self.floor_gap() + self.mascot.height * (self.mascot.crown() - self.mascot.sunk()),
        )
    }

    fn current_pointer(&self) -> Vec2 {
        if self.pointer_sub.is_some() {
            if let Some(p) = *self
                .latest_pointer
                .lock()
                .unwrap_or_else(|e| e.into_inner())
            {
                return p;
            }
        }
        screens::cursor_pos_bu()
    }

    fn context(&self) -> Option<FloaterContext> {
        Some(FloaterContext {
            style: self.mascot.stage.style().clone(),
            presets: self.closet.all(),
            prefs: self.prefs.clone(),
            handle: self.handle.clone()?,
            actions: Arc::clone(&self.actions),
        })
    }

    pub fn snapshot(&self) -> MenuSnapshot {
        MenuSnapshot::capture(
            &self.mascot,
            &self.closet,
            &self.prefs,
            dance_pairs(&self.dances),
        )
    }

    pub fn refresh_dances(&mut self) {
        self.dances = Dance::here();
        self.prefs.dances_count = self.dances.len();
    }

    fn sync_snapshot(&self) {
        let snap = self.snapshot();
        *self
            .shared_snapshot
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = snap;
    }

    fn ensure_desktop_pointer(&mut self) {
        if self.pointer_sub_tried {
            return;
        }
        self.pointer_sub_tried = true;
        let latest = Arc::clone(&self.latest_pointer);
        if let Ok(sub) = observe_desktop_pointer(move |ev: DesktopPointerEvent| {
            let bu = screens::top_down_logical_to_bu(ev.x, ev.y);
            *latest.lock().unwrap_or_else(|e| e.into_inner()) = Some(bu);
        }) {
            self.pointer_sub = Some(sub);
        }
    }

    fn drain_mascot_events(&mut self) {
        let (said, patted, rang) = {
            let mut ev = self.events.lock().unwrap_or_else(|e| e.into_inner());
            (
                std::mem::take(&mut ev.said),
                std::mem::take(&mut ev.patted),
                std::mem::take(&mut ev.rang),
            )
        };
        for line in said {
            self.overlay.say(&line);
        }
        if patted > 0 {
            let head = self.head_top();
            self.overlay.stars(head);
        }
        if rang > 0 {
            let head = self.head_top();
            self.overlay.stars(head);
            if self.prefs.chime && !self.mascot.hushed() {
                sound::play_chime();
            }
        }
    }

    fn stop_monitors(&mut self) {
        self.mascot.set_sight(None);
        self.mascot.set_feed(None);
        self.mascot.set_panes(None);
        self.mascot.senses = None;
        if let Some(l) = self.lookout.take() {
            l.stop();
        }
        if let Some(sp) = self.spotter.take() {
            sp.stop();
        }
        if let Some(s) = self.sites.take() {
            s.stop();
        }
        self.pointer_sub = None;
    }

    /// Resize the mascot and its transparent overlay window (`Window.swift:77-83`).
    pub fn resize(&mut self, height: f32) {
        self.mascot.height = height;
        self.win_size = window_size_for(height);
        self.mascot.stage.frame(0.08, self.win_size.y / height);
        self.last_rect = None;
    }

    /// Apply current [`Preferences`] to [`Mascot`] and background monitors (`main.swift:42-49`).
    pub fn follow_prefs(&mut self) {
        Dance::set_folder(self.prefs.motions_dir.clone());
        self.refresh_dances();

        if (self.mascot.height - self.prefs.height).abs() > 0.5 {
            self.resize(self.prefs.height);
        }
        self.mascot.chatty = self.prefs.chatty;
        self.mascot.senses = if self.prefs.notices {
            Some(Box::new(senses::read_senses))
        } else {
            None
        };

        if self.prefs.activities != self.mascot.sight.is_some() {
            if self.prefs.activities {
                let lookout = Rc::new(Lookout::new());
                let lookout_cb = Rc::clone(&lookout);
                self.lookout = Some(lookout);
                self.mascot.set_sight(Some(Box::new(move || {
                    lookout_cb.glance().unwrap_or_default()
                })));
            } else {
                self.mascot.set_sight(None);
                if let Some(l) = self.lookout.take() {
                    l.stop();
                }
            }
        }

        if self.prefs.nudges != self.mascot.feed.is_some() {
            if self.prefs.nudges {
                let sites = Rc::new(SiteReader::new());
                sites.reset();
                let sites_cb = Rc::clone(&sites);
                self.sites = Some(sites);
                self.mascot.set_feed(Some(Box::new(move || Feed {
                    on: sites_cb.glance(),
                    away: senses::read_senses().away,
                })));
            } else {
                self.mascot.set_feed(None);
                if let Some(s) = self.sites.take() {
                    s.stop();
                }
            }
        }

        if self.prefs.climbs != self.mascot.panes.is_some() {
            if self.prefs.climbs {
                let spotter = Rc::new(Spotter::new());
                let spotter_cb = Rc::clone(&spotter);
                self.spotter = Some(spotter);
                self.mascot.set_panes(Some(Box::new(move |grip| {
                    spotter_cb.glance(grip.map(|id| id as u32))
                })));
            } else {
                self.mascot.set_panes(None);
                if let Some(sp) = self.spotter.take() {
                    sp.stop();
                }
            }
        }

        self.mascot.focus_length = f64::from(self.prefs.focus) * 60.0;
        self.mascot.rest_length = f64::from(self.prefs.rest) * 60.0;
        self.sync_snapshot();
    }

    fn notify_style_changed(&mut self) {
        let style = self.mascot.stage.style().clone();
        if let Some(cb) = self.hooks.on_style_changed.as_mut() {
            cb(&style);
        }
    }

    fn notify_presets_changed(&mut self) {
        let presets = self.closet.all();
        if let Some(cb) = self.hooks.on_presets_changed.as_mut() {
            cb(&presets);
        }
    }

    fn notify_prefs_changed(&mut self) {
        let prefs = self.prefs.clone();
        if let Some(cb) = self.hooks.on_prefs_changed.as_mut() {
            cb(&prefs);
        }
    }

    /// Mutate preferences, persist them, apply them, and notify hooked windows.
    pub fn update_prefs(&mut self, edit: impl FnOnce(&mut Preferences)) {
        edit(&mut self.prefs);
        self.prefs.save();
        self.follow_prefs();
        self.notify_prefs_changed();
    }

    /// Request a login-item toggle off the UI thread and land the status back into [`Preferences`].
    pub fn request_set_login_item(&self, on: bool) {
        let Some(handle) = self.handle.clone() else {
            return;
        };
        std::thread::spawn(move || {
            let result = tray::set_login_item(on);
            handle.update(move |s, _tx| {
                match result {
                    Ok((is_on, waiting)) => s.prefs.set_login_state(is_on, waiting, None),
                    Err(err) => {
                        let (is_on, waiting) = tray::login_item_status();
                        s.prefs.set_login_state(is_on, waiting, Some(err));
                    }
                }
                s.notify_prefs_changed();
            });
        });
    }

    /// Refresh login-item status off the UI thread (e.g. when opening Settings or Welcome).
    pub fn request_refresh_login_item(&self) {
        let Some(handle) = self.handle.clone() else {
            return;
        };
        std::thread::spawn(move || {
            let (is_on, waiting) = tray::login_item_status();
            handle.update(move |s, _tx| {
                s.prefs.set_login_state(is_on, waiting, None);
                s.notify_prefs_changed();
            });
        });
    }

    /// Switch character with hop + greeting (`main.swift:126-129`).
    pub fn change_style(&mut self, style: Style) {
        if &style == self.mascot.stage.style() {
            return;
        }
        self.mascot.become_style(style.clone());
        self.closet.set_worn(style);
        self.drain_mascot_events();
        self.sync_snapshot();
        self.notify_style_changed();
    }

    /// Change look in place without hopping (used while customising or before first arrival).
    pub fn wear_style(&mut self, style: Style) {
        if &style == self.mascot.stage.style() {
            return;
        }
        self.mascot.wear(style.clone());
        self.closet.set_worn(style);
        self.sync_snapshot();
        self.notify_style_changed();
    }

    /// Save a custom preset to [`Closet`], updating menus and Settings.
    pub fn save_preset(&mut self, name: &str, style: Style) -> bool {
        let ok = self.closet.save(name, style);
        if ok {
            self.sync_snapshot();
            self.notify_presets_changed();
        }
        ok
    }

    /// Remove a custom preset from [`Closet`], updating menus and Settings.
    pub fn remove_preset(&mut self, name: &str) {
        self.closet.remove(name);
        self.sync_snapshot();
        self.notify_presets_changed();
    }

    /// Freeze or unfreeze autonomous movement while the Customise window is open.
    pub fn set_posing(&mut self, on: bool) {
        self.mascot.set_posing(on);
    }

    /// Mark the Welcome window complete in [`Preferences`].
    pub fn mark_welcomed(&mut self) {
        if !self.prefs.welcomed {
            self.prefs.mark_welcomed();
            self.notify_prefs_changed();
        }
    }

    /// Start a custom timer in seconds (from the OtherTimer window).
    pub fn start_timer_secs(&mut self, secs: f64) {
        self.mascot.count(secs);
        self.drain_mascot_events();
        self.sync_snapshot();
    }

    /// Bring the chosen character from Welcome onto the desktop (`main.swift:156-160`).
    pub fn bring_from_welcome(&mut self, look: Look, window_rect_bu: Option<Rect>, tx: &mut Tx) {
        let current = self.mascot.stage.style().clone();
        let style = if look == current.nature {
            current
        } else {
            look.style()
        };
        if !self.arrived {
            self.wear_style(style);
        } else {
            self.change_style(style);
        }
        self.mark_welcomed();
        self.arrive(tx);
        if let Some(rect) = window_rect_bu {
            self.stand_beside(rect);
        }
    }

    /// Place the companion near the mouse cursor (`main.swift:116-119`).
    pub fn call_over(&mut self) {
        let p = screens::cursor_pos_bu();
        let area = screens::work_area_for(p);
        let low = area.min_x() + 150.0;
        let high = area.max_x() - 150.0;
        let x = if high > low {
            p.x.clamp(low, high)
        } else {
            area.mid_x()
        };
        self.mascot
            .place(Vec2::new(x, area.min_y() + area.h * 0.35), true);
    }

    /// Place the companion beside a window where there is room (`main.swift:165-170`).
    /// `window_rect_bu` is in bottom-up global logical points.
    pub fn stand_beside(&mut self, window_rect_bu: Rect) {
        let center = Vec2::new(window_rect_bu.mid_x(), window_rect_bu.mid_y());
        let area = screens::work_area_for(center);
        let reach = self.prefs.height * 0.35;
        let left = window_rect_bu.min_x() - reach;
        let right = window_rect_bu.max_x() + reach;
        let x = if left > area.min_x() + reach {
            left
        } else if right < area.max_x() - reach {
            right
        } else {
            window_rect_bu.min_x() + reach
        };
        self.mascot
            .place(Vec2::new(x, area.min_y() + area.h * 0.35), true);
    }

    /// Bring the mascot onto the desktop for the first time (`main.swift:33-40`).
    pub fn arrive(&mut self, tx: &mut Tx) {
        if self.arrived {
            return;
        }
        self.arrived = true;
        self.call_over();
        self.tick(0.016);
        if let Some(handle) = &self.handle {
            handle.show();
        }
        let hello = self.mascot.stage.style().nature.lines().hello;
        self.mascot.say(hello, false);
        self.drain_mascot_events();
        self.sync_snapshot();
        self.last_tick = Instant::now();
        self.schedule_next_frame(tx);
    }

    fn current_rate(&self) -> u32 {
        let screen = screens::screen_for(self.mascot.feet);
        self.mascot.rate(screen.refresh_hz).max(1)
    }

    fn schedule_next_frame(&self, tx: &mut Tx) {
        let rate = self.current_rate();
        tx.wake_after_key(
            TICK_WAKE_KEY,
            Duration::from_secs_f64(1.0 / f64::from(rate)),
        );
    }

    /// Step physics, behavior, overlay positioning, and 2D effects (`Window.swift:84-105`).
    pub fn tick(&mut self, dt: f32) {
        let p = self.current_pointer();
        let spot = if self.mascot.mode == Mode::Held {
            p
        } else {
            self.mascot.feet
        };
        let screen = screens::screen_for(spot);
        let area = screen.work;

        let prev_mode = self.mascot.mode;
        let prev_seated = self.mascot.seated;
        let prev_on_chair = self.mascot.on_chair;
        let prev_aloft = self.mascot.aloft();
        let prev_countdown = self.mascot.countdown.as_ref().map(|c| c.kind);

        self.mascot.tick(dt, p, area);
        self.drain_mascot_events();

        let win_w = self.win_size.x;
        let win_h = self.win_size.y;
        let origin = Vec2::new(
            (self.mascot.feet.x - win_w * 0.5).round(),
            (self.mascot.feet.y - self.floor_gap()).round(),
        );
        let home = Vec2::new(
            kept(origin.x, screen.frame.min_x(), screen.frame.max_x() - win_w),
            kept(origin.y, screen.frame.min_y(), screen.frame.max_y() - win_h),
        );
        let shift = origin - home;
        self.home = home;
        self.shift = shift;

        let primary = screens::primary_screen();
        let dpi_ratio = primary.scale / screen.scale.max(0.25);
        let local_w = win_w * dpi_ratio;
        let local_h = win_h * dpi_ratio;
        let (hmonitor, (local_x, local_y)) =
            screens::bu_rect_to_monitor_local(home.x, home.y, local_w, local_h, &screen, &primary);
        self.target_hmonitor = hmonitor;
        self.dpi_ratio = dpi_ratio;

        let next_rect = (hmonitor, local_x, local_y, local_w, local_h);
        if self.last_rect != Some(next_rect) {
            let mon_changed = self.last_rect.is_none_or(|(hm, _, _, _, _)| hm != hmonitor);
            let size_changed = self
                .last_rect
                .is_none_or(|(_, _, _, w, h)| (w - local_w).abs() > 0.5 || (h - local_h).abs() > 0.5);
            if let Some(handle) = &self.handle {
                if mon_changed {
                    handle.set_display(DisplayTarget::Native(NativeDisplayId::Windows(hmonitor)));
                }
                if size_changed {
                    handle.resize((local_w, local_h));
                }
                handle.set_placement(Some(OverlayPlacement::Rect {
                    x: local_x,
                    y: local_y,
                    width: local_w,
                    height: local_h,
                }));
            }
            self.last_rect = Some(next_rect);
        }

        let head = self.head_top();
        let visible = (area.min_x() - origin.x, area.max_x() - origin.x);
        let h = self.mascot.height;
        let companion = self.mascot.stage.companion().is_some();

        self.overlay.tick(dt);
        self.overlay.place(head, visible, win_w);

        let now_secs = (self.mascot.now)();
        let count_words = self
            .mascot
            .countdown
            .as_ref()
            .map(|c| Countdown::words(c.left(now_secs)));
        let count_kind = self.mascot.countdown.as_ref().map(|c| c.kind);
        self.overlay.count(
            count_words,
            count_kind,
            Vec2::new(head.x, head.y - h * 0.10),
            h * if companion { 0.25 } else { 0.15 },
            visible,
            win_w,
        );
        self.overlay.music(
            matches!(self.mascot.mode, Mode::Dance | Mode::Routine),
            head,
            h * 0.26,
            dt,
        );
        self.overlay.snoring(
            self.mascot.mode == Mode::Sleep,
            Vec2::new(head.x + h * 0.12, head.y - 6.0),
            dt,
        );
        self.overlay.puff(
            self.mascot.sighing(),
            Vec2::new(
                head.x - h * 0.11,
                head.y - h * if companion { 0.36 } else { 0.17 },
            ),
        );

        let menu_state_changed = prev_mode != self.mascot.mode
            || prev_seated != self.mascot.seated
            || prev_on_chair != self.mascot.on_chair
            || prev_aloft != self.mascot.aloft()
            || prev_countdown != count_kind;
        let countdown_tick = self.mascot.countdown.is_some()
            && self.last_countdown_sync.elapsed() >= Duration::from_millis(500);
        if menu_state_changed || countdown_tick {
            self.last_countdown_sync = Instant::now();
            self.sync_snapshot();
        }
    }

    fn open_welcome_window(&mut self) {
        self.request_refresh_login_item();
        let Some(ctx) = self.context() else { return };
        if let Some(cb) = self.hooks.open_welcome.as_mut() {
            cb(&ctx);
        }
    }

    fn open_settings_window(&mut self) {
        self.request_refresh_login_item();
        let Some(ctx) = self.context() else { return };
        if let Some(cb) = self.hooks.open_settings.as_mut() {
            cb(&ctx);
        }
    }

    fn open_customise_window(&mut self) {
        let Some(ctx) = self.context() else { return };
        if let Some(cb) = self.hooks.open_customise.as_mut() {
            self.mascot.set_posing(true);
            cb(&ctx);
        }
    }

    fn open_other_timer_window(&mut self) {
        let Some(ctx) = self.context() else { return };
        if let Some(cb) = self.hooks.open_other_timer.as_mut() {
            cb(&ctx);
        }
    }

    /// Dispatches a decoded [`AppAction`] from the tray menu, context menu, or another window.
    pub fn dispatch_action(&mut self, action: AppAction, tx: &mut Tx) {
        match action {
            AppAction::CallOver => {
                if !self.arrived {
                    self.arrive(tx);
                } else {
                    self.call_over();
                }
            }
            AppAction::PickCharacter(idx) => {
                let all = self.closet.all();
                if let Some(preset) = all.get(idx) {
                    self.change_style(preset.style.clone());
                }
            }
            AppAction::Customise => self.open_customise_window(),
            AppAction::Settings => self.open_settings_window(),
            AppAction::OpenWelcome => self.open_welcome_window(),
            AppAction::StopDancing => self.mascot.ask(Mode::Idle),
            AppAction::AskMove(mode) => self.mascot.ask(mode),
            AppAction::AskClimb => self.mascot.ask_up(),
            AppAction::AskHabit(habit) => self.mascot.ask_habit(habit),
            AppAction::Dance(idx) => {
                let dances = Dance::here();
                if let Some(d) = dances.get(idx) {
                    if let Some(r) = d.load() {
                        self.mascot.perform_routine(r);
                    }
                }
            }
            AppAction::StopCounting => self.mascot.stop_counting(),
            AppAction::StartTimer(mins) => self.mascot.count(f64::from(mins) * 60.0),
            AppAction::OtherTimer => self.open_other_timer_window(),
            AppAction::Focus => self.mascot.focus(),
            AppAction::ToggleNotices => self.update_prefs(|p| p.notices = !p.notices),
            AppAction::ToggleActivities => self.update_prefs(|p| p.activities = !p.activities),
            AppAction::ToggleNudges => self.update_prefs(|p| p.nudges = !p.nudges),
            AppAction::ToggleClimbs => self.update_prefs(|p| p.climbs = !p.climbs),
            AppAction::ToggleChat => self.update_prefs(|p| p.chatty = !p.chatty),
            AppAction::SetSize(idx) => {
                if let Some(&(_, height)) = SIZES.get(idx) {
                    self.update_prefs(|p| p.height = height);
                }
            }
            AppAction::Quit => {
                self.quitting = true;
                self.stop_monitors();
                tx.quit();
                if let Some(app) = &self.app_handle {
                    app.quit();
                }
            }
        }
        self.drain_mascot_events();
        self.sync_snapshot();
    }

    fn bootstrap(
        &mut self,
        open_welcome: bool,
        open_settings: bool,
        open_customise: bool,
        has_saved_style: bool,
        tx: &mut Tx,
    ) {
        let should_welcome = self.prefs.is_new(has_saved_style) || open_welcome;
        if should_welcome && self.hooks.open_welcome.is_some() {
            self.open_welcome_window();
        } else {
            self.arrive(tx);
        }
        if open_settings {
            self.open_settings_window();
        }
        if open_customise {
            self.open_customise_window();
        }
    }
}

impl Drop for FloaterState {
    fn drop(&mut self) {
        self.stop_monitors();
    }
}

fn floater_poll(s: &mut FloaterState, _clock: f64, tx: &mut Tx) -> bool {
    s.ensure_desktop_pointer();

    let mut pending = Vec::new();
    {
        let mut q = s.actions.lock().unwrap_or_else(|e| e.into_inner());
        while let Some(action) = q.pop_front() {
            pending.push(action);
        }
    }
    let mut changed = false;
    for action in pending {
        s.dispatch_action(action, tx);
        changed = true;
    }

    if s.quitting || !s.arrived {
        return changed;
    }

    let now = Instant::now();
    let dt = now
        .duration_since(s.last_tick)
        .as_secs_f32()
        .clamp(0.0, 0.1);
    s.last_tick = now;
    s.tick(dt);
    s.schedule_next_frame(tx);
    true
}

fn floater_view(s: &FloaterState, _: &mut Cx<FloaterState>) -> El {
    let k = s.dpi_ratio;
    let win_w = s.win_size.x;
    let win_h = s.win_size.y;

    let (hit_left, hit_top, hit_w, hit_h) = if s.mascot.mode == Mode::Held {
        (0.0, 0.0, win_w * k, win_h * k)
    } else {
        let r = s.mascot.hit_rect();
        let left = (r.x - s.home.x) * k;
        let top = (win_h - (r.max_y() - s.home.y)) * k;
        ((left), (top), (r.w * k).max(1.0), (r.h * k).max(1.0))
    };

    el().w_full()
        .h_full()
        .child(
            rune::effect(MASCOT_SLOT)
                .key("mascot-3d")
                .absolute(s.shift.x * k, -s.shift.y * k)
                .size(win_w * k, win_h * k),
        )
        .child(
            el().key("mascot-hit")
                .absolute(hit_left, hit_top)
                .size(hit_w, hit_h)
                .hit()
                .on_drag(
                    |s: &mut FloaterState, d: &mut Drag, _tx: &mut Tx| match d.phase {
                        Phase::Down => {
                            let p = drag_point_bu(d);
                            *s.latest_pointer.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
                            s.mascot.press(p);
                            s.drain_mascot_events();
                        }
                        Phase::Move => {
                            let p = drag_point_bu(d);
                            *s.latest_pointer.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
                            s.mascot.drag(p);
                            s.drain_mascot_events();
                        }
                        Phase::Up => {
                            if s.mascot.mode == Mode::Held || !d.cancelled() {
                                s.mascot.release();
                                s.drain_mascot_events();
                            }
                        }
                    },
                )
                .on_secondary_press(|s: &mut FloaterState, press: PointerPress, tx: &mut Tx| {
                    s.refresh_dances();
                    let snap = s.snapshot();
                    let popup = build_popup_menu(&snap);
                    tx.popup_menu(popup, press, |s: &mut FloaterState, picked, tx| {
                        if let Some(id) = picked {
                            if let Some(action) = decode_action(id) {
                                s.dispatch_action(action, tx);
                            }
                        }
                    });
                }),
        )
        .child(s.overlay.view(win_h, s.shift.x, s.shift.y))
}

/// Starts the live desktop mascot reading CLI flags (`--welcome`, `--settings`, `--customise`).
pub fn run_live() {
    let args: Vec<String> = std::env::args().collect();
    let open_welcome = args.iter().any(|a| a == "--welcome");
    let open_settings = args.iter().any(|a| a == "--settings");
    let open_customise = args.iter().any(|a| a == "--customise");
    run_live_with_args(open_welcome, open_settings, open_customise);
}

/// Starts the live desktop mascot with explicit window-open flags.
pub fn run_live_with_args(open_welcome: bool, open_settings: bool, open_customise: bool) {
    run_live_with_setup(
        open_welcome,
        open_settings,
        open_customise,
        crate::app::windows::install_windows,
    );
}

/// Starts the live desktop mascot, allowing callers (such as Wave 5A's Welcome / Settings /
/// Customise / Timer windows) to attach secondary windows onto the [`rune::App`] and return
/// [`FloaterHooks`] before the event loop runs.
pub fn run_live_with_setup<F>(
    open_welcome: bool,
    open_settings: bool,
    open_customise: bool,
    setup_windows: F,
) where
    F: FnOnce(&mut App<RootState>, OverlayHandle<FloaterState>) -> FloaterHooks,
{
    let data_dir = app_data_dir();
    let has_saved_style = data_dir.join("closet.json").exists();
    let prefs = Preferences::load(&data_dir);
    let closet = Closet::load(&data_dir);
    let win_size = window_size_for(prefs.height);

    let actions: Arc<Mutex<VecDeque<AppAction>>> = Arc::new(Mutex::new(VecDeque::new()));
    let initial_dances = {
        Dance::set_folder(prefs.motions_dir.clone());
        dance_pairs(&Dance::here())
    };
    let initial_snap = MenuSnapshot {
        style: closet.worn().clone(),
        presets: closet.all(),
        mode: Mode::Idle,
        seated: false,
        on_chair: false,
        aloft: false,
        dances: initial_dances,
        countdown: None,
        prefs_flags: menu::PrefsFlags::from(&prefs),
    };
    let shared_snapshot = Arc::new(Mutex::new(initial_snap.clone()));

    let state = FloaterState::new(
        prefs,
        closet,
        Arc::clone(&actions),
        Arc::clone(&shared_snapshot),
    );

    let mut app = App::new(AppSpec::new(
        "openwaifu",
        (1.0, 1.0),
        RootState::default,
        root_view,
    ))
    .windowless()
    .keep_running();

    let app_handle = app.handle();

    let mut options = OverlayOptions::default();
    options.display = DisplayTarget::Primary;
    options.level = OverlayLevel::Status;
    options.keys = KeyPolicy::None;
    options.input = OverlayInput::Regions;

    let spec = OverlaySpec::new("openwaifu-mascot", (win_size.x, win_size.y), floater_view)
        .options(options)
        .poll(floater_poll)
        .compositor(MascotCompositor::default());

    let handle = app.overlay(spec, state);
    let hooks = setup_windows(&mut app, handle.clone());

    let tray_snap = Arc::clone(&shared_snapshot);
    let wake_handle = handle.clone();
    let _tray = AppTray::new(
        &initial_snap,
        move || {
            let mut snap = tray_snap.lock().unwrap_or_else(|e| e.into_inner()).clone();
            snap.dances = dance_pairs(&Dance::here());
            snap
        },
        Arc::clone(&actions),
        move || {
            wake_handle.update(|_, _| {});
        },
    )
    .ok();

    let handle_for_state = handle.clone();
    let app_for_state = app_handle.clone();
    handle.update(move |s, tx| {
        s.handle = Some(handle_for_state);
        s.app_handle = Some(app_for_state);
        s.hooks = hooks;
        s.request_refresh_login_item();
        s.bootstrap(
            open_welcome,
            open_settings,
            open_customise,
            has_saved_style,
            tx,
        );
    });

    app.run();
}
