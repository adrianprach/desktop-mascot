use std::sync::atomic::{AtomicU64, Ordering};

use crate::core::body::Body;
use crate::core::bram::Bram;
use crate::core::chair::Chair;
use crate::core::creature::BeingKind;
use crate::core::habits::Props;
use crate::core::mesh::V3;
use crate::core::style::Style;

/// Scene and camera matching `mac/Sources/Stage.swift`.
/// One unit is a person's height, and the floor is at zero.
pub struct SceneStage {
    pub being: BeingKind,
    pub chair: Chair,
    pub props: Props,
    pub shadow_hidden: bool,
    pub shadow_scale_x: f32,
    pub shadow_opacity: f32,
    pub shadow_position: V3,
    pub cam_below: f32,
    pub cam_height: f32,
    pub generation: u64,
}

static NEXT_GEN: AtomicU64 = AtomicU64::new(1);

fn next_generation() -> u64 {
    NEXT_GEN.fetch_add(1, Ordering::Relaxed)
}

impl SceneStage {
    pub fn new(style: Style) -> Self {
        let mut s = Self {
            being: BeingKind::make(style),
            chair: Chair::new(),
            props: Props::new(),
            shadow_hidden: false,
            shadow_scale_x: 1.0,
            shadow_opacity: 1.0,
            shadow_position: V3::new(0.0, -0.036, -0.6),
            cam_below: 0.08,
            cam_height: 1.2,
            generation: next_generation(),
        };
        s.settle();
        s
    }

    /// A companion brings its own seat and things to hold, and casts a wider shadow.
    fn settle(&mut self) {
        let is_companion = self.being.is_companion();
        self.shadow_scale_x = if is_companion { 1.35 } else { 1.0 };
        if is_companion {
            self.chair.hide();
            self.props.clear();
        }
    }

    pub fn style(&self) -> &Style {
        self.being.style()
    }

    pub fn body(&self) -> Option<&Body> {
        self.being.body()
    }

    pub fn body_mut(&mut self) -> Option<&mut Body> {
        self.being.body_mut()
    }

    pub fn companion(&self) -> Option<&Bram> {
        self.being.companion()
    }

    pub fn companion_mut(&mut self) -> Option<&mut Bram> {
        self.being.companion_mut()
    }

    /// Change looks; restyles in-place when `build_key` matches, otherwise rebuilds.
    pub fn wear(&mut self, style: Style) {
        if &style == self.being.style() {
            return;
        }
        if style.build_key() == self.being.style().build_key() {
            self.being.restyle(style);
            return;
        }
        self.being = BeingKind::make(style);
        self.generation = next_generation();
        self.settle();
    }

    /// Show `height` units, starting `below` units under the floor.
    pub fn frame(&mut self, below: f32, height: f32) {
        self.cam_below = below;
        self.cam_height = height;
    }
}
