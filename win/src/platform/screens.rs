//! Screens, and the three ways of counting on them:
//! - physical pixels, from the top left, as Windows counts;
//! - "BU" (bottom-up) points: pixels divided by the primary screen's scale, up from the bottom left of the primary
//!   screen. The mascot lives in these, on every screen, as she does on the Mac;
//! - points of one screen, down from its own top left and in its own scale, as Rune places overlays.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use glam::Vec2;
use windows::Win32::Foundation::{BOOL, LPARAM, POINT, RECT, TRUE};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW,
    HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor,
    MDT_EFFECTIVE_DPI, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, MONITORINFOF_PRIMARY};
use windows::core::PCWSTR;

use super::lock;
use crate::core::ledges::Rect;

#[derive(Clone, Copy, Debug)]
pub struct ScreenInfo {
    pub hmonitor: isize,
    pub primary: bool,
    /// Left, top, width and height in physical pixels.
    pub frame_px: (i32, i32, i32, i32),
    /// The same without the taskbar.
    pub work_px: (i32, i32, i32, i32),
    pub scale: f32,
    pub refresh_hz: u32,
    /// In BU points.
    pub frame: Rect,
    pub work: Rect,
}

/// Where BU points start and how big they are.
#[derive(Clone, Copy)]
struct Space {
    ox: i32,
    oy: i32,
    scale: f32,
    height: f32,
}

impl Space {
    fn new(frame_px: (i32, i32, i32, i32), scale: f32) -> Space {
        Space {
            ox: frame_px.0,
            oy: frame_px.1,
            scale,
            height: frame_px.3 as f32 / scale,
        }
    }

    fn of(primary: &ScreenInfo) -> Space {
        Space::new(primary.frame_px, primary.scale)
    }

    fn point(self, px: i32, py: i32) -> Vec2 {
        Vec2::new(
            (px - self.ox) as f32 / self.scale,
            self.height - (py - self.oy) as f32 / self.scale,
        )
    }

    fn rect(self, (left, top, width, height): (i32, i32, i32, i32)) -> Rect {
        let low = self.point(left, top + height);
        Rect::new(
            low.x,
            low.y,
            width as f32 / self.scale,
            height as f32 / self.scale,
        )
    }
}

/// Counts in real pixels on this thread while it lives, whatever the program was started with.
pub(crate) struct RealPixels(DPI_AWARENESS_CONTEXT);

impl RealPixels {
    pub(crate) fn enter() -> RealPixels {
        RealPixels(unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
        })
    }
}

impl Drop for RealPixels {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe { SetThreadDpiAwarenessContext(self.0) };
        }
    }
}

pub fn px_to_bu(px: i32, py: i32) -> Vec2 {
    Space::of(&primary_screen()).point(px, py)
}

/// A rectangle in pixels, as Windows gives it, in BU points.
pub(crate) fn px_rect_to_bu(r: RECT) -> Rect {
    Space::of(&primary_screen()).rect(sides(r))
}

/// From points counted down from the top of the primary screen, as Rune's desktop pointer gives them.
pub fn top_down_logical_to_bu(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, Space::of(&primary_screen()).height - y)
}

/// Where to put an overlay whose bottom left corner belongs at `home`. `win_w` and `win_h` are the size given to Rune, which
/// draws it in the scale of `screen`. On a screen whose scale differs from the primary one, a window of `h` BU points is
/// therefore `h * primary.scale / screen.scale` high here. The bottom left corner lands exactly on `home` either way.
pub fn bu_rect_to_monitor_local(
    home_x: f32,
    home_y: f32,
    win_w: f32,
    win_h: f32,
    screen: &ScreenInfo,
    primary: &ScreenInfo,
) -> (isize, (f32, f32)) {
    let _ = win_w; // the left edge is the same however wide it is
    let space = Space::of(primary);
    // From this screen's top left corner in pixels, the only measure both screens share.
    let left = (space.ox - screen.frame_px.0) as f32 + home_x * space.scale;
    let bottom = (space.oy - screen.frame_px.1) as f32 + (space.height - home_y) * space.scale;
    (
        screen.hmonitor,
        (left / screen.scale, bottom / screen.scale - win_h),
    )
}

/// What Windows says about a screen, before the primary one is known.
struct Raw {
    hmonitor: isize,
    primary: bool,
    frame_px: (i32, i32, i32, i32),
    work_px: (i32, i32, i32, i32),
    scale: f32,
    refresh_hz: u32,
}

fn arrange(raw: &[Raw]) -> Vec<ScreenInfo> {
    let Some(first) = raw.iter().find(|r| r.primary).or(raw.first()) else {
        return Vec::new();
    };
    let space = Space::new(first.frame_px, first.scale);
    raw.iter()
        .map(|r| ScreenInfo {
            hmonitor: r.hmonitor,
            primary: r.hmonitor == first.hmonitor,
            frame_px: r.frame_px,
            work_px: r.work_px,
            scale: r.scale,
            refresh_hz: r.refresh_hz,
            frame: space.rect(r.frame_px),
            work: space.rect(r.work_px),
        })
        .collect()
}

