//! What kind of app is in front, and which kinds make sound, listen or fill the screen. Kinds only: the name of a program is
//! looked up in the list in `core/activity.rs` and dropped, and titles of windows, songs and films are never asked for.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::Foundation::AsyncStatus;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Media,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
};
use windows::Media::MediaPlaybackType;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, EDataFlow, ERole, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eCommunications, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{GWL_STYLE, GetWindowLongW, IsZoomed, WS_CAPTION};
use windows::core::Interface;

use super::screens::RealPixels;
use super::senses::away;
use super::spotter::bounds;
use super::{Com, Stop, Worker, exe_of, front, lock};
use crate::core::activity::{AppKind, Sight};

const PAUSE: Duration = Duration::from_millis(1500);

/// Looks on another thread, because asking Windows who is making sound takes long enough for her to stumble.
#[derive(Default)]
pub struct Lookout {
    latest: Arc<Mutex<Option<Sight>>>,
    worker: Mutex<Option<Worker>>,
}

impl Lookout {
    /// Looks at nothing until the first `glance`.
    pub fn new() -> Self {
        Self::default()
    }

    /// What was seen last. `None` until the first look is done.
    pub fn glance(&self) -> Option<Sight> {
        let mut worker = lock(&self.worker);
        if worker.is_none() {
            let latest = Arc::clone(&self.latest);
            *worker = Worker::start("lookout", move |stop| watch(stop, &latest));
        }
        lock(&self.latest).clone()
    }

    /// Stops looking and forgets what was seen. The next `glance` starts again.
    pub fn stop(&self) {
        let mut worker = lock(&self.worker);
        *worker = None; // waits for the thread
        *lock(&self.latest) = None;
    }
}

impl Drop for Lookout {
    fn drop(&mut self) {
        self.stop();
    }
}

fn watch(stop: &Stop, latest: &Mutex<Option<Sight>>) {
    let _com = Com::enter();
    let _real = RealPixels::enter();
    let devices: Option<IMMDeviceEnumerator> =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok();
    let mut player = Player::default();
    loop {
        let sight = read(stop, devices.as_ref(), &mut player);
        if stop.asked() {
            return;
        }
        *lock(latest) = Some(sight);
        if stop.rest(PAUSE) {
            return;
        }
    }
}

fn read(stop: &Stop, devices: Option<&IMMDeviceEnumerator>, player: &mut Player) -> Sight {
    let mut s = Sight {
        away: away(),
        ..Default::default()
    };
    if let Some((window, exe)) = front() {
        s.front = AppKind::of(&exe);
        if showing(window) {
            s.awake.insert(s.front);
        }
    }
    if let Some(devices) = devices {
        // Calls may use another device than everything else.
        for role in [eConsole, eCommunications] {
            let _ = active(devices, eRender, role, |kind| {
                s.sounding.insert(kind);
            });
            let _ = active(devices, eCapture, role, |kind| {
                s.microphone.insert(kind);
            });
        }
    }
    // Windows only tells administrators which programs keep the screen on, so a film in a window is told from the media
    // controls. They do not say whose film it is without giving its name, so it counts for whoever is heard.
    let heard: Vec<AppKind> = [AppKind::Browser, AppKind::Video]
        .into_iter()
        .filter(|k| s.sounding.contains(k) && !s.awake.contains(k))
        .collect();
    if !heard.is_empty() && player.shows_video(stop) {
        s.awake.extend(heard);
    }
    s
}

/// Calls `note` with the kind of each app that plays (`eRender`) or records (`eCapture`) right now. Fails without such a device.
fn active(
    devices: &IMMDeviceEnumerator,
    flow: EDataFlow,
    role: ERole,
    mut note: impl FnMut(AppKind),
) -> windows::core::Result<()> {
    unsafe {
        let device = devices.GetDefaultAudioEndpoint(flow, role)?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            // One that ends meanwhile must not hide the others.
            let Ok(session) = sessions.GetSession(i) else {
                continue;
            };
            if !session
                .GetState()
                .is_ok_and(|s| s == AudioSessionStateActive)
            {
                continue;
            }
            let pid = session
                .cast::<IAudioSessionControl2>()
                .and_then(|s| s.GetProcessId());
            if let Some(exe) = pid.ok().and_then(exe_of) {
                note(AppKind::of(&exe));
            }
        }
    }
    Ok(())
}

/// Whether the window in front has the screen to itself: slides, a film, a game.
fn showing(window: HWND) -> bool {
    let state = unsafe { SHQueryUserNotificationState() }.unwrap_or_default();
    state == QUNS_PRESENTATION_MODE
        || state == QUNS_RUNNING_D3D_FULL_SCREEN
        // "Busy" may be about a window on another screen, so this one has to fill its own as well.
        || (fills_screen(window) && (state == QUNS_BUSY || !framed(window)))
}

fn framed(window: HWND) -> bool {
    let style = unsafe { GetWindowLongW(window, GWL_STYLE) } as u32;
    style & WS_CAPTION.0 == WS_CAPTION.0
}

fn fills_screen(window: HWND) -> bool {
    // A maximised window also covers everything when the taskbar hides itself.
    if unsafe { IsZoomed(window) }.as_bool() && framed(window) {
        return false;
    }
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return false;
    }
    bounds(window).is_some_and(|w| covers(w, info.rcMonitor))
}

fn covers(w: RECT, screen: RECT) -> bool {
    w.left <= screen.left
        && w.top <= screen.top
        && w.right >= screen.right
        && w.bottom >= screen.bottom
}

/// The media controls of Windows, asked only whether a video is playing.
#[derive(Default)]
struct Player {
    media: Option<Media>,
    /// When to try again after Windows had none to offer.
    again: Option<Instant>,
}

impl Player {
    fn shows_video(&mut self, stop: &Stop) -> bool {
        if self.media.is_none() {
            if self.again.is_some_and(|t| Instant::now() < t) {
                return false;
            }
            self.media = ask(stop);
            self.again = Some(Instant::now() + Duration::from_secs(60));
        }
        self.media
            .as_ref()
            .is_some_and(|m| plays_video(m).unwrap_or(false))
    }
}

fn plays_video(media: &Media) -> windows::core::Result<bool> {
    let info = media.GetCurrentSession()?.GetPlaybackInfo()?;
    Ok(info.PlaybackStatus()? == Playback::Playing
        && info.PlaybackType()?.Value()? == MediaPlaybackType::Video)
}

/// Waits a second at most, so `stop` never hangs on it.
fn ask(stop: &Stop) -> Option<Media> {
    let request = Media::RequestAsync().ok()?;
    let until = Instant::now() + Duration::from_secs(1);
    while request.Status().ok()? == AsyncStatus::Started {
        if Instant::now() > until || stop.rest(Duration::from_millis(20)) {
            let _ = request.Cancel();
            return None;
        }
    }
    request.GetResults().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_nothing_until_asked_and_stops_twice() {
        fn shared<T: Send + Sync>(_: &T) {}
        let l = Lookout::new();
        shared(&l);
        assert!(lock(&l.worker).is_none());
        *lock(&l.latest) = Some(Sight::default());
        l.stop();
        l.stop();
        assert!(lock(&l.worker).is_none());
        assert!(lock(&l.latest).is_none());
    }

    #[test]
    fn full_screen_means_all_of_it() {
        let r = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let screen = r(-1920, 0, 0, 1080);
        assert!(covers(screen, screen));
        assert!(covers(r(-1928, -8, 8, 1088), screen));
        assert!(!covers(r(-1920, 0, 0, 1032), screen));
        assert!(!covers(r(0, 0, 1920, 1080), screen));
    }
}
