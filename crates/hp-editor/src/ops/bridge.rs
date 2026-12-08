use glam::DVec3;
use hp_geom::{Aabb, Primitive, PrimitiveParams};

use super::bevel::EdgeRef;
use crate::scene::Owner;
use crate::selection::{ObjRef, SelectOp};
use crate::{Document, EditError, EditResult, Id};

pub const DEFAULT_BRIDGE_THICKNESS: f64 = 16.0;

pub fn bridge_points(e1: &EdgeRef, e2: &EdgeRef, up: DVec3, thickness: f64) -> Option<Vec<DVec3>> {
    let (a1, b1) = (e1.a, e1.b);
    let straight = a1.distance(e2.a) + b1.distance(e2.b);
    let crossed = a1.distance(e2.b) + b1.distance(e2.a);
    let (a2, b2) = if crossed < straight { (e2.b, e2.a) } else { (e2.a, e2.b) };
    let quad = [a1, b1, b2, a2];
    let mut normal = DVec3::ZERO;
    for i in 0..4 {
        normal += quad[i].cross(quad[(i + 1) % 4]);
    }
    let normal = normal.try_normalize()?;
    let normal = if normal.dot(up) < 0.0 { -normal } else { normal };
    if !(thickness.is_finite() && thickness > 0.0) {
        return None;
    }
    let mut out = quad.to_vec();
    out.extend(quad.iter().map(|p| *p - normal * thickness));
    Some(out)
}

impl Document {
    fn edge_face(&self, e: &EdgeRef, toward: DVec3) -> Option<(DVec3, String)> {
        let n = self.scene.solids.get(&e.solid)?;
        let near = |p: DVec3, q: DVec3| p.distance(q) < 0.05;
        let mut best: Option<(f64, DVec3, String)> = None;
        for (i, side) in n.solid.sides.iter().enumerate() {
            let Some(face) = n.geom.face_for_side(i) else { continue };
            let has = |p: DVec3| face.vertices.iter().any(|v| near(*v, p));
            if !(has(e.a) && has(e.b)) {
                continue;
            }
            let score = face.plane.normal.dot(toward).abs();
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, face.plane.normal, side.material.clone()));
            }
        }
        best.map(|(_, n, m)| (n, m))
    }

    pub fn bridge_edges(&mut self, e1: &EdgeRef, e2: &EdgeRef, thickness: f64, material: &str) -> EditResult<Id> {
        let rough = (e1.b - e1.a).cross(e2.a - e1.a).try_normalize().unwrap_or(DVec3::Z);
        let face = self.edge_face(e1, rough).or_else(|| self.edge_face(e2, rough));
        let up = face.as_ref().map_or(DVec3::Z, |f| f.0);
        let material = face.as_ref().map_or(material.to_owned(), |f| f.1.clone());
        let points = bridge_points(e1, e2, up, thickness).ok_or_else(|| {
            EditError::Invalid("the two edges are in line, there is no surface between them".to_owned())
        })?;
        let bounds = Aabb::from_points(points.iter().copied());
        if bounds.size().min_element() < 0.05 {
            return Err(EditError::Invalid("the bridge has no volume".to_owned()));
        }
        let params = PrimitiveParams { kind: Primitive::Block, bounds, material, ..PrimitiveParams::default() };
        self.tx("Bridge edges", |doc| {
            let ids = doc.create_primitive(&params, Owner::World)?;
            let id = *ids.first().ok_or(EditError::Nothing("no solid created"))?;
            doc.set_solid_vertices(id, &points)?;
            doc.select(&[ObjRef::Solid(id)], SelectOp::Replace);
            Ok(id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bridge_spans_both_edges_and_drops_by_its_thickness() {
        let e1 = EdgeRef { solid: 1, a: DVec3::new(0.0, 0.0, 64.0), b: DVec3::new(0.0, 128.0, 64.0) };
        let e2 = EdgeRef { solid: 2, a: DVec3::new(256.0, 128.0, 32.0), b: DVec3::new(256.0, 0.0, 32.0) };
        let p = bridge_points(&e1, &e2, DVec3::Z, 16.0).expect("bridge");
        assert_eq!(p.len(), 8);
        assert_eq!(p[2], DVec3::new(256.0, 128.0, 32.0), "the far edge is paired so the quad does not twist");
        assert!(p[4..].iter().zip(&p[..4]).all(|(lo, hi)| hi.z > lo.z), "the thickness goes down");
        let line = EdgeRef { solid: 2, a: DVec3::new(0.0, 256.0, 64.0), b: DVec3::new(0.0, 384.0, 64.0) };
        assert!(bridge_points(&e1, &line, DVec3::Z, 16.0).is_none(), "edges in line have nothing between them");
    }
}
