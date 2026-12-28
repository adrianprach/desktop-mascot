//! Where windows are on screen, front ones first. What they are called or show is not asked for.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetLayeredWindowAttributes, GetWindowLongW, GetWindowRect, IsIconic,
    IsWindowVisible, LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT,
};

use super::screens::{RealPixels, px_rect_to_bu};
use super::{class_of, lock, pid_of};
use crate::core::ledges::Pane;

/// Smaller than this many pixels either way is a helper window that nobody sees.
const TINY: i32 = 16;

#[derive(Default)]
struct Memory {
    latest: Vec<Pane>,
    looked: Option<Instant>,
    whole: Option<Instant>,
    moved: Option<Instant>,
    /// Handles are 64 bits and get used again, so each window has a number of its own: by handle and program.
    ids: HashMap<(isize, u32), u32>,
    last: u32,
}

impl Memory {
    fn id(&mut self, window: isize, pid: u32) -> u32 {
        *self.ids.entry((window, pid)).or_insert_with(|| {
            self.last += 1;
            self.last
        })
    }

    fn all(&mut self) {
        // A closed window has no program any more.
        self.ids.retain(|&(w, pid), _| pid_of(handle(w)) == pid);
        self.latest = windows_in_front()
            .into_iter()
            .filter_map(|w| {
                let frame = visible(w)?;
                Some(Pane {
                    id: u64::from(self.id(w.0 as isize, pid_of(w))),
                    frame: px_rect_to_bu(frame),
                })
            })
            .collect();
    }

    /// Looks again at one window only and keeps the rest as they were.
    fn one(&mut self, id: u32) {
        let window = self.ids.iter().find(|&(_, &v)| v == id).map(|(&k, _)| k);
        let frame = window
            .filter(|&(w, pid)| pid_of(handle(w)) == pid)
            .and_then(|(w, _)| visible(handle(w)))
            .map(px_rect_to_bu);
        let id = u64::from(id);
        match frame {
            Some(frame) => {
                if let Some(pane) = self.latest.iter_mut().find(|p| p.id == id) {
                    pane.frame = frame;
                }
            }
            None => self.latest.retain(|p| p.id != id),
        }
    }

    fn place(&self, id: u32) -> Option<Pane> {
        self.latest.iter().find(|p| p.id == u64::from(id)).copied()
    }
}

/// Unlike on the Mac it has no thread of its own: Windows answers these questions straight away.
#[derive(Default)]
pub struct Spotter(Mutex<Memory>);

impl Spotter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Without a window to follow, looks at everything. Following one, it looks at that one each time, and at the others once a
    /// second, or more often while it is being moved.
    pub fn glance(&self, grip: Option<u32>) -> Vec<Pane> {
        let _real = RealPixels::enter();
        let mut m = lock(&self.0);
        let now = Instant::now();
        let within =
            |t: Option<Instant>, ms| t.is_some_and(|t| now - t < Duration::from_millis(ms));
        let pause = if within(m.moved, 1000) { 250 } else { 1000 };
        match grip {
            Some(id) if within(m.looked, 2000) => {
                let old = m.place(id);
                if within(m.whole, pause) {
                    m.one(id);
                } else {
                    m.all();
                    m.whole = Some(now);
                }
                if m.place(id) != old {
                    m.moved = Some(now);
                }
            }
            _ => {
                m.all();
                m.whole = Some(now);
            }
        }
        m.looked = Some(now);
        m.latest.clone()
    }

    /// Forgets where everything was. The numbers stay taken, so an old one never means another window.
    pub fn stop(&self) {
        let mut m = lock(&self.0);
        let last = m.last;
        *m = Memory {
            last,
            ..Default::default()
        };
    }
}

fn handle(window: isize) -> HWND {
    HWND(window as *mut c_void)
}

