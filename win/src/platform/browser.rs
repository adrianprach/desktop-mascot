//! Whether the page in front is social media, and nothing else about it. The address is read from the address bar, compared with
//! the short list in `core/scrolling.rs` and forgotten straight away. Private windows are left alone, and so are pages
//! themselves: only the bars around them are searched. While you type an address it is not read.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, CUIAutomation8, IUIAutomation, IUIAutomation2, IUIAutomationElement,
    IUIAutomationValuePattern, TreeScope_Children, UIA_DocumentControlTypeId,
    UIA_EditControlTypeId, UIA_TabItemControlTypeId, UIA_ValuePatternId,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
use windows::core::Interface;

use super::{Com, Stop, Worker, front, lock};
use crate::core::scrolling::Feed;

const PAUSE: Duration = Duration::from_secs(2);
/// How long to leave a window without an address bar, such as a full screen video, before searching it again.
const RETRY: Duration = Duration::from_secs(10);
/// More parts than this around a page, and the search is given up.
const PARTS: usize = 600;

const BROWSERS: [&str; 10] = [
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "vivaldi.exe",
    "opera.exe",
    "arc.exe",
    "firefox.exe",
    "zen.exe",
    "waterfox.exe",
    "librewolf.exe",
];

/// The last answer. `round` goes up with each reset, so a look that began before it no longer counts.
#[derive(Default)]
struct Latest {
    social: bool,
    round: u64,
}

/// Asks the browser in front which page it shows, only to tell whether it is social media.
#[derive(Default)]
pub struct SiteReader {
    latest: Arc<Mutex<Latest>>,
    worker: Mutex<Option<Worker>>,
}

impl SiteReader {
    /// Asks nothing until the first `glance`.
    pub fn new() -> Self {
        Self::default()
    }

    /// What was seen last, while the next look is under way.
    pub fn glance(&self) -> bool {
        let mut worker = lock(&self.worker);
        if worker.is_none() {
            let latest = Arc::clone(&self.latest);
            *worker = Worker::start("sites", move |stop| watch(stop, &latest));
        }
        lock(&self.latest).social
    }

    /// Forgets what was seen last.
    pub fn reset(&self) {
        let mut latest = lock(&self.latest);
        latest.social = false;
        latest.round += 1;
    }

    /// Stops asking and forgets. The next `glance` starts again.
    pub fn stop(&self) {
        let mut worker = lock(&self.worker);
        *worker = None; // waits for the thread
        self.reset();
    }
}

impl Drop for SiteReader {
    fn drop(&mut self) {
        self.stop();
    }
}

fn watch(stop: &Stop, latest: &Mutex<Latest>) {
    let _com = Com::enter();
    let mut reader = None;
    loop {
        let round = lock(latest).round;
        let social = match front() {
            Some((_, exe)) if Feed::is_social_app(&exe) => true,
            Some((window, exe)) if is_browser(&exe) => {
                if reader.is_none() {
                    reader = Reader::new();
                }
                let nested = exe.eq_ignore_ascii_case("vivaldi.exe");
                reader
                    .as_mut()
                    .is_some_and(|r| r.social(window, nested, stop))
            }
            _ => false,
        };
        if stop.asked() {
            return;
        }
        {
            let mut latest = lock(latest);
            if latest.round == round {
                latest.social = social;
            }
        }
        if stop.rest(PAUSE) {
            return;
        }
    }
}

fn is_browser(exe: &str) -> bool {
    BROWSERS.iter().any(|b| exe.eq_ignore_ascii_case(b))
}

/// Whether the title of a window says that it is a private one. Being wrong here only means that she looks away.
fn is_private(title: &str) -> bool {
    const SIGNS: [&str; 14] = [
        "inprivate",
        "incognito",
        "private browsing",
        "private window",
        "tor browser",
        "(private)",
        // The same in some other languages.
        "inkognito",
        "incógnito",
        "privater modus",
        "privates fenster",
        "navigation privée",
        "navegación privada",
        "navegação privada",
        "navigazione anonima",
    ];
    let title = title.to_lowercase();
    SIGNS.iter().any(|s| title.contains(s))
}

