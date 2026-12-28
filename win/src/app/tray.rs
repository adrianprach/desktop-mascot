use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use rune::login_item::{self, LoginItemOptions, LoginItemStatus};
use rune::{Tray, TrayError, TrayEvent, TrayIcon, TraySpec};
use tiny_skia::{BlendMode, Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

use crate::app::menu::{AppAction, MenuSnapshot, build_tray_menu, decode_action};

const APP_ID: &str = "local.desktop-mascot";

fn candidate_asset_paths(filename: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(dir.join("assets").join(filename));
            paths.push(dir.join(filename));
            if let Some(parent) = dir.parent() {
                paths.push(parent.join("assets").join(filename));
                if let Some(grand) = parent.parent() {
                    paths.push(grand.join("assets").join(filename));
                }
            }
        }
    }
    paths.push(PathBuf::from("assets").join(filename));
    paths
}

fn load_png_asset(filename: &str) -> Option<TrayIcon> {
    for path in candidate_asset_paths(filename) {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(icon) = TrayIcon::from_png(&bytes) {
                return Some(icon);
            }
        }
    }
    None
}

/// Rasterizes Noa peeking over the ledge (matching `art/menu-icon.svg`) into straight RGBA8
/// white pixels with an antialiased alpha mask for Rune's template tray tinting.
fn render_peeking_silhouette(size: u32) -> Vec<u8> {
    let mut pixmap = Pixmap::new(size, size).expect("non-zero tray icon pixmap");
    let scale = size as f32 / 18.0;
    let tf = Transform::from_scale(scale, scale);

    let mut solid = Paint::default();
    solid.set_color(Color::WHITE);
    solid.anti_alias = true;

    let mut clear = Paint::default();
    clear.set_color(Color::TRANSPARENT);
    clear.blend_mode = BlendMode::Clear;
    clear.anti_alias = true;

    // Hair silhouette (art/menu-icon.svg viewBox 0 0 18 18).
    let mut hair = PathBuilder::new();
    hair.move_to(3.4, 14.6);
    hair.cubic_to(3.3, 12.0, 3.5, 10.2, 4.3, 8.7);
    hair.cubic_to(2.9, 8.9, 1.6, 8.0, 0.7, 6.3);
    hair.cubic_to(2.2, 6.9, 3.8, 6.9, 5.2, 6.3);
    hair.cubic_to(4.0, 5.3, 3.2, 3.6, 3.4, 1.2);
    hair.cubic_to(4.2, 3.1, 5.4, 4.3, 7.1, 4.6);
    hair.cubic_to(8.2, 3.9, 9.2, 3.6, 10.2, 3.6);
    hair.cubic_to(14.1, 3.6, 16.0, 7.0, 15.9, 14.6);
    hair.close();
    if let Some(path) = hair.finish() {
        pixmap.fill_path(&path, &solid, FillRule::Winding, tf, None);
    }

    // Face cutout masked out of the hair silhouette.
    let mut face = PathBuilder::new();
    face.move_to(5.6, 15.0);
    face.line_to(5.75, 11.1);
    face.line_to(6.9, 11.4);
    face.line_to(7.9, 9.7);
    face.line_to(9.0, 11.4);
    face.line_to(9.9, 9.3);
    face.quad_to(11.6, 10.9, 13.4, 11.1);
    face.line_to(13.5, 15.0);
    face.close();
    if let Some(path) = face.finish() {
        pixmap.fill_path(&path, &clear, FillRule::Winding, tf, None);
    }

    // Half-lidded peeking eyes (rounded bottoms).
    const K: f32 = 0.552_284_8;
    for left in [6.7f32, 10.8] {
        let mut eye = PathBuilder::new();
        eye.move_to(left, 12.2);
        eye.line_to(left + 2.0, 12.2);
        eye.line_to(left + 2.0, 13.2);
        eye.cubic_to(left + 2.0, 13.2 + K, left + 1.0 + K, 14.2, left + 1.0, 14.2);
        eye.cubic_to(left + 1.0 - K, 14.2, left, 13.2 + K, left, 13.2);
        eye.close();
        if let Some(path) = eye.finish() {
            pixmap.fill_path(&path, &solid, FillRule::Winding, tf, None);
        }
    }

    // Ledge bar (x: 0.6..17.4, y: 15.2..16.7, rx: 0.75).
    let (x0, x1, y0, y1, r) = (0.6f32, 17.4f32, 15.2f32, 16.7f32, 0.75f32);
    let mut bar = PathBuilder::new();
    bar.move_to(x0 + r, y0);
    bar.line_to(x1 - r, y0);
    bar.cubic_to(x1 - r + r * K, y0, x1, y0 + r - r * K, x1, y0 + r);
    bar.cubic_to(x1, y1 - r + r * K, x1 - r + r * K, y1, x1 - r, y1);
    bar.line_to(x0 + r, y1);
    bar.cubic_to(x0 + r - r * K, y1, x0, y1 - r + r * K, x0, y1 - r);
    bar.cubic_to(x0, y0 + r - r * K, x0 + r - r * K, y0, x0 + r, y0);
    bar.close();
    if let Some(path) = bar.finish() {
        pixmap.fill_path(&path, &solid, FillRule::Winding, tf, None);
    }

    // Convert premultiplied pixmap alpha into straight white RGBA for template tinting.
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for px in pixmap.data().chunks_exact(4) {
        let a = px[3];
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            out.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    out
}

/// Builds the monochrome template tray icon (auto-tinted by Rune for light/dark taskbars).
/// Tries loading `assets/tray-32.png` / `assets/tray-64.png` next to the running executable first,
/// falling back to a crisp procedural peeking silhouette matching `art/menu-icon.svg`.
pub fn build_template_icon() -> TrayIcon {
    match (load_png_asset("tray-32.png"), load_png_asset("tray-64.png")) {
        (Some(icon32), Some(icon64)) => icon32.with_representation(icon64).template(true),
        (Some(icon32), None) => icon32.template(true),
        (None, Some(icon64)) => icon64.template(true),
        (None, None) => TrayIcon::rgba(32, 32, render_peeking_silhouette(32))
            .with_rgba(64, 64, render_peeking_silhouette(64))
            .template(true),
    }
}

/// System tray handle wrapping [`rune::Tray`]. Dropping it removes the notification icon.
pub struct AppTray {
    tray: Arc<Tray>,
}

impl AppTray {
    /// Creates the tray icon and wires `TrayEvent::MenuOpened` (synchronous live refresh) and
    /// `TrayEvent::Menu` (decodes [`AppAction`], enqueues it, and wakes the UI overlay).
    pub fn new<F, W>(
        initial_snapshot: &MenuSnapshot,
        snapshot_fn: F,
        actions: Arc<Mutex<VecDeque<AppAction>>>,
        wake: W,
    ) -> Result<Self, TrayError>
    where
        F: Fn() -> MenuSnapshot + Send + Sync + 'static,
        W: Fn() + Send + Sync + 'static,
    {
        let slot: Arc<OnceLock<Weak<Tray>>> = Arc::new(OnceLock::new());
        let slot_cb = Arc::clone(&slot);

        let icon = build_template_icon();
        let spec = TraySpec::new(APP_ID, "openwaifu", icon)
            .tooltip("openwaifu")
            .menu(build_tray_menu(initial_snapshot))
            .menu_on_primary_click(true);

        let tray = Arc::new(Tray::new(spec, move |event| match event {
            TrayEvent::MenuOpened => {
                let snap = snapshot_fn();
                if let Some(t) = slot_cb.get().and_then(Weak::upgrade) {
                    t.set_menu(build_tray_menu(&snap));
                }
            }
            TrayEvent::Menu(id) => {
                if let Some(action) = decode_action(&id) {
                    actions
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push_back(action);
                    wake();
                }
            }
            _ => {}
        })?);

        let _ = slot.set(Arc::downgrade(&tray));
        Ok(Self { tray })
    }

    /// Replaces the tray menu immediately from a fresh [`MenuSnapshot`].
    pub fn set_menu(&self, snap: &MenuSnapshot) {
        self.tray.set_menu(build_tray_menu(snap));
    }
}

fn login_options() -> LoginItemOptions {
    LoginItemOptions::new().app_id(APP_ID)
}

fn status_pair(status: LoginItemStatus) -> (bool, bool) {
    let is_on = matches!(
        status,
        LoginItemStatus::Enabled | LoginItemStatus::RequiresApproval
    );
    let waiting = matches!(status, LoginItemStatus::RequiresApproval);
    (is_on, waiting)
}

/// Queries Windows Startup Apps registration for `local.desktop-mascot`.
/// Returns `(is_on, waiting)` where `is_on` is true for `Enabled | RequiresApproval`.
/// Blocks on registry access — always call off the UI thread.
pub fn login_item_status() -> (bool, bool) {
    status_pair(login_item::status_with(&login_options()))
}

/// Enables or disables Windows Startup Apps registration for `local.desktop-mascot`.
/// Blocks on registry access — always call off the UI thread.
pub fn set_login_item(on: bool) -> Result<(bool, bool), String> {
    login_item::set_enabled_with(on, &login_options())
        .map(status_pair)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_template_icon_is_valid_alpha_mask() {
        let px = render_peeking_silhouette(32);
        assert_eq!(px.len(), 32 * 32 * 4);
        let opaque = px.chunks_exact(4).filter(|p| p[3] > 0).count();
        let transparent = px.chunks_exact(4).filter(|p| p[3] == 0).count();
        assert!(opaque > 100 && transparent > 100);
        for p in px.chunks_exact(4) {
            if p[3] == 0 {
                assert_eq!(p, &[0, 0, 0, 0]);
            } else {
                assert_eq!(&p[..3], &[255, 255, 255]);
            }
        }
    }

    #[test]
    fn status_pair_matches_approval_rules() {
        assert_eq!(status_pair(LoginItemStatus::Enabled), (true, false));
        assert_eq!(status_pair(LoginItemStatus::RequiresApproval), (true, true));
        assert_eq!(status_pair(LoginItemStatus::Disabled), (false, false));
        assert_eq!(status_pair(LoginItemStatus::NotFound), (false, false));
        assert_eq!(status_pair(LoginItemStatus::Unsupported), (false, false));
    }
}
