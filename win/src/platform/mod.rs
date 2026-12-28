//! What the mascot learns from Windows and does with it. Everything seen of other apps is turned into a kind of app or a
//! yes or no on the spot: window titles, addresses and names of apps are never kept, passed on or logged.

pub mod browser;
pub mod lookout;
pub mod screens;
pub mod senses;
pub mod sound;
pub mod spotter;

use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::{BOOL, CloseHandle, FALSE, HWND, LPARAM, TRUE};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoIncrementMTAUsage, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
};
use windows::core::PWSTR;

/// A panic on another thread must not take her down as well.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Tells a background thread that it is time to go.
#[derive(Default)]
pub(crate) struct Stop {
    asked: Mutex<bool>,
    bell: Condvar,
}

impl Stop {
    pub(crate) fn asked(&self) -> bool {
        *lock(&self.asked)
    }

    /// Rests for `time`, or less when asked to stop. True means stop.
    pub(crate) fn rest(&self, time: Duration) -> bool {
        let guard = lock(&self.asked);
        let (guard, _) = self
            .bell
            .wait_timeout_while(guard, time, |asked| !*asked)
            .unwrap_or_else(PoisonError::into_inner);
        *guard
    }

    fn ask(&self) {
        *lock(&self.asked) = true;
        self.bell.notify_all();
    }
}

/// A background thread that ends, and is waited for, when this is dropped.
pub(crate) struct Worker {
    stop: Arc<Stop>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// `None` when Windows gives us no thread. The next glance tries again.
    pub(crate) fn start(name: &str, work: impl FnOnce(&Stop) + Send + 'static) -> Option<Worker> {
        let stop = Arc::new(Stop::default());
        let theirs = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name(name.into())
            .spawn(move || work(&theirs))
            .ok()?;
        Some(Worker {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.ask();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// COM on a background thread, for as long as this lives. Make it before any COM object, so it is dropped after them.
pub(crate) struct Com(bool);

impl Com {
    pub(crate) fn enter() -> Com {
        // The `windows` crate keeps WinRT factories for the whole run. Without this, their DLLs could be unloaded when a
        // worker ends, and the next worker would call into nothing.
        static KEEP: OnceLock<bool> = OnceLock::new();
        KEEP.get_or_init(|| unsafe { CoIncrementMTAUsage() }.is_ok());
        Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}

pub(crate) fn pid_of(window: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid
}

pub(crate) fn class_of(window: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(window, &mut buf) };
    String::from_utf16_lossy(&buf[..usize::try_from(n).unwrap_or(0)])
}

/// The file name of a program, such as `chrome.exe`, without its folder. Only for telling its kind; do not keep it.
pub(crate) fn exe_of(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        read.ok()?;
    }
    let path = &buf[..(len as usize).min(buf.len())];
    let start = path
        .iter()
        .rposition(|&c| c == u16::from(b'\\'))
        .map_or(0, |i| i + 1);
    Some(String::from_utf16_lossy(&path[start..]))
}

/// The window in front and the program it belongs to.
pub(crate) fn front() -> Option<(HWND, String)> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() {
        return None;
    }
    let pid = pid_of(window);
    let exe = exe_of(pid)?;
    if exe.eq_ignore_ascii_case("ApplicationFrameHost.exe") {
        // Store apps live inside a frame that belongs to Windows.
        if let Some(inner) = guest(window, pid).and_then(exe_of) {
            return Some((window, inner));
        }
    }
    Some((window, exe))
}

struct Guest {
    host: u32,
    found: Option<u32>,
}

fn guest(frame: HWND, host: u32) -> Option<u32> {
    unsafe extern "system" fn look(child: HWND, out: LPARAM) -> BOOL {
        // SAFETY: `out` is the `Guest` below, which outlives the enumeration and is used by nothing else meanwhile.
        let out = unsafe { &mut *(out.0 as *mut Guest) };
        let pid = pid_of(child);
        if pid != 0 && pid != out.host && class_of(child) == "Windows.UI.Core.CoreWindow" {
            out.found = Some(pid);
            return FALSE;
        }
        TRUE
    }
    let mut out = Guest { host, found: None };
    let _ = unsafe { EnumChildWindows(frame, Some(look), LPARAM(&raw mut out as isize)) };
    out.found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_worker_ends_at_once_when_dropped() {
        let began = Instant::now();
        let rounds = Arc::new(Mutex::new(0));
        let theirs = Arc::clone(&rounds);
        let worker = Worker::start("test", move |stop| {
            while !stop.rest(Duration::from_secs(60)) {
                *lock(&theirs) += 1;
            }
        });
        assert!(worker.is_some());
        drop(worker);
        assert!(began.elapsed() < Duration::from_secs(10));
        assert_eq!(*lock(&rounds), 0);
        // The thread is gone and has let go.
        assert_eq!(Arc::strong_count(&rounds), 1);
    }

    #[test]
    fn a_program_is_named_without_its_folder() {
        let name = exe_of(std::process::id()).expect("our own name");
        assert!(!name.contains('\\') && name.to_ascii_lowercase().ends_with(".exe"));
        assert_eq!(exe_of(0), None);
    }
}
