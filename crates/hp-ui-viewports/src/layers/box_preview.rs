use hp_app::AppState;
use hp_app::view::ViewInfo;
use hp_render::{Overlay, OverlayLine};

use super::OverlayLayer;

pub const PREVIEW_COLOR: [f32; 4] = [0.37, 0.8, 0.88, 0.95];

pub(crate) fn layers() -> Vec<Box<dyn OverlayLayer>> {
    vec![Box::new(BoxPreviewLayer)]
}

pub struct BoxPreviewLayer;

pub fn box_edges(b: &hp_geom::Aabb) -> [[glam::DVec3; 2]; 12] {
    let c = |i: usize| {
        glam::DVec3::new(
            if i & 1 == 0 { b.min.x } else { b.max.x },
            if i & 2 == 0 { b.min.y } else { b.max.y },
            if i & 4 == 0 { b.min.z } else { b.max.z },
        )
    };
    [
        [c(0), c(1)],
        [c(2), c(3)],
        [c(4), c(5)],
        [c(6), c(7)],
        [c(0), c(2)],
        [c(1), c(3)],
        [c(4), c(6)],
        [c(5), c(7)],
        [c(0), c(4)],
        [c(1), c(5)],
        [c(2), c(6)],
        [c(3), c(7)],
    ]
}

impl OverlayLayer for BoxPreviewLayer {
    fn name(&self) -> &'static str {
        "box_preview"
    }

    fn retained_version(&self, state: &AppState, _view: &ViewInfo) -> Option<u64> {
        let b = &state.runtime.brush;
        (!b.preview_boxes.is_empty()).then_some(b.preview_serial)
    }

    fn retained(&self, state: &AppState, _view: &ViewInfo, out: &mut Overlay) {
        for b in &state.runtime.brush.preview_boxes {
            out.lines_on_top.extend(box_edges(b).iter().map(|[a, c]| OverlayLine {
                a: a.as_vec3().to_array(),
                b: c.as_vec3().to_array(),
                color: PREVIEW_COLOR,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_box_has_twelve_distinct_edges() {
        let b = hp_geom::Aabb::new(glam::DVec3::ZERO, glam::DVec3::new(1.0, 2.0, 3.0));
        let edges = super::box_edges(&b);
        assert!(edges.iter().all(|[a, c]| (*a - *c).length() > 0.5));
        let total: f64 = edges.iter().map(|[a, c]| (*a - *c).length()).sum();
        assert!((total - 24.0).abs() < 1e-9);
    }
}
