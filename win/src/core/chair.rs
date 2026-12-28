use glam::{Quat, Vec3};

use crate::core::body::{BuiltMesh, DrawPart, MaterialKind};
use crate::core::creature::pop;
use crate::core::mesh::{Mesh, rgb};
use crate::core::skin::SceneGraph;

/// How far her hips and the chair move back as she sits.
pub const BACK: f32 = 0.09;
/// Height of the cushion, in body heights: where her skirt rests when her feet are on the floor.
pub const TOP: f32 = 0.208;

/// A small wooden school chair with a cushion. Its middle is under her hips and it faces the way she does. It is only there while she needs it.
pub struct Chair {
    pub graph: SceneGraph,
    pub node: usize,
    pub draw_parts: Vec<DrawPart>,
}

impl Default for Chair {
    fn default() -> Self {
        Self::new()
    }
}

impl Chair {
    pub fn new() -> Self {
        let wood = rgb(170.0, 128.0, 92.0);
        let dark = rgb(138.0, 100.0, 72.0);
        let cloth = rgb(150.0, 62.0, 70.0);
        let v = Vec3::new;
        let mut m = Mesh::default();
        for s in [-1.0f32, 1.0] {
            m.add_box(
                v(s * 0.098, 0.088, 0.122),
                v(0.0085, 0.088, 0.0085),
                wood,
                0.0,
            );
            m.add_box(
                v(s * 0.098, 0.088, -0.106),
                v(0.0085, 0.088, 0.0085),
                wood,
                0.0,
            );
            m.add_box(
                v(s * 0.098, 0.318, -0.122),
                v(0.0085, 0.146, 0.0075),
                wood,
                0.11,
            );
            m.add_box(
                v(s * 0.098, 0.066, 0.008),
                v(0.0055, 0.0065, 0.110),
                dark,
                0.0,
            );
        }
        m.add_box(v(0.0, 0.066, -0.106), v(0.094, 0.0065, 0.0055), dark, 0.0);
        m.add_box(v(0.0, 0.181, 0.009), v(0.114, 0.0085, 0.130), wood, 0.0);
        m.add_box(
            v(0.0, TOP - 0.009, 0.011),
            v(0.100, 0.0090, 0.116),
            cloth,
            0.0,
        );
        m.add_box(v(0.0, 0.428, -0.134), v(0.106, 0.028, 0.0065), wood, 0.11);
        m.add_box(v(0.0, 0.338, -0.124), v(0.094, 0.015, 0.0055), wood, 0.11);

        let mut graph = SceneGraph::default();
        let node = graph.add("chair", None);
        graph.nodes[node].hidden = true;
        let draw_parts = [MaterialKind::Plain, MaterialKind::ChairLine]
            .into_iter()
            .map(|material| DrawPart {
                node,
                material,
                mesh: BuiltMesh::from_mesh(&m, Vec3::ZERO),
                skinned: false,
            })
            .collect();
        Self {
            graph,
            node,
            draw_parts,
        }
    }

    pub fn hidden(&self) -> bool {
        self.graph.nodes[self.node].hidden
    }

    pub fn hide(&mut self) {
        self.graph.nodes[self.node].hidden = true;
    }

    /// `here` runs from gone (0) to standing there (1), `sit` from her standing in front of it to sitting on it.
    pub fn place(&mut self, here: f32, sit: f32, yaw: f32, size: f32) {
        let n = &mut self.graph.nodes[self.node];
        n.hidden = here <= 0.0;
        if n.hidden {
            return;
        }
        // It pops up with a little bounce, then slides in under her as she sits.
        let q = Quat::from_rotation_y(yaw);
        n.orientation = q;
        n.scale = Vec3::splat(pop(here).max(0.01) * size);
        n.position = q * Vec3::new(0.0, 0.0, -0.195 * (1.0 - sit) - BACK * sit) * size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_and_goes() {
        let mut c = Chair::new();
        assert!(c.hidden() && c.draw_parts.len() == 2);
        c.place(1.0, 1.0, 0.0, 1.0);
        assert!(!c.hidden());
        assert!((c.graph.nodes[c.node].position.z + BACK).abs() < 1e-6);
        c.place(0.0, 1.0, 0.0, 1.0);
        assert!(c.hidden());
    }
}
