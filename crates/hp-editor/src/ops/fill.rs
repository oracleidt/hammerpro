use glam::{DVec2, DVec3};
use hp_geom::{Aabb, Primitive, PrimitiveParams, make_primitive};
use hp_vmf::Side;

use crate::scene::Owner;
use crate::selection::ObjRef;
use crate::{Document, EditError, EditResult, Id};

pub const NODRAW: &str = "TOOLS/TOOLSNODRAW";
pub const MAX_FILL_BOXES: usize = 4096;
const CLEARANCE: f64 = 1.0;
const HEIGHT_STEP: f64 = 8.0;
const MIN_CELL: f64 = 8.0;
const MAX_CELL: f64 = 4096.0;

fn clip(poly: &[DVec3], keep: impl Fn(DVec3) -> f64) -> Vec<DVec3> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (da, db) = (keep(a), keep(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            out.push(a + (b - a) * (da / (da - db)));
        }
    }
    out
}

fn clip_to_cell(tri: &[DVec3; 3], lo: DVec2, hi: DVec2) -> Vec<DVec3> {
    let mut p = tri.to_vec();
    p = clip(&p, |v| v.x - lo.x);
    if p.len() >= 3 {
        p = clip(&p, |v| hi.x - v.x);
    }
    if p.len() >= 3 {
        p = clip(&p, |v| v.y - lo.y);
    }
    if p.len() >= 3 {
        p = clip(&p, |v| hi.y - v.y);
    }
    if p.len() >= 3 { p } else { Vec::new() }
}

fn area_xy(poly: &[DVec3]) -> f64 {
    let mut a = 0.0;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

pub fn boxes_under_surface(tris: &[[DVec3; 3]], floor: f64, cell: f64) -> Vec<Aabb> {
    let cell = if cell.is_finite() { cell.clamp(MIN_CELL, MAX_CELL) } else { 64.0 };
    let tris: Vec<&[DVec3; 3]> = tris.iter().filter(|t| t.iter().all(|p| p.is_finite())).collect();
    if tris.is_empty() || !floor.is_finite() {
        return Vec::new();
    }
    let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
    for t in &tris {
        for p in t.iter() {
            lo = lo.min(p.truncate());
            hi = hi.max(p.truncate());
        }
    }
    let x0 = (lo.x / cell).floor() as i64;
    let y0 = (lo.y / cell).floor() as i64;
    let nx = (((hi.x / cell).ceil() as i64) - x0).clamp(0, 4096) as usize;
    let ny = (((hi.y / cell).ceil() as i64) - y0).clamp(0, 4096) as usize;
    if nx == 0 || ny == 0 || nx * ny > 4_000_000 {
        return Vec::new();
    }
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); nx * ny];
    for (i, t) in tris.iter().enumerate() {
        let tl = t.iter().fold(DVec2::splat(f64::INFINITY), |a, p| a.min(p.truncate()));
        let th = t.iter().fold(DVec2::splat(f64::NEG_INFINITY), |a, p| a.max(p.truncate()));
        let cx0 = (((tl.x / cell).floor() as i64) - x0).clamp(0, nx as i64 - 1) as usize;
        let cx1 = (((th.x / cell).ceil() as i64) - x0 - 1).clamp(0, nx as i64 - 1) as usize;
        let cy0 = (((tl.y / cell).floor() as i64) - y0).clamp(0, ny as i64 - 1) as usize;
        let cy1 = (((th.y / cell).ceil() as i64) - y0 - 1).clamp(0, ny as i64 - 1) as usize;
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                buckets[cy * nx + cx].push(i as u32);
            }
        }
    }
    let mut tops: Vec<Option<i64>> = vec![None; nx * ny];
    for cy in 0..ny {
        for cx in 0..nx {
            let clo = DVec2::new((x0 + cx as i64) as f64 * cell, (y0 + cy as i64) as f64 * cell);
            let chi = clo + DVec2::splat(cell);
            let mut covered = 0.0;
            let mut low = f64::INFINITY;
            for &i in &buckets[cy * nx + cx] {
                let t = tris[i as usize];
                let poly = clip_to_cell(t, clo, chi);
                if poly.is_empty() {
                    continue;
                }
                low = poly.iter().fold(low, |m, p| m.min(p.z));
                let up = (t[1] - t[0]).cross(t[2] - t[0]).z;
                if up > 0.0 {
                    covered += area_xy(&poly).abs();
                }
            }
            if covered < cell * cell * 0.999 || !low.is_finite() {
                continue;
            }
            let top = ((low - CLEARANCE - floor) / HEIGHT_STEP).floor() as i64;
            if top >= 1 {
                tops[cy * nx + cx] = Some(top);
            }
        }
    }
    let mut runs: Vec<(usize, usize, usize, usize, i64)> = Vec::new();
    for cy in 0..ny {
        let mut cx = 0;
        while cx < nx {
            let Some(top) = tops[cy * nx + cx] else {
                cx += 1;
                continue;
            };
            let start = cx;
            while cx < nx && tops[cy * nx + cx] == Some(top) {
                cx += 1;
            }
            match runs.iter_mut().find(|r| r.0 == start && r.1 == cx && r.3 == cy && r.4 == top) {
                Some(r) => r.3 = cy + 1,
                None => runs.push((start, cx, cy, cy + 1, top)),
            }
        }
    }
    runs.into_iter()
        .map(|(ax, bx, ay, by, top)| {
            let min = DVec3::new((x0 + ax as i64) as f64 * cell, (y0 + ay as i64) as f64 * cell, floor);
            let max = DVec3::new(
                (x0 + bx as i64) as f64 * cell,
                (y0 + by as i64) as f64 * cell,
                floor + top as f64 * HEIGHT_STEP,
            );
            Aabb::new(min, max)
        })
        .collect()
}

