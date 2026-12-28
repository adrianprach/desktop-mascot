use crate::core::style::Look;

/// Axis-aligned rectangle in screen space (y increases upward, matching `Ledges.swift`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn min_x(self) -> f32 {
        self.x
    }

    pub fn max_x(self) -> f32 {
        self.x + self.w
    }

    pub fn min_y(self) -> f32 {
        self.y
    }

    pub fn max_y(self) -> f32 {
        self.y + self.h
    }

    pub fn mid_x(self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn mid_y(self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.min_x() && px <= self.max_x() && py >= self.min_y() && py <= self.max_y()
    }

    pub fn offset(self, dx: f32, dy: f32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }
}

/// Where a window is, front ones first. Nothing about what it is or shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub id: u64,
    pub frame: Rect,
}

/// The top edge of a window, and the stretches of it that no other window covers.
#[derive(Clone, Debug, PartialEq)]
pub struct Ledge {
    pub id: u64,
    pub left: f32,
    pub y: f32,
    pub spans: Vec<(f32, f32)>,
}

impl Ledge {
    /// Right-side Win32 Minimize / Maximize / Close titlebar buttons margin.
    pub const WIN_BUTTONS: f32 = 140.0;
    /// Left-side Win32 window icon / system menu margin.
    pub const WIN_LEFT_MARGIN: f32 = 36.0;

    pub fn holds(&self, x: f32) -> bool {
        self.spans.iter().any(|&(a, b)| x >= a && x <= b)
    }

    /// Computes climbable top-edge spans for `panes` (front-to-back) inside `area`.
    /// `side` keeps her off the corners, `WIN_LEFT_MARGIN` off the left window icon,
    /// and `buttons` off the right-side Minimize / Maximize / Close buttons on Windows.
    pub fn all(panes: &[Pane], area: Rect, side: f32, buttons: f32) -> Vec<Ledge> {
        let mut out = Vec::new();
        for (n, p) in panes.iter().enumerate() {
            let f = p.frame;
            let low = f.min_x().max(area.min_x()) + Self::WIN_LEFT_MARGIN.max(side);
            let high = (f.max_x() - buttons).min(area.max_x()) - side;
            if f.w < 240.0
                || f.h < 120.0
                || f.max_y() <= area.min_y()
                || f.max_y() > area.max_y() - 1.0
                || low >= high
            {
                continue;
            }
            let mut free = vec![(low, high)];
            for q in panes[..n].iter().map(|p| p.frame) {
                if q.min_y() < f.max_y() + 4.0 && q.max_y() > f.max_y() - 4.0 {
                    let a = q.min_x() - side;
                    let b = q.max_x() + side;
                    let mut next = Vec::with_capacity(free.len());
                    for (lo, hi) in free {
                        if b > lo && a < hi {
                            if a > lo {
                                next.push((lo, a));
                            }
                            if b < hi {
                                next.push((b, hi));
                            }
                        } else {
                            next.push((lo, hi));
                        }
                    }
                    free = next;
                }
            }
            if !free.is_empty() {
                out.push(Ledge {
                    id: p.id,
                    left: f.min_x(),
                    y: f.max_y(),
                    spans: free,
                });
            }
        }
        out
    }
}

impl Look {
    /// Said now and then from up on a window.
    pub fn up_high(self) -> &'static [&'static str] {
        match self {
            Look::Original => &["...Quiet up here."],
            Look::Blazer => &["Best seat in the house."],
            Look::Buns => &["Mm. Good ledge."],
            Look::Bob => &["I can see EVERYTHING!"],
            Look::Ponytail => &["Don't move this window."],
            Look::Pip => &["My lookout post."],
            Look::Mira => &["Naturally, I'm on top."],
            Look::Rei => &["Quiet. Good signal, too."],
            Look::Sora => &["A splendid view."],
            Look::Zephyr => &["All this... is mine."],
            Look::Kaelen => &["Good spot for a stakeout."],
            Look::Bram => &["Best tree I ever climbed."],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_right_button_margin_and_occlusion() {
        let area = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        let front = Pane {
            id: 1,
            frame: Rect::new(400.0, 200.0, 300.0, 400.0), // y: 200..600
        };
        let back = Pane {
            id: 2,
            frame: Rect::new(100.0, 100.0, 900.0, 400.0), // top edge y = 500, x: 100..1000
        };

        let side = 40.0;
        let ledges = Ledge::all(&[front, back], area, side, Ledge::WIN_BUTTONS);
        assert_eq!(ledges.len(), 2);

        // Front window: x = 400..700 -> low = 440, high = 700 - 140 - 40 = 520
        let l1 = &ledges[0];
        assert_eq!(l1.id, 1);
        assert_eq!(l1.y, 600.0);
        assert_eq!(l1.spans, vec![(440.0, 520.0)]);
        assert!(l1.holds(480.0));
        assert!(!l1.holds(600.0)); // excluded by right-side Windows buttons

        // Back window: x = 100..1000 -> low = 140, high = 1000 - 140 - 40 = 820
        // Occluded by front x = 400..700 expanded by side (360..740) -> [(140, 360), (740, 820)]
        let l2 = &ledges[1];
        assert_eq!(l2.id, 2);
        assert_eq!(l2.y, 500.0);
        assert_eq!(l2.spans, vec![(140.0, 360.0), (740.0, 820.0)]);
        assert!(l2.holds(250.0));
        assert!(!l2.holds(500.0));
        assert!(l2.holds(780.0));
    }

    #[test]
    fn small_or_flush_top_windows_are_skipped() {
        let area = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        let tiny = Pane {
            id: 1,
            frame: Rect::new(100.0, 100.0, 200.0, 200.0),
        };
        let top_flush = Pane {
            id: 2,
            frame: Rect::new(100.0, 680.0, 500.0, 400.0), // max_y = 1080 > 1079
        };
        assert!(Ledge::all(&[tiny, top_flush], area, 40.0, Ledge::WIN_BUTTONS).is_empty());
    }

    #[test]
    fn all_looks_have_up_high_lines() {
        for look in Look::ALL {
            assert!(!look.up_high().is_empty());
        }
    }
}