/// An address and not, say, words to search for.
fn is_address(text: &str) -> bool {
    let text = text.trim();
    let host = text.split_once("://").map_or(text, |(_, rest)| rest);
    let host = host.split(['/', '?', '#']).next().unwrap_or(host);
    !text.contains(char::is_whitespace) && (host.contains('.') || text.contains("://"))
}

/// Stays on the thread that made it, as everything from COM here does.
struct Reader {
    automation: IUIAutomation,
    /// The address bar of the window in front, or when to search for it again. Only the bar, never what is in it.
    bar: Option<(HWND, Result<IUIAutomationElement, Instant>)>,
}

impl Reader {
    fn new() -> Option<Reader> {
        let newer: windows::core::Result<IUIAutomation2> =
            unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) };
        let automation = match newer {
            Ok(a) => {
                // A browser that hangs must not hold us up.
                unsafe {
                    let _ = a.SetConnectionTimeout(500);
                    let _ = a.SetTransactionTimeout(500);
                }
                a.cast().ok()?
            }
            Err(_) => {
                unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok()?
            }
        };
        Some(Reader {
            automation,
            bar: None,
        })
    }

    fn social(&mut self, window: HWND, nested: bool, stop: &Stop) -> bool {
        let Ok(root) = (unsafe { self.automation.ElementFromHandle(window) }) else {
            self.bar = None;
            return false;
        };
        if !is_open(window, &root) {
            self.bar = None;
            return false;
        }
        if let Some((w, bar)) = &self.bar
            && *w == window
        {
            match bar {
                Ok(bar) => {
                    if let Some(social) = judge(bar) {
                        return social;
                    }
                    // It is gone, as when the browser was rearranged. Search again.
                }
                Err(again) if Instant::now() < *again => return false,
                Err(_) => {}
            }
        }
        let bar = self.search(root, nested, stop);
        let social = bar.as_ref().and_then(judge).unwrap_or(false);
        self.bar = Some((window, bar.ok_or_else(|| Instant::now() + RETRY)));
        social
    }

    /// Goes through the parts of the window around the page, the outer ones first. `nested` is for Vivaldi, whose own bars are a
    /// page as well: there the search goes into the first one, but not into any page inside it.
    fn search(
        &self,
        root: IUIAutomationElement,
        nested: bool,
        stop: &Stop,
    ) -> Option<IUIAutomationElement> {
        let condition = unsafe { self.automation.ControlViewCondition() }.ok()?;
        let mut level = vec![(root, nested)];
        let mut seen = 0;
        let mut likely = None;
        while !level.is_empty() {
            let mut next = Vec::new();
            for (part, enter) in level {
                let Ok(inside) = (unsafe { part.FindAll(TreeScope_Children, &condition) }) else {
                    continue;
                };
                let count = unsafe { inside.Length() }.unwrap_or(0);
                for i in 0..count {
                    seen += 1;
                    if seen > PARTS || stop.asked() {
                        return likely;
                    }
                    let Ok(child) = (unsafe { inside.GetElement(i) }) else {
                        continue;
                    };
                    // Something that does not say what it is might be a page.
                    let Ok(kind) = (unsafe { child.CurrentControlType() }) else {
                        continue;
                    };
                    if kind == UIA_EditControlTypeId {
                        if is_named_bar(&child) {
                            return Some(child);
                        }
                        if likely.is_none() && holds_address(&child) {
                            likely = Some(child);
                        }
                    } else if kind == UIA_DocumentControlTypeId {
                        if enter {
                            next.push((child, false));
                        }
                    } else if kind != UIA_TabItemControlTypeId {
                        next.push((child, enter));
                    }
                }
            }
            level = next;
        }
        likely
    }
}

