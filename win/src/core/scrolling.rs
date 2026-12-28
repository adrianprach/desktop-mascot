use crate::core::style::Look;

/// Whether the page or app in front is social media, worked out from a short list. The address goes no further than `is_social`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Feed {
    pub on: bool,
    pub away: f64,
}

impl Feed {
    const SITES: &'static [&'static str] = &[
        "x.com",
        "twitter.com",
        "instagram.com",
        "facebook.com",
        "tiktok.com",
        "reddit.com",
        "threads.com",
        "threads.net",
        "bsky.app",
        "mastodon.social",
        "tumblr.com",
        "pinterest.com",
        "snapchat.com",
        "9gag.com",
    ];

    /// Talking to people is not scrolling.
    const TALKS: &'static [&'static str] = &[
        "/messages",
        "/direct",
        "/chat",
        "/i/chat",
        "/messenger",
    ];

    /// Only these parts of a site are for scrolling.
    const PARTS: &'static [(&'static str, &'static str)] = &[
        ("youtube.com", "/shorts"),
        ("linkedin.com", "/feed"),
    ];

    const MAC_APPS: &'static [&'static str] = &[
        "com.atebits.tweetie2",
        "maccatalyst.com.atebits.tweetie2",
        "com.burbn.instagram",
        "com.burbn.barcelona",
        "com.zhiliaoapp.musically",
        "com.facebook.facebook",
        "com.reddit.reddit",
        "xyz.blueskyweb.app",
    ];

    const WIN_APPS: &'static [&'static str] = &[
        "twitter",
        "instagram",
        "threads",
        "tiktok",
        "facebook",
        "reddit",
        "bluesky",
        "bsky",
        "pinterest",
        "snapchat",
        "tumblr",
        "mastodon",
        "9gag",
    ];

    pub fn is_social(address: &str) -> bool {
        let trimmed = address.trim();
        if trimmed.is_empty() {
            return false;
        }
        let rest = if let Some(idx) = trimmed.find("://") {
            let scheme = &trimmed[..idx];
            if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
                return false;
            }
            &trimmed[idx + 3..]
        } else {
            // Reject non-http schemes like `about:blank`, `mailto:...`, `javascript:...`.
            // Allow bare `host/path` or `host:port/path` (common from Windows browser UIA address bars).
            if let Some(colon) = trimmed.find(':') {
                let before_slash = trimmed.find('/').unwrap_or(trimmed.len());
                if colon < before_slash {
                    let before = &trimmed[..colon];
                    let after = &trimmed[colon + 1..before_slash];
                    if !before.contains('.')
                        || after.is_empty()
                        || !after.bytes().all(|b| b.is_ascii_digit())
                    {
                        return false;
                    }
                }
            }
            trimmed
        };

        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let host_port = authority.rsplit('@').next().unwrap_or(authority);
        let host = host_port
            .split(':')
            .next()
            .unwrap_or(host_port)
            .to_ascii_lowercase();
        if host.is_empty() {
            return false;
        }

        let after_auth = &rest[authority_end..];
        let path = if after_auth.starts_with('/') {
            let path_end = after_auth.find(['?', '#']).unwrap_or(after_auth.len());
            &after_auth[..path_end]
        } else {
            ""
        };

        let at = |site: &str| -> bool {
            host == site
                || (host.len() > site.len()
                    && host.ends_with(site)
                    && host.as_bytes()[host.len() - site.len() - 1] == b'.')
        };
        let under = |prefix: &str| -> bool {
            path == prefix
                || (path.len() > prefix.len()
                    && path.starts_with(prefix)
                    && path.as_bytes()[prefix.len()] == b'/')
        };

        (Self::SITES.iter().any(|&s| at(s)) && !Self::TALKS.iter().any(|&t| under(t)))
            || Self::PARTS.iter().any(|&(site, part)| at(site) && under(part))
    }

    pub fn is_social_app(exe_or_id: &str) -> bool {
        let trimmed = exe_or_id.trim();
        if trimmed.is_empty() {
            return false;
        }
        let base = trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed)
            .to_ascii_lowercase();
        let stem = base.strip_suffix(".exe").unwrap_or(&base);
        Self::WIN_APPS.contains(&stem) || Self::MAC_APPS.contains(&base.as_str())
    }
}

/// Adds up the time spent scrolling. Five minutes of anything else and it starts again.
#[derive(Clone, Debug, Default)]
pub struct Scroll {
    pub spent: f64,
    pub last: Option<f64>,
    pub seen: Option<f64>,
}

impl Scroll {
    pub const LIMIT: f64 = 20.0 * 60.0;
    pub const PAUSE: f64 = 5.0 * 60.0;

    pub fn enough(&self) -> bool {
        self.spent >= Self::LIMIT
    }

