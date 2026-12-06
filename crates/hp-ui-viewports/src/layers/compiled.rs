use std::cell::RefCell;

use hp_app::AppState;
use hp_app::view::ViewInfo;
use hp_editor::limits::world::{BspWorld, WorldFace};
use hp_render::{Overlay, OverlayLine};

use super::OverlayLayer;

pub(crate) fn layers() -> Vec<Box<dyn OverlayLayer>> {
    vec![Box::new(CompiledLayer::default())]
}

pub const MAX_EDGES: usize = 3_000_000;
const LIFT: f32 = 0.3;
const COLOR: [f32; 4] = [1.0, 0.85, 0.2, 0.55];

pub fn face_edges(world: &BspWorld, face: &WorldFace, out: &mut Vec<([f32; 3], [f32; 3])>) {
    let verts = world.face_vertices(face);
    let tris = BspWorld::face_triangles(face);
    let mut seen: Vec<(u32, u32)> = Vec::with_capacity(tris.len());
    let lift = face.normal.map(|n| n * LIFT);
    let at = |i: u32| verts.get(i as usize).map(|v| [v.pos[0] + lift[0], v.pos[1] + lift[1], v.pos[2] + lift[2]]);
    for t in tris.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let key = (a.min(b), a.max(b));
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            if let (Some(p), Some(q)) = (at(a), at(b)) {
                out.push((p, q));
            }
        }
    }
}

#[derive(Default)]
struct Cache {
    key: usize,
    edges: Vec<([f32; 3], [f32; 3])>,
}

#[derive(Default)]
struct CompiledLayer {
    cache: RefCell<Cache>,
}

fn world(state: &AppState) -> Option<&std::sync::Arc<BspWorld>> {
    state.settings.render.compiled_triangles.then_some(())?;
    let rt = &state.runtime.health;
    if state.settings.render.live_triangles { rt.live_world.as_ref().or(rt.world.as_ref()) } else { rt.world.as_ref() }
}

impl OverlayLayer for CompiledLayer {
    fn name(&self) -> &'static str {
        "compiled_triangles"
    }

    fn prepare(&mut self, state: &AppState) {
        if world(state).is_none() {
            *self.cache.get_mut() = Cache::default();
        }
    }

    fn retained_version(&self, state: &AppState, view: &ViewInfo) -> Option<u64> {
        let w = world(state)?;
        Some((std::sync::Arc::as_ptr(w) as u64).wrapping_mul(31).wrapping_add(view.kind as u64))
    }

    fn retained(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        let Some(w) = world(state) else { return };
        let mut cache = self.cache.borrow_mut();
        let key = std::sync::Arc::as_ptr(w) as usize;
        if cache.key != key {
            cache.key = key;
            cache.edges.clear();
            for face in w.faces.iter().chain(&w.entity_faces).filter(|f| !f.sky) {
                face_edges(w, face, &mut cache.edges);
                if cache.edges.len() >= MAX_EDGES {
                    break;
                }
            }
        }
        let target = if view.is_2d() { &mut out.lines_on_top } else { &mut out.lines };
        target.reserve(cache.edges.len());
        for (a, b) in &cache.edges {
            target.push(OverlayLine { a: *a, b: *b, color: COLOR });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hp_editor::limits::world::WorldVertex;

    #[test]
    fn a_quad_shows_its_four_sides_and_the_diagonal_vbsp_made() {
        let v =
            |x: f32, y: f32| WorldVertex { pos: [x, y, 0.0], uv: [0.0; 2], alpha: 0.0, lm: [0.0; 2], multiblend: None };
        let world =
            BspWorld { vertices: vec![v(0.0, 0.0), v(64.0, 0.0), v(64.0, 64.0), v(0.0, 64.0)], ..BspWorld::default() };
        let face = WorldFace {
            material: 0,
            first: 0,
            count: 4,
            disp_power: 0,
            sky: false,
            normal: [0.0, 0.0, 1.0],
            dist: 0.0,
            light: hp_editor::limits::world::NO_LIGHTMAP,
        };
        let mut edges = Vec::new();
        face_edges(&world, &face, &mut edges);
        assert_eq!(edges.len(), 5);
        assert!(edges.iter().all(|(a, b)| (a[2] - LIFT).abs() < 1e-6 && (b[2] - LIFT).abs() < 1e-6));
    }
}
