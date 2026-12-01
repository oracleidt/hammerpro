use std::cell::RefCell;

use glam::DVec3;
use hp_app::AppState;
use hp_app::view::{ViewInfo, ViewKind};
use hp_render::{Overlay, OverlayLine};

use super::OverlayLayer;

pub(crate) fn layers() -> Vec<Box<dyn OverlayLayer>> {
    vec![Box::new(ContourLayer::default())]
}

pub const MAX_SEGMENTS: usize = 600_000;
const LIFT: f64 = 0.4;
const MINOR: [f32; 4] = [1.0, 1.0, 1.0, 0.28];
const MAJOR: [f32; 4] = [1.0, 1.0, 1.0, 0.75];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourSegment {
    pub a: DVec3,
    pub b: DVec3,
    pub major: bool,
}

pub fn triangle_contours(tri: [DVec3; 3], interval: f64, major_every: u32, out: &mut Vec<ContourSegment>) {
    if !(interval.is_finite() && interval > 0.0) || tri.iter().any(|p| !p.is_finite()) {
        return;
    }
    let lo = tri.iter().map(|p| p.z).fold(f64::INFINITY, f64::min);
    let hi = tri.iter().map(|p| p.z).fold(f64::NEG_INFINITY, f64::max);
    let first = (lo / interval).ceil() as i64;
    let last = (hi / interval).floor() as i64;
    if last < first || last - first > 4096 {
        return;
    }
    for k in first..=last {
        let z = k as f64 * interval;
        let mut pts: Vec<DVec3> = Vec::with_capacity(2);
        for (p, q) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let (dp, dq) = (p.z - z, q.z - z);
            if (dp < 0.0 && dq >= 0.0) || (dp >= 0.0 && dq < 0.0) {
                let t = dp / (dp - dq);
                pts.push(p + (q - p) * t);
            }
        }
        if let [a, b] = pts[..]
            && a.distance_squared(b) > 1e-6
        {
            let major = major_every > 0 && k.rem_euclid(i64::from(major_every)) == 0;
            out.push(ContourSegment { a, b, major });
        }
    }
}

#[derive(Default)]
struct Cache {
    key: Option<(u64, u64, u32)>,
    segments: Vec<ContourSegment>,
}

#[derive(Default)]
struct ContourLayer {
    cache: RefCell<Cache>,
}

fn shown(state: &AppState, view: &ViewInfo) -> bool {
    state.settings.render.contour_lines && matches!(view.kind, ViewKind::Perspective | ViewKind::Top)
}

impl Cache {
    fn sync(&mut self, state: &AppState) {
        let r = &state.settings.render;
        let key = (state.doc.revision(), r.contour_interval().to_bits(), r.contour_major_every);
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        self.segments.clear();
        let doc = &state.doc;
        for f in doc.disp_faces() {
            if !doc.is_solid_visible(f.solid) {
                continue;
            }
            let Some(mesh) = doc.scene().solid(f.solid).and_then(|n| n.disp_mesh(f.side)) else { continue };
            for t in mesh.indices.chunks_exact(3) {
                let at = |i: u32| {
                    let k = i as usize;
                    let n = mesh.normals.get(k).copied().unwrap_or(mesh.face_normal);
                    mesh.positions.get(k).map(|p| *p + n * LIFT)
                };
                let (Some(a), Some(b), Some(c)) = (at(t[0]), at(t[1]), at(t[2])) else { continue };
                triangle_contours([a, b, c], r.contour_interval(), r.contour_major_every, &mut self.segments);
                if self.segments.len() >= MAX_SEGMENTS {
                    return;
                }
            }
        }
    }
}

impl OverlayLayer for ContourLayer {
    fn name(&self) -> &'static str {
        "contour_lines"
    }

    fn prepare(&mut self, state: &AppState) {
        if !state.settings.render.contour_lines {
            *self.cache.get_mut() = Cache::default();
        }
    }

    fn retained_version(&self, state: &AppState, view: &ViewInfo) -> Option<u64> {
        if !shown(state, view) {
            return None;
        }
        let r = &state.settings.render;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(
            &(state.doc.revision(), r.contour_interval().to_bits(), r.contour_major_every, view.kind as u8),
            &mut h,
        );
        Some(std::hash::Hasher::finish(&h))
    }

    fn retained(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        if !shown(state, view) {
            return;
        }
        let mut cache = self.cache.borrow_mut();
        cache.sync(state);
        let f = |v: DVec3| v.as_vec3().to_array();
        let target = if view.is_2d() { &mut out.lines_on_top } else { &mut out.lines };
        target.reserve(cache.segments.len());
        for s in &cache.segments {
            target.push(OverlayLine { a: f(s.a), b: f(s.b), color: if s.major { MAJOR } else { MINOR } });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slope_gets_one_line_per_interval_and_every_tenth_is_major() {
        let tri = [DVec3::new(0.0, 0.0, 0.0), DVec3::new(100.0, 0.0, 0.0), DVec3::new(0.0, 100.0, 420.0)];
        let mut out = Vec::new();
        triangle_contours(tri, 40.0, 10, &mut out);
        assert_eq!(out.len(), 10, "levels 40 to 400");
        assert_eq!(out.iter().filter(|s| s.major).count(), 1, "400 is a tenth level");
        assert!(out.iter().all(|s| (s.a.z - s.b.z).abs() < 1e-9), "each line is flat");
        let mut flat = Vec::new();
        triangle_contours([DVec3::ZERO, DVec3::X, DVec3::Y], 40.0, 10, &mut flat);
        assert!(flat.len() <= 1);
        let mut none = Vec::new();
        triangle_contours(tri, 0.0, 10, &mut none);
        assert!(none.is_empty());
    }
}
