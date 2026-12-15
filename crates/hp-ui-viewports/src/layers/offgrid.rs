use std::hash::{Hash, Hasher};

use glam::DVec3;
use hp_app::AppState;
use hp_app::view::ViewInfo;
use hp_render::{Overlay, OverlayLine};

use super::OverlayLayer;

pub(crate) fn layers() -> Vec<Box<dyn OverlayLayer>> {
    vec![Box::new(OffGridLayer)]
}

pub const OFFGRID_COLOR: [f32; 4] = [1.0, 0.42, 0.18, 1.0];
pub const MAX_EDGES: usize = 200_000;
const TOLERANCE: f64 = 0.01;

struct OffGridLayer;

pub fn on_grid(v: f64, step: f64) -> bool {
    if !(step.is_finite() && step > 0.0 && v.is_finite()) {
        return true;
    }
    let r = v / step;
    (r - r.round()).abs() * step <= TOLERANCE
}

pub fn off_grid_edges(state: &AppState, axes: (usize, usize), step: f64) -> Vec<[DVec3; 2]> {
    let doc = &state.doc;
    let off = |p: DVec3| !on_grid(p[axes.0], step) || !on_grid(p[axes.1], step);
    let mut out = Vec::new();
    for (id, node) in doc.scene().solids() {
        if !doc.is_solid_visible(*id) {
            continue;
        }
        for face in &node.geom.faces {
            let n = face.vertices.len();
            for i in 0..n {
                let (a, b) = (face.vertices[i], face.vertices[(i + 1) % n]);
                if off(a) || off(b) {
                    out.push([a, b]);
                    if out.len() >= MAX_EDGES {
                        return out;
                    }
                }
            }
        }
    }
    out
}

impl OverlayLayer for OffGridLayer {
    fn name(&self) -> &'static str {
        "offgrid"
    }

    fn retained_version(&self, state: &AppState, view: &ViewInfo) -> Option<u64> {
        if !state.settings.view.offgrid_highlight {
            return None;
        }
        let axes = view.kind.axes_2d()?;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        state.doc.scene_revision().hash(&mut h);
        state.doc.revision().hash(&mut h);
        state.grid_size().to_bits().hash(&mut h);
        axes.hash(&mut h);
        Some(h.finish())
    }

    fn retained(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        let Some((a, b, _)) = view.kind.axes_2d() else { return };
        for [p, q] in off_grid_edges(state, (a, b), state.grid_size()) {
            out.lines_on_top.push(OverlayLine {
                a: p.as_vec3().to_array(),
                b: q.as_vec3().to_array(),
                color: OFFGRID_COLOR,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_edges_off_the_grid_of_the_view_are_listed() {
        assert!(on_grid(64.0, 16.0) && on_grid(-48.0, 16.0) && on_grid(64.004, 16.0));
        assert!(!on_grid(63.0, 16.0) && !on_grid(7.5, 1.0));
        let mut state = hp_app::testing::test_state();
        let params = hp_geom::PrimitiveParams {
            kind: hp_geom::Primitive::Block,
            bounds: hp_geom::Aabb::new(DVec3::new(1024.0, 1024.0, 0.0), DVec3::new(1088.0, 1095.0, 64.0)),
            ..Default::default()
        };
        state.doc.create_primitive(&params, hp_editor::Owner::World).expect("block");
        let all_on = off_grid_edges(&state, (0, 2), 1.0);
        let top = off_grid_edges(&state, (0, 1), 16.0);
        let mine = |e: &&[DVec3; 2]| e[0].x >= 1024.0 && e[0].y >= 1024.0;
        assert!(top.iter().filter(mine).all(|[p, q]| p.y == 1095.0 || q.y == 1095.0), "{top:?}");
        assert!(top.iter().any(|e| mine(&e)), "the 1095 side is off a grid of 16 in the top view");
        let front = off_grid_edges(&state, (0, 2), 16.0);
        assert!(!front.iter().any(|e| mine(&e)), "x and z are on the grid in the front view");
        assert!(!all_on.iter().any(|e| mine(&e)));
    }
}