/// Left, top, width and height.
fn sides(r: RECT) -> (i32, i32, i32, i32) {
    (r.left, r.top, r.right - r.left, r.bottom - r.top)
}

fn ask(monitor: HMONITOR) -> Option<Raw> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `cbSize` tells Windows that this is the longer structure with the name in it.
    if !unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast()) }.as_bool() {
        return None;
    }
    let frame_px = sides(info.monitorInfo.rcMonitor);
    if frame_px.2 <= 0 || frame_px.3 <= 0 {
        return None;
    }
    let (mut dpi, mut dpi_y) = (0, 0);
    let known = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
    if known.is_err() || dpi == 0 {
        dpi = 96;
    }
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let name = PCWSTR(info.szDevice.as_ptr());
    let known = unsafe { EnumDisplaySettingsW(name, ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool();
    Some(Raw {
        hmonitor: monitor.0 as isize,
        primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        frame_px,
        work_px: sides(info.monitorInfo.rcWork),
        scale: dpi as f32 / 96.0,
        // 0 and 1 mean "whatever the screen does by itself".
        refresh_hz: if known && mode.dmDisplayFrequency > 1 {
            mode.dmDisplayFrequency
        } else {
            60
        },
    })
}

fn look() -> Vec<ScreenInfo> {
    unsafe extern "system" fn note(monitor: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        // SAFETY: `out` is the list below, which outlives the enumeration and is used by nothing else meanwhile.
        unsafe { &mut *(out.0 as *mut Vec<HMONITOR>) }.push(monitor);
        TRUE
    }
    let _real = RealPixels::enter();
    let mut found: Vec<HMONITOR> = Vec::new();
    let _ = unsafe {
        EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(note),
            LPARAM(&raw mut found as isize),
        )
    };
    let raw: Vec<Raw> = found.into_iter().filter_map(ask).collect();
    arrange(&raw)
}

/// She asks many times a frame, and screens rarely change, so an answer is good for half a second.
const FRESH: Duration = Duration::from_millis(500);
static SEEN: Mutex<Option<(Instant, Vec<ScreenInfo>)>> = Mutex::new(None);

/// Empty only when Windows has no screen to offer, as when a remote session is going away.
pub fn screens() -> Vec<ScreenInfo> {
    let mut seen = lock(&SEEN);
    if let Some((when, list)) = &*seen
        && when.elapsed() < FRESH
    {
        return list.clone();
    }
    let list = look();
    *seen = Some((Instant::now(), list.clone()));
    list
}

/// Stands in when there is no screen at all, as on the Mac.
fn nowhere() -> ScreenInfo {
    let px = (0, 0, 1200, 800);
    let frame = Rect::new(0.0, 0.0, 1200.0, 800.0);
    ScreenInfo {
        hmonitor: 0,
        primary: true,
        frame_px: px,
        work_px: px,
        scale: 1.0,
        refresh_hz: 60,
        frame,
        work: frame,
    }
}

pub fn primary_screen() -> ScreenInfo {
    screens()
        .into_iter()
        .find(|s| s.primary)
        .unwrap_or_else(nowhere)
}

fn pick(list: &[ScreenInfo], p: Vec2) -> Option<ScreenInfo> {
    let probe = Vec2::new(p.x, p.y + 2.0);
    let away = |r: Rect| {
        let dx = (r.min_x() - probe.x).max(0.0).max(probe.x - r.max_x());
        let dy = (r.min_y() - probe.y).max(0.0).max(probe.y - r.max_y());
        dx.hypot(dy)
    };
    list.iter()
        .find(|s| s.frame.contains(probe.x, probe.y))
        .or_else(|| {
            list.iter()
                .min_by(|a, b| away(a.frame).total_cmp(&away(b.frame)))
        })
        .copied()
}

/// The screen a point is on, or the nearest one.
pub fn screen_for(p: Vec2) -> ScreenInfo {
    pick(&screens(), p).unwrap_or_else(nowhere)
}

pub fn work_area_for(p: Vec2) -> Rect {
    screen_for(p).work
}

