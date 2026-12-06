use glam::{DMat4, DVec3};
use hp_geom::Aabb;

use crate::selection::ObjRef;
use crate::{Document, EditError, EditResult, Id};

pub const SKY_MATERIAL: &str = "TOOLS/TOOLSSKYBOX";
pub const DEFAULT_SKY_SCALE: f64 = 16.0;
const MARGIN: f64 = 64.0;
const WALL: f64 = 16.0;
const GAP: f64 = 512.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyboxResult {
    pub objects: Vec<ObjRef>,
    pub walls: Vec<Id>,
    pub camera: Id,
    pub origin: DVec3,
}

const SCALED_PROPS: [&str; 3] = ["prop_static", "prop_dynamic", "prop_physics"];

pub fn wall_boxes(inner: &Aabb, t: f64) -> [Aabb; 6] {
    let (lo, hi) = (inner.min - DVec3::splat(t), inner.max + DVec3::splat(t));
    let v = DVec3::new;
    [
        Aabb::new(v(lo.x, lo.y, lo.z), v(hi.x, hi.y, inner.min.z)),
        Aabb::new(v(lo.x, lo.y, inner.max.z), v(hi.x, hi.y, hi.z)),
        Aabb::new(v(lo.x, lo.y, inner.min.z), v(inner.min.x, hi.y, inner.max.z)),
        Aabb::new(v(inner.max.x, lo.y, inner.min.z), v(hi.x, hi.y, inner.max.z)),
        Aabb::new(v(inner.min.x, lo.y, inner.min.z), v(inner.max.x, inner.min.y, inner.max.z)),
        Aabb::new(v(inner.min.x, inner.max.y, inner.min.z), v(inner.max.x, hi.y, inner.max.z)),
    ]
}

impl Document {
    fn objects_bounds(&self, objs: &[ObjRef]) -> Aabb {
        let mut b = Aabb::EMPTY;
        for id in self.scene.expand_solids(objs) {
            if let Some(sb) = self.scene.solid_bounds(id) {
                b = b.union(&sb);
            }
        }
        for o in objs {
            if let ObjRef::Entity(id) = o
                && let Some(p) = self.scene.entity(*id).and_then(|n| n.entity.origin())
            {
                b.extend(p);
            }
        }
        b
    }

    pub fn skybox_from_selection(&mut self, objs: &[ObjRef], scale: f64) -> EditResult<SkyboxResult> {
        if objs.is_empty() {
            return Err(EditError::Nothing("select the part of the map that becomes the 3D skybox"));
        }
        if !(scale.is_finite() && (1.0..=256.0).contains(&scale)) {
            return Err(EditError::Invalid("the skybox scale must be between 1 and 256".to_owned()));
        }
        let sel = self.objects_bounds(objs);
        if sel.is_empty() {
            return Err(EditError::Nothing("the selection has no size"));
        }
        let mut world = Aabb::EMPTY;
        for id in self.scene.solids.keys() {
            if let Some(b) = self.scene.solid_bounds(*id) {
                world = world.union(&b);
            }
        }
        let s = 1.0 / scale;
        let floor = if world.is_empty() { sel.min.z } else { world.min.z };
        let origin = DVec3::new(0.0, 0.0, (floor - GAP - sel.max.z * s - MARGIN - WALL).floor());
        let m = DMat4::from_translation(origin) * DMat4::from_scale(DVec3::splat(s));
        let scaled = Aabb::new(origin + sel.min * s, origin + sel.max * s);
        let inner = scaled.expand(MARGIN);
        let locks = (self.options.texture_lock, self.options.texture_scale_lock);
        self.options.texture_lock = true;
        self.options.texture_scale_lock = true;
        let result = self.tx("Make 3D skybox", |doc| {
            let objects = doc.duplicate_transformed(objs, m, DVec3::ZERO, false)?;
            for o in &objects {
                let ObjRef::Entity(id) = o else { continue };
                let Some(n) = doc.scene.entity(*id) else { continue };
                if SCALED_PROPS.iter().any(|c| n.entity.classname.eq_ignore_ascii_case(c)) {
                    let current = n.entity.get("modelscale").and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(1.0);
                    doc.set_entity_key(&[*id], "modelscale", &format!("{}", current * s))?;
                }
            }
            let mut pieces = Vec::new();
            for b in wall_boxes(&inner, WALL) {
                pieces.extend(super::fill::block_sides(doc, b, SKY_MATERIAL)?);
            }
            let walls = doc.create_solids(pieces, crate::scene::Owner::World)?;
            let camera = doc.create_point_entity(
                "sky_camera",
                origin,
                &[("scale".to_owned(), format!("{scale}")), ("fogenable".to_owned(), "0".to_owned())],
            )?;
            let mut all: Vec<ObjRef> = objects.clone();
            all.extend(walls.iter().map(|id| ObjRef::Solid(*id)));
            all.push(ObjRef::Entity(camera));
            doc.select(&all, crate::selection::SelectOp::Replace);
            Ok(SkyboxResult { objects, walls, camera, origin })
        });
        self.options.texture_lock = locks.0;
        self.options.texture_scale_lock = locks.1;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_close_the_box_around_the_skybox() {
        let inner = Aabb::new(DVec3::ZERO, DVec3::splat(100.0));
        let walls = wall_boxes(&inner, 16.0);
        let outer = walls.iter().fold(Aabb::EMPTY, |a, b| a.union(b));
        assert_eq!(outer, Aabb::new(DVec3::splat(-16.0), DVec3::splat(116.0)));
        for w in &walls {
            assert!(w.size().min_element() >= 16.0 - 1e-9, "{w:?}");
        }
    }
}