    pub fn see(&mut self, f: &Feed, now: f64) {
        let gap = self.last.map(|l| now - l).unwrap_or(0.0);
        self.last = Some(now);
        if let Some(seen) = self.seen {
            let since = now - seen;
            if !(0.0..=Self::PAUSE).contains(&since) {
                self.spent = 0.0;
                self.seen = None;
            }
        }
        if !(f.on && f.away < 120.0) {
            return;
        }
        if (0.0..=60.0).contains(&gap) {
            self.spent += gap; // not while the PC was asleep
        }
        self.seen = Some(now);
    }

    /// She has said it. Another twenty minutes before she says it again.
    pub fn again(&mut self) {
        self.spent = 0.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Scold {
    pub enough: &'static [&'static str],
    pub thanks: &'static [&'static str],
}

impl Look {
    pub fn scold(self) -> Scold {
        match self {
            Look::Original => Scold {
                enough: &["...Still scrolling? I'm bored."],
                thanks: &["...Oh. Hi again."],
            },
            Look::Blazer => Scold {
                enough: &["Twenty minutes. Even I'd be embarrassed."],
                thanks: &["There you are. Took a while."],
            },
            Look::Buns => Scold {
                enough: &["You've been scrolling forever. Hmph."],
                thanks: &["Good. Snack instead?"],
            },
            Look::Bob => Scold {
                enough: &["Twenty whole minutes! Look at ME!"],
                thanks: &["You came back! Yay!"],
            },
            Look::Ponytail => Scold {
                enough: &["Twenty minutes of that. Really?"],
                thanks: &["Better. Now drink some water."],
            },
            Look::Pip => Scold {
                enough: &["The feed has you! Fight it!"],
                thanks: &["Ha! Freed by my plan."],
            },
            Look::Mira => Scold {
                enough: &["Twenty minutes, and none of it on me."],
                thanks: &["Of course you came back."],
            },
            Look::Rei => Scold {
                enough: &["Twenty minutes. I counted."],
                thanks: &["Oh. You're back. Good."],
            },
            Look::Sora => Scold {
                enough: &["Twenty minutes of that. Shall we stop?"],
                thanks: &["There. Much better."],
            },
            Look::Zephyr => Scold {
                enough: &["The endless scroll has claimed you!"],
                thanks: &["You broke the curse!"],
            },
            Look::Kaelen => Scold {
                enough: &["Twenty minutes down that alley, kid."],
                thanks: &["Smart. Most don't get out."],
            },
            Look::Bram => Scold {
                enough: &["You've watched that glow a long while."],
                thanks: &["There you are. I saved you some honey."],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn social_url_detection_and_exemptions() {
        assert!(Feed::is_social("https://x.com/home"));
        assert!(Feed::is_social("https://www.reddit.com/r/rust"));
        assert!(Feed::is_social("x.com/explore"));
        assert!(Feed::is_social("https://www.youtube.com/shorts/abc123?feature=share"));
        assert!(Feed::is_social("https://www.linkedin.com/feed/"));
        assert!(!Feed::is_social("https://www.youtube.com/watch?v=123"));
        assert!(!Feed::is_social("https://www.youtube.com/shortstory"));
        assert!(!Feed::is_social("https://www.linkedin.com/jobs"));
        assert!(!Feed::is_social("https://x.com/messages"));
        assert!(!Feed::is_social("https://x.com/messages/12345"));
        assert!(!Feed::is_social("https://instagram.com/direct/inbox/"));
        assert!(!Feed::is_social("https://reddit.com/chat"));
        assert!(!Feed::is_social("https://x.com/i/chat/room"));
        assert!(!Feed::is_social("https://facebook.com/messenger/t/1"));
        assert!(!Feed::is_social("https://notx.com/home"));
        assert!(!Feed::is_social("chrome://settings"));
        assert!(!Feed::is_social("about:blank"));

        assert!(Feed::is_social_app("TikTok.exe"));
        assert!(Feed::is_social_app("com.burbn.instagram"));
        assert!(!Feed::is_social_app("code.exe"));
    }

    #[test]
    fn scroll_limit_and_five_minute_reset() {
        let mut s = Scroll::default();
        let on = Feed { on: true, away: 0.0 };
        let off = Feed { on: false, away: 0.0 };

        // Accumulate 20 minutes in 30s ticks
        let mut t = 0.0;
        s.see(&on, t);
        for _ in 0..40 {
            t += 30.0;
            s.see(&on, t);
        }
        assert!(s.enough());
        s.again();
        assert!(!s.enough());

        // Accumulate 60s, then pause > 5 minutes -> resets
        t += 30.0;
        s.see(&on, t);
        t += 30.0;
        s.see(&on, t);
        assert_eq!(s.spent, 60.0);

        t += Scroll::PAUSE + 1.0;
        s.see(&off, t);
        assert_eq!(s.spent, 0.0);
    }

    #[test]
    fn all_looks_have_scold_lines() {
        for look in Look::ALL {
            let sc = look.scold();
            assert!(!sc.enough.is_empty());
            assert!(!sc.thanks.is_empty());
        }
    }
}