pub fn cursor_pos_bu() -> Vec2 {
    let _real = RealPixels::enter();
    let mut p = POINT::default();
    // Refused while the screen is locked. The corner of the screen will do then.
    let _ = unsafe { GetCursorPos(&mut p) };
    px_to_bu(p.x, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4K primary at 150 %, a full HD screen at 100 % to its left and a bit lower, and one at 200 % to its right and higher.
    fn desk() -> Vec<ScreenInfo> {
        let raw = |hmonitor, primary, frame_px: (i32, i32, i32, i32), scale: f32| Raw {
            hmonitor,
            primary,
            frame_px,
            work_px: (
                frame_px.0,
                frame_px.1,
                frame_px.2,
                frame_px.3 - (48.0 * scale) as i32,
            ),
            scale,
            refresh_hz: 60,
        };
        arrange(&[
            raw(7, false, (-1920, 300, 1920, 1080), 1.0),
            raw(8, true, (0, 0, 3840, 2160), 1.5),
            raw(9, false, (3840, -600, 2880, 1800), 2.0),
        ])
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.02
    }

    /// Left, top, right and bottom in pixels of a window that Rune puts at a point of a screen.
    fn placed(s: &ScreenInfo, (x, y): (f32, f32), w: f32, h: f32) -> (f32, f32, f32, f32) {
        let left = s.frame_px.0 as f32 + x * s.scale;
        let top = s.frame_px.1 as f32 + y * s.scale;
        (left, top, left + w * s.scale, top + h * s.scale)
    }

    #[test]
    fn the_primary_screen_counts_up_from_its_bottom_left() {
        let d = desk();
        assert_eq!(d[1].frame, Rect::new(0.0, 0.0, 2560.0, 1440.0));
        assert_eq!(d[1].work, Rect::new(0.0, 48.0, 2560.0, 1392.0));
        let s = Space::of(&d[1]);
        assert_eq!(s.point(0, 0), Vec2::new(0.0, 1440.0));
        assert_eq!(s.point(3840, 2160), Vec2::new(2560.0, 0.0));
    }

    #[test]
    fn other_screens_use_the_primary_scale() {
        let d = desk();
        assert_eq!(d[0].frame, Rect::new(-1280.0, 520.0, 1280.0, 720.0));
        assert_eq!(d[2].frame, Rect::new(2560.0, 640.0, 1920.0, 1200.0));
    }

    #[test]
    fn pixels_survive_the_way_there_and_back() {
        let d = desk();
        let primary = d[1];
        for s in &d {
            let (l, t, w, h) = s.frame_px;
            for (px, py) in [
                (l, t),
                (l + w, t + h),
                (l + w / 3, t + h / 4),
                (l + 1, t + h - 1),
            ] {
                let p = Space::of(&primary).point(px, py);
                let (id, at) = bu_rect_to_monitor_local(p.x, p.y, 0.0, 0.0, s, &primary);
                let back = placed(s, at, 0.0, 0.0);
                assert_eq!(id, s.hmonitor);
                assert!(
                    near(back.0, px as f32) && near(back.1, py as f32),
                    "{px},{py} came back as {back:?}"
                );
            }
        }
    }

    #[test]
    fn a_window_stands_on_the_same_pixel_whatever_the_scale() {
        let d = desk();
        let primary = d[1];
        for s in &d {
            // Standing in the bottom left corner of each screen.
            let (_, at) = bu_rect_to_monitor_local(s.frame.x, s.frame.y, 300.0, 400.0, s, &primary);
            let (l, t, _, h) = s.frame_px;
            let p = placed(s, at, 300.0, 400.0);
            assert!(near(p.0, l as f32) && near(p.3, (t + h) as f32), "{p:?}");
            assert!(near(at.0, 0.0) && near(at.1, h as f32 / s.scale - 400.0));
        }
    }

    #[test]
    fn a_window_sized_for_its_screen_fits_the_far_corner() {
        let d = desk();
        let primary = d[1];
        for s in &d {
            let (w, h) = (300.0, 400.0); // BU points
            let k = primary.scale / s.scale;
            let (x, y) = (s.frame.max_x() - w, s.frame.max_y() - h);
            let (_, at) = bu_rect_to_monitor_local(x, y, w * k, h * k, s, &primary);
            let p = placed(s, at, w * k, h * k);
            let right = (s.frame_px.0 + s.frame_px.2) as f32;
            assert!(near(p.1, s.frame_px.1 as f32), "top: {p:?}");
            assert!(near(p.2, right), "right: {p:?}");
        }
    }

    #[test]
    fn a_primary_screen_away_from_zero_still_works() {
        let s = Space::new((100, 50, 1920, 1080), 1.25);
        assert_eq!(s.point(100, 50), Vec2::new(0.0, 864.0));
        assert_eq!(
            s.rect((100, 1030, 125, 100)),
            Rect::new(0.0, 0.0, 100.0, 80.0)
        );
    }

    #[test]
    fn a_point_finds_its_screen_or_the_nearest() {
        let d = desk();
        let at = |x, y| pick(&d, Vec2::new(x, y)).map(|s| s.hmonitor);
        assert_eq!(at(100.0, 100.0), Some(8));
        assert_eq!(at(-100.0, 600.0), Some(7));
        assert_eq!(at(3000.0, 700.0), Some(9));
        assert_eq!(at(-900.0, 0.0), Some(7), "below the left screen");
        assert_eq!(at(9000.0, 5000.0), Some(9), "far off");
        assert_eq!(at(100.0, -1.0), Some(8), "feet a hair under the edge");
        assert!(pick(&[], Vec2::ZERO).is_none());
    }

    #[test]
    fn this_computer_can_be_read() {
        let p = primary_screen();
        assert!(p.scale > 0.0 && p.refresh_hz > 0 && p.frame.w > 0.0);
        assert!(p.frame.x == 0.0 && p.frame.y.abs() < 0.01);
        let top = top_down_logical_to_bu(10.0, 0.0);
        assert!(near(top.y, p.frame.h) && top.x == 10.0);
        assert!(cursor_pos_bu().is_finite());
        assert!(work_area_for(Vec2::new(10.0, 10.0)).w > 0.0);
    }
}