/// Whether the window may be looked at. Chrome may say "Incognito" only in the name it gives to screen readers, so ask for both.
fn is_open(window: HWND, root: &IUIAutomationElement) -> bool {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(window, &mut buf) };
    let title = String::from_utf16_lossy(&buf[..usize::try_from(n).unwrap_or(0)]);
    // Without a name there is no telling, so leave it alone.
    let Ok(name) = (unsafe { root.CurrentName() }) else {
        return false;
    };
    let name = name.to_string();
    !(title.is_empty() && name.is_empty()) && !is_private(&title) && !is_private(&name)
}

fn is_named_bar(edit: &IUIAutomationElement) -> bool {
    // These do not change with the language of the browser.
    if unsafe { edit.CurrentAutomationId() }.is_ok_and(|id| id == "urlbar-input")
        || unsafe { edit.CurrentClassName() }.is_ok_and(|c| c == "OmniboxViewViews")
    {
        return true;
    }
    let Ok(name) = (unsafe { edit.CurrentName() }) else {
        return false;
    };
    let name = name.to_string().to_lowercase();
    name.contains("address and search")
        || name.contains("address bar")
        || name.contains("address field")
        || name.contains("enter address")
}

fn is_true(answer: windows::core::Result<BOOL>) -> bool {
    answer.is_ok_and(|b| b.as_bool())
}

/// Gives what is in the bar to `ask` and forgets it. `None` when the bar is gone or cannot be read.
fn with_text(bar: &IUIAutomationElement, ask: impl FnOnce(&str) -> bool) -> Option<bool> {
    let pattern: IUIAutomationValuePattern =
        unsafe { bar.GetCurrentPatternAs(UIA_ValuePatternId) }.ok()?;
    let text = unsafe { pattern.CurrentValue() }.ok()?.to_string();
    Some(ask(&text))
}

fn holds_address(edit: &IUIAutomationElement) -> bool {
    !is_true(unsafe { edit.CurrentIsPassword() })
        && !is_true(unsafe { edit.CurrentHasKeyboardFocus() })
        && with_text(edit, is_address).unwrap_or(false)
}

/// Whether the address is one for scrolling. Half-typed ones are not read and do not count.
fn judge(bar: &IUIAutomationElement) -> Option<bool> {
    if unsafe { bar.CurrentHasKeyboardFocus() }.ok()?.as_bool() {
        return Some(false);
    }
    with_text(bar, Feed::is_social)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_nothing_until_asked_and_stops_twice() {
        fn shared<T: Send + Sync>(_: &T) {}
        let s = SiteReader::new();
        shared(&s);
        assert!(lock(&s.worker).is_none());
        lock(&s.latest).social = true;
        s.reset();
        assert!(!lock(&s.latest).social);
        lock(&s.latest).social = true;
        s.stop();
        s.stop();
        assert!(lock(&s.worker).is_none());
        assert!(!lock(&s.latest).social);
    }

    #[test]
    fn private_windows_are_recognised() {
        assert!(is_private("Example - [InPrivate] - Microsoft Edge"));
        assert!(is_private("Example - Google Chrome (Incognito)"));
        assert!(is_private("Example — Mozilla Firefox Private Browsing"));
        assert!(is_private("Example — Tor Browser"));
        assert!(is_private("Beispiel - Google Chrome (Inkognito)"));
        assert!(!is_private(
            "History of Victoria - a tutorial - Google Chrome"
        ));
    }

    #[test]
    fn addresses_are_told_from_words() {
        assert!(is_address("https://example.com/a?b=c"));
        assert!(is_address("example.com/a"));
        assert!(is_address("chrome://settings"));
        assert!(!is_address("how to rest. well"));
        assert!(!is_address("cats"));
        assert!(!is_address(""));
    }

    #[test]
    fn browsers_are_recognised() {
        assert!(is_browser("Chrome.EXE") && is_browser("zen.exe"));
        assert!(!is_browser("code.exe"));
    }
}