pub(crate) fn block_sides(doc: &mut Document, b: Aabb, material: &str) -> EditResult<Vec<Vec<Side>>> {
    let params = PrimitiveParams {
        kind: Primitive::Block,
        bounds: b,
        material: material.to_owned(),
        ..PrimitiveParams::default()
    };
    let mut next = doc.next_side_id;
    let pieces = make_primitive(&params, &mut || {
        let id = next;
        next = next.saturating_add(1);
        id
    })?;
    doc.next_side_id = next;
    Ok(pieces)
}

impl Document {
    pub fn nodraw_fill_boxes(&self, solids: &[Id], cell: f64) -> (Vec<Aabb>, f64) {
        type Key = (usize, bool, i64);
        let mut groups: Vec<(Key, Vec<[DVec3; 3]>)> = Vec::new();
        for id in solids {
            let Some(n) = self.scene.solids.get(id) else { continue };
            for side in 0..n.solid.sides.len() {
                let Some(mesh) = n.disp_mesh(side) else { continue };
                let normal = mesh.face_normal;
                let axis = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap_or(2);
                if normal[axis].abs() < 0.5 {
                    continue;
                }
                let flip = normal[axis] < 0.0;
                let frame = crate::mesh_disp::Frame::new(axis, flip);
                let floor = mesh.base_positions.iter().map(|p| frame.local(*p).z).fold(f64::INFINITY, f64::min);
                if !floor.is_finite() {
                    continue;
                }
                let key = (axis, flip, (floor * 8.0).round() as i64);
                let at = |i: u32| mesh.positions.get(i as usize).map(|p| frame.local(*p));
                let mut tris = Vec::with_capacity(mesh.indices.len() / 3);
                for t in mesh.indices.chunks_exact(3) {
                    if let (Some(a), Some(b), Some(c)) = (at(t[0]), at(t[1]), at(t[2])) {
                        tris.push(if flip { [a, c, b] } else { [a, b, c] });
                    }
                }
                match groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, list)) => list.extend(tris),
                    None => groups.push((key, tris)),
                }
            }
        }
        let build = |cell: f64| -> Vec<Aabb> {
            let mut out = Vec::new();
            for ((axis, flip, floor), tris) in &groups {
                let frame = crate::mesh_disp::Frame::new(*axis, *flip);
                for b in boxes_under_surface(tris, *floor as f64 / 8.0, cell) {
                    let corners =
                        [b.min, b.max, DVec3::new(b.min.x, b.max.y, b.min.z), DVec3::new(b.max.x, b.min.y, b.max.z)];
                    out.push(Aabb::from_points(corners.map(|c| frame.world(c))));
                }
            }
            out
        };
        let mut cell = if cell.is_finite() { cell.clamp(MIN_CELL, MAX_CELL) } else { 64.0 };
        let mut boxes = build(cell);
        while boxes.len() > MAX_FILL_BOXES && cell < MAX_CELL {
            cell *= 2.0;
            boxes = build(cell);
        }
        (boxes, cell)
    }

    pub fn nodraw_under_displacements(&mut self, solids: &[Id], cell: f64) -> EditResult<Vec<Id>> {
        let any_disp = solids.iter().any(|id| self.scene.solids.get(id).is_some_and(|n| n.has_disp()));
        if !any_disp {
            return Err(EditError::Nothing("select displacements"));
        }
        let (boxes, _) = self.nodraw_fill_boxes(solids, cell);
        self.create_nodraw_boxes(boxes)
    }

    pub fn create_nodraw_boxes(&mut self, boxes: Vec<Aabb>) -> EditResult<Vec<Id>> {
        if boxes.is_empty() {
            return Err(EditError::Nothing("no room behind these displacements for a block"));
        }
        self.tx("Nodraw under displacements", |doc| {
            let mut pieces = Vec::with_capacity(boxes.len());
            for b in boxes {
                pieces.extend(block_sides(doc, b, NODRAW)?);
            }
            let ids = doc.create_solids(pieces, Owner::World)?;
            if ids.len() > 1 {
                let objs: Vec<ObjRef> = ids.iter().map(|id| ObjRef::Solid(*id)).collect();
                doc.group(&objs)?;
            }
            Ok(ids)
        })
    }

    pub fn fill_with_water(&mut self, objs: &[ObjRef], material: &str) -> EditResult<Vec<Id>> {
        let solids = self.scene.expand_solids(objs);
        if solids.is_empty() {
            return Err(EditError::Nothing("select the brushes or displacements around the water"));
        }
        let plain: Vec<Id> =
            solids.iter().copied().filter(|id| self.scene.solids.get(id).is_some_and(|n| !n.has_disp())).collect();
        if plain.len() == solids.len() {
            let mut updates = Vec::with_capacity(plain.len());
            for id in &plain {
                let Some(n) = self.scene.solids.get(id) else { continue };
                let mut s = n.solid.clone();
                for side in &mut s.sides {
                    let m = if side.normal().z > 0.7 { material } else { NODRAW };
                    m.clone_into(&mut side.material);
                }
                updates.push((*id, s));
            }
            return self.tx("Fill with water", |doc| {
                doc.update_solids(updates);
                Ok(plain)
            });
        }
        let mut bounds = Aabb::EMPTY;
        let mut rim = f64::INFINITY;
        let mut meshes = Vec::new();
        for id in &solids {
            let Some(n) = self.scene.solids.get(id) else { continue };
            bounds = bounds.union(&n.geom.aabb);
            for side in 0..n.solid.sides.len() {
                if let Some(m) = n.disp_mesh(side) {
                    meshes.push(m.clone());
                }
            }
        }
        for m in &meshes {
            for p in &m.positions {
                let edge = (p.x - bounds.min.x)
                    .abs()
                    .min((bounds.max.x - p.x).abs())
                    .min((p.y - bounds.min.y).abs())
                    .min((bounds.max.y - p.y).abs());
                if edge <= 2.0 {
                    rim = rim.min(p.z);
                }
            }
        }
        let low = meshes.iter().flat_map(|m| m.positions.iter()).fold(f64::INFINITY, |a, p| a.min(p.z));
        let level = if rim.is_finite() { rim } else { bounds.max.z };
        let bottom = if low.is_finite() { low } else { bounds.min.z };
        let level = level.floor();
        let bottom = bottom.floor();
        if bounds.is_empty() || level - bottom < 1.0 {
            return Err(EditError::Nothing("the selection holds no water: its rim is not above its bottom"));
        }
        let b =
            Aabb::new(DVec3::new(bounds.min.x, bounds.min.y, bottom), DVec3::new(bounds.max.x, bounds.max.y, level));
        self.tx("Fill with water", |doc| {
            let mut pieces = block_sides(doc, b, NODRAW)?;
            for sides in &mut pieces {
                for side in sides.iter_mut() {
                    if side.normal().z > 0.7 {
                        material.clone_into(&mut side.material);
                    }
                }
            }
            doc.create_solids(pieces, Owner::World)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(f: impl Fn(f64, f64) -> f64) -> Vec<[DVec3; 3]> {
        let mut tris = Vec::new();
        let n = 16;
        let s = 32.0;
        let p = |i: i32, j: i32| {
            let (x, y) = (f64::from(i) * s, f64::from(j) * s);
            DVec3::new(x, y, f(x, y))
        };
        for i in 0..n {
            for j in 0..n {
                tris.push([p(i, j), p(i + 1, j), p(i + 1, j + 1)]);
                tris.push([p(i, j), p(i + 1, j + 1), p(i, j + 1)]);
            }
        }
        tris
    }

    fn surface_min_over(tris: &[[DVec3; 3]], b: &Aabb) -> f64 {
        let mut low = f64::INFINITY;
        for t in tris {
            let poly = clip_to_cell(t, b.min.truncate(), b.max.truncate());
            low = poly.iter().fold(low, |m, p| m.min(p.z));
        }
        low
    }

    #[test]
    fn blocks_fill_under_a_hill_without_crossing_the_surface() {
        let tris = grid(|x, y| 300.0 * (1.0 - ((x - 256.0).powi(2) + (y - 256.0).powi(2)).sqrt() / 362.0).max(0.0));
        let boxes = boxes_under_surface(&tris, 0.0, 64.0);
        assert!(!boxes.is_empty());
        let mut volume = 0.0;
        for b in &boxes {
            assert!(b.min.z == 0.0 && b.max.z > 0.0, "{b:?}");
            assert!(b.max.z <= surface_min_over(&tris, b) - CLEARANCE + 1e-9, "{b:?} crosses the surface");
            volume += b.size().x * b.size().y * b.size().z;
        }
        assert!(volume > 5.0e6, "most of the hill is filled: {volume}");
        assert!(boxes_under_surface(&grid(|_, _| 4.0), 0.0, 64.0).is_empty(), "flat ground leaves no room");
        let flat = boxes_under_surface(&grid(|_, _| 129.0), 0.0, 64.0);
        assert_eq!(flat.len(), 1, "a flat plateau merges into one block: {flat:?}");
        assert_eq!(flat[0].max, DVec3::new(512.0, 512.0, 128.0));
    }
}