fn windows_in_front() -> Vec<HWND> {
    unsafe extern "system" fn note(window: HWND, out: LPARAM) -> BOOL {
        // SAFETY: `out` is the list below, which outlives the enumeration and is used by nothing else meanwhile.
        unsafe { &mut *(out.0 as *mut Vec<HWND>) }.push(window);
        TRUE
    }
    let mut found: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(note), LPARAM(&raw mut found as isize)) };
    found
}

fn attribute<T: Default>(window: HWND, which: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    let size = size_of::<T>() as u32;
    // SAFETY: Windows writes at most `size` bytes, and the two attributes asked for are a RECT and a number.
    let done = unsafe { DwmGetWindowAttribute(window, which, (&raw mut value).cast(), size) };
    done.is_ok().then_some(value)
}

/// The edges you see, in pixels. `GetWindowRect` alone includes a wide border that nobody sees.
pub(crate) fn bounds(window: HWND) -> Option<RECT> {
    attribute(window, DWMWA_EXTENDED_FRAME_BOUNDS).or_else(|| {
        let mut r = RECT::default();
        let done = unsafe { GetWindowRect(window, &mut r) };
        done.is_ok().then_some(r)
    })
}

fn is_shell(class: &str) -> bool {
    matches!(
        class,
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Progman" | "WorkerW"
    )
}

/// The edges of a window that is really there for the user, and nothing for any other.
fn visible(window: HWND) -> Option<RECT> {
    if !unsafe { IsWindowVisible(window) }.as_bool() || unsafe { IsIconic(window) }.as_bool() {
        return None;
    }
    let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
    let has = |flag: u32| style & flag == flag;
    // Overlays that clicks go through, such as those of graphics drivers, cover the whole screen without showing.
    if has(WS_EX_TOOLWINDOW.0) || has(WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) {
        return None;
    }
    if has(WS_EX_LAYERED.0) && faint(window) {
        return None;
    }
    let pid = pid_of(window);
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    // Store apps that were put to sleep, and windows on another virtual desktop.
    if attribute::<u32>(window, DWMWA_CLOAKED).is_some_and(|c| c != 0) {
        return None;
    }
    if is_shell(&class_of(window)) {
        return None;
    }
    bounds(window).filter(|r| r.right - r.left >= TINY && r.bottom - r.top >= TINY)
}

fn faint(window: HWND) -> bool {
    let (mut alpha, mut flags) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS::default());
    let known =
        unsafe { GetLayeredWindowAttributes(window, None, Some(&mut alpha), Some(&mut flags)) };
    known.is_ok() && flags.0 & LWA_ALPHA.0 != 0 && alpha <= 25
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn looks_and_forgets() {
        fn shared<T: Send + Sync>(_: &T) {}
        let s = Spotter::new();
        shared(&s);
        s.stop();
        let panes = s.glance(None);
        let ids: HashSet<u64> = panes.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), panes.len(), "every window has its own number");
        assert!(panes.iter().all(|p| p.frame.w > 0.0 && p.frame.h > 0.0));
        let nobody = s.glance(Some(u32::MAX));
        assert!(nobody.iter().all(|p| p.id != u64::from(u32::MAX)));
        s.stop();
        s.stop();
        assert!(lock(&s.0).latest.is_empty());
    }

    #[test]
    fn numbers_stay_and_are_never_given_twice() {
        let mut m = Memory::default();
        let a = m.id(0x1_0000_0010, 5);
        let b = m.id(0x10, 5);
        let c = m.id(0x10, 6);
        assert!(a != b && b != c && a != c);
        assert_eq!(m.id(0x1_0000_0010, 5), a);
        let s = Spotter(Mutex::new(m));
        s.stop();
        assert!(lock(&s.0).id(0x10, 5) > c);
    }

    #[test]
    fn the_taskbar_and_desktop_are_no_windows() {
        assert!(is_shell("Shell_TrayWnd") && is_shell("WorkerW") && is_shell("Progman"));
        assert!(!is_shell("Chrome_WidgetWin_1"));
    }
}
