//! Adds the welcome, settings, customise and timer windows to the running app and keeps them in step with the one on the
//! desktop, and draws them without a screen for checks.

use std::path::Path;

use rune::tooling::headless::HeadlessStepperConfig;
use rune::{App, AppSpec, OverlayHandle};

use crate::app::floater::{FloaterContext, FloaterHooks, FloaterState, RootState};
use crate::app::{customise, room, settings, welcome};
use crate::core::prefs::Preferences;
use crate::core::style::{Preset, Style};
use crate::render::stage::GpuStage;

/// Registers the windows, all closed, and returns what the floater calls to open and update them. Pass this to
/// `run_live_with_setup`. Closing a window only hides it.
pub fn install_windows(
    app: &mut App<RootState>,
    floater: OverlayHandle<FloaterState>,
) -> FloaterHooks {
    let (welcome, _) = app.window(welcome::welcome_spec(floater.clone()));
    let (settings, _) = app.window(settings::settings_spec(floater.clone()));
    let (customise, _) = app.window(customise::customise_spec(floater.clone()));
    let (timer, _) = app.window(customise::timer_spec(floater));

    let me = settings.clone();
    settings.update(move |s, _| s.me = Some(me));
    let me = customise.clone();
    customise.update(move |s, _| s.me = Some(me));

    let mut hooks = FloaterHooks::default();

    let window = welcome.clone();
    hooks.open_welcome = Some(Box::new(move |ctx: &FloaterContext| {
        let (who, prefs) = (ctx.style.nature, ctx.prefs.clone());
        window.update(move |s, _| s.begin(who, prefs));
        window.open();
    }));

    let window = settings.clone();
    hooks.open_settings = Some(Box::new(move |ctx: &FloaterContext| {
        let (style, presets, prefs) = (ctx.style.clone(), ctx.presets.clone(), ctx.prefs.clone());
        window.update(move |s, tx| s.begin(style, presets, prefs, tx));
        window.open();
    }));

    let window = customise.clone();
    hooks.open_customise = Some(Box::new(move |ctx: &FloaterContext| {
        let (style, presets) = (ctx.style.clone(), ctx.presets.clone());
        window.update(move |s, _| s.begin(style, presets));
        window.open();
    }));

    hooks.open_other_timer = Some(Box::new(move |_: &FloaterContext| {
        timer.update(|s, tx| s.begin(tx));
        timer.open();
    }));

    let (a, b) = (settings.clone(), customise.clone());
    hooks.on_style_changed = Some(Box::new(move |style: &Style| {
        let style = style.clone();
        let same = style.clone();
        a.update(move |s, tx| s.dress(style, tx));
        b.update(move |s, _| s.follow(same));
    }));

    let (a, b) = (settings.clone(), customise);
    hooks.on_presets_changed = Some(Box::new(move |presets: &[Preset]| {
        let presets = presets.to_vec();
        let same = presets.clone();
        a.update(move |s, _| s.presets = presets);
        b.update(move |s, _| s.presets = same);
    }));

    hooks.on_prefs_changed = Some(Box::new(move |prefs: &Preferences| {
        let prefs = prefs.clone();
        let same = prefs.clone();
        settings.update(move |s, _| s.prefs = prefs);
        welcome.update(move |s, _| s.prefs = same);
    }));

    hooks
}

/// Draws a window without showing it and saves it as a PNG at twice its size in points. `which` is `welcome`, `welcome-tips`,
/// `settings`, `customise` or `timer`, with `-dark` behind it for dark mode.
pub fn render_ui_snapshot(which: &str, out: &Path) -> Result<(), String> {
    let (name, dark) = match which.strip_suffix("-dark") {
        Some(name) => (name, true),
        None => (which, false),
    };
    match name {
        "welcome" => shoot(welcome::render_welcome_preview(), dark, out),
        "welcome-tips" => shoot(welcome::render_welcome_tips_preview(), dark, out),
        "settings" => shoot(settings::render_settings_preview(), dark, out),
        "customise" => shoot(customise::render_customise_preview(), dark, out),
        "timer" => shoot(customise::render_timer_preview(), dark, out),
        _ => Err(format!("no window called {which}")),
    }
}

fn shoot<S: 'static>(spec: AppSpec<S>, dark: bool, out: &Path) -> Result<(), String> {
    rune::gpu::register_wgsl_compiler();
    let config = HeadlessStepperConfig::default().scale(2.0).dark(dark);
    let mut stepper = App::new(spec).headless_stepper(config)?;
    // The first frame asks for the portraits; the later ones have them.
    stepper.step_frame()?;
    room::settle_portraits();
    for _ in 0..4 {
        stepper.step_frame()?;
    }
    let frame = stepper.read_rgba_buffer()?;
    GpuStage::save_png(out, frame.width, frame.height, &frame.bytes)
}
