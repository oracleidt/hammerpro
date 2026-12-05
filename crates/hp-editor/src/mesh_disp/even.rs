use glam::{DVec2, DVec3};
use hp_geom::DispMesh;
use hp_vmf::DispInfo;

use super::build::{Piece, add_pieces, block_sides, local_box};
use super::{Frame, MeshDispError};
use crate::document::Document;
use crate::selection::{FaceRef, ObjRef};
use crate::{EditError, EditResult, Id, Owner};

const UNDO_EVEN: &str = "Even displacement density";
pub const MIN_SPACING: f64 = 1.0;
pub const MAX_SPACING: f64 = 1024.0;
const AXIS_DOT: f64 = 0.9999;
const FLAT_TOLERANCE: f64 = 0.5;
const ROOM: f64 = 1.01;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EvenResult {
    pub spacing: f64,
    pub faces: usize,
    pub tiles: usize,
    pub resampled: usize,
    pub skipped: usize,
    pub solids: Vec<Id>,
}

struct Surface {
    rows: usize,
    origin: DVec2,
    du: DVec2,
    dv: DVec2,
    positions: Vec<DVec3>,
    alphas: Vec<f64>,
    frame_inv: [f64; 4],
}

impl Surface {
    fn of(frame: &Frame, mesh: &DispMesh) -> Option<Self> {
        let n = mesh.row_len;
        if n < 2 || mesh.base_positions.len() != n * n || mesh.positions.len() != n * n {
            return None;
        }
        let flat = |p: DVec3| {
            let l = frame.local(p);
            DVec2::new(l.x, l.y)
        };
        let origin = flat(mesh.base_positions[0]);
        let du = flat(mesh.base_positions[n - 1]) - origin;
        let dv = flat(mesh.base_positions[(n - 1) * n]) - origin;
        let det = du.x * dv.y - du.y * dv.x;
        if det.abs() < 1e-9 {
            return None;
        }
        Some(Self {
            rows: n,
            origin,
            du,
            dv,
            positions: mesh.positions.clone(),
            alphas: mesh.alphas.clone(),
            frame_inv: [dv.y / det, -dv.x / det, -du.y / det, du.x / det],
        })
    }

    fn sample(&self, at: DVec2) -> (DVec3, f64) {
        let d = at - self.origin;
        let [a, b, c, e] = self.frame_inv;
        let s = (a * d.x + b * d.y).clamp(0.0, 1.0);
        let t = (c * d.x + e * d.y).clamp(0.0, 1.0);
        let last = (self.rows - 1) as f64;
        let (x, y) = (s * last, t * last);
        let (x0, y0) = ((x.floor() as usize).min(self.rows - 2), (y.floor() as usize).min(self.rows - 2));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let k = |i: usize, j: usize| j * self.rows + i;
        let p = |i, j| self.positions[k(i, j)];
        let al = |i, j| self.alphas.get(k(i, j)).copied().unwrap_or(0.0);
        let top = p(x0, y0).lerp(p(x0 + 1, y0), fx);
        let bottom = p(x0, y0 + 1).lerp(p(x0 + 1, y0 + 1), fx);
        let atop = al(x0, y0) + (al(x0 + 1, y0) - al(x0, y0)) * fx;
        let abot = al(x0, y0 + 1) + (al(x0 + 1, y0 + 1) - al(x0, y0 + 1)) * fx;
        (top.lerp(bottom, fy), atop + (abot - atop) * fy)
    }

    fn spacing(&self) -> f64 {
        self.du.length().max(self.dv.length()) / (self.rows - 1) as f64
    }
}

fn polygon_area(poly: &[DVec3], normal: DVec3) -> f64 {
    let mut sum = DVec3::ZERO;
    for i in 0..poly.len() {
        sum += poly[i].cross(poly[(i + 1) % poly.len()]);
    }
    (sum.dot(normal) * 0.5).abs()
}

pub fn power_for(cell: f64, spacing: f64) -> u32 {
    let mut p = 2;
    while p < 4 && cell / f64::from(1u32 << p) > spacing * ROOM {
        p += 1;
    }
    p
}

pub fn tiles_for(len: f64, spacing: f64) -> usize {
    ((len / (spacing * 16.0) - 1e-6).ceil().max(1.0)) as usize
}

struct Plan {
    face: FaceRef,
    frame: Frame,
    rect: (f64, f64, f64, f64),
    height: f64,
    thickness: f64,
    surface: Surface,
    side: hp_vmf::Side,
}

impl Document {
    pub fn even_disp_density(&mut self, faces: &[FaceRef], spacing: Option<f64>) -> EditResult<EvenResult> {
        let mut plans: Vec<Plan> = Vec::new();
        let mut skipped = 0;
        for f in faces {
            let Some(n) = self.scene.solids.get(&f.solid) else { continue };
            let Some(side) = n.solid.sides.get(f.side) else { continue };
            if side.disp.is_none() {
                continue;
            }
            let (Some(g), Some(mesh)) = (n.geom.face_for_side(f.side), n.disp_mesh(f.side)) else {
                skipped += 1;
                continue;
            };
            let normal = g.plane.normal;
            let axis = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())).unwrap_or(2);
            let frame = Frame::new(axis, normal[axis] < 0.0);
            if n.owner != Owner::World || normal.dot(frame.up()) < AXIS_DOT || g.vertices.len() != 4 {
                skipped += 1;
                continue;
            }
            let local: Vec<DVec3> = g.vertices.iter().map(|p| frame.local(*p)).collect();
            let (zmin, zmax) =
                local.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.z), b.max(p.z)));
            let (u0, u1) = local.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.x), b.max(p.x)));
            let (v0, v1) = local.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
            let rect_area = (u1 - u0) * (v1 - v0);
            let area = polygon_area(&g.vertices, normal);
            if zmax - zmin > FLAT_TOLERANCE || (rect_area - area).abs() > rect_area * 0.01 {
                skipped += 1;
                continue;
            }
            let bottom = n.geom.vertices().map(|p| frame.local(p).z).fold(f64::INFINITY, f64::min);
            let Some(surface) = Surface::of(&frame, mesh) else {
                skipped += 1;
                continue;
            };
            plans.push(Plan {
                face: *f,
                frame,
                rect: (u0, u1, v0, v1),
                height: zmax,
                thickness: (zmax - bottom).max(1.0),
                surface,
                side: side.clone(),
            });
        }
        if plans.is_empty() {
            return Err(EditError::Nothing("select displacements on flat, axis aligned brush faces"));
        }
        let spacing = match spacing {
            Some(s) if s.is_finite() => s.clamp(MIN_SPACING, MAX_SPACING),
            Some(_) => return Err(MeshDispError::Option("the spacing must be a number".to_owned()).into()),
            None => {
                plans.iter().map(|p| p.surface.spacing()).fold(f64::INFINITY, f64::min).clamp(MIN_SPACING, MAX_SPACING)
            }
        };
        let mut resample: Vec<(FaceRef, u32)> = Vec::new();
        let mut pieces: Vec<Piece<'_>> = Vec::new();
        let mut replaced: Vec<Id> = Vec::new();
        for plan in &plans {
            let (u0, u1, v0, v1) = plan.rect;
            let (nu, nv) = (tiles_for(u1 - u0, spacing), tiles_for(v1 - v0, spacing));
            let (cu, cv) = ((u1 - u0) / nu as f64, (v1 - v0) / nv as f64);
            let power = power_for(cu.max(cv), spacing);
            if nu * nv == 1 {
                resample.push((plan.face, power));
                continue;
            }
            if pieces.len() + nu * nv > super::MAX_TILES {
                return Err(MeshDispError::TooManyTiles(pieces.len() + nu * nv, super::MAX_TILES).into());
            }
            for j in 0..nv {
                for i in 0..nu {
                    let rect =
                        (u0 + i as f64 * cu, u0 + (i + 1) as f64 * cu, v0 + j as f64 * cv, v0 + (j + 1) as f64 * cv);
                    let bounds = local_box(
                        &plan.frame,
                        (rect.0, rect.1),
                        (rect.2, rect.3),
                        (plan.height - plan.thickness, plan.height),
                    );
                    let (mut sides, top) = block_sides(bounds, &plan.side.material, 0.25, plan.frame.up())?;
                    if let Some(s) = sides.get_mut(top) {
                        s.uaxis = plan.side.uaxis;
                        s.vaxis = plan.side.vaxis;
                        s.lightmap_scale = plan.side.lightmap_scale;
                        s.smoothing_groups = plan.side.smoothing_groups;
                    }
                    let surface = &plan.surface;
                    let frame = &plan.frame;
                    let shape: super::build::Shape<'_> = Box::new(move |disp: &mut DispInfo, mesh: &DispMesh| {
                        let up = frame.up();
                        for (k, base) in mesh.base_positions.iter().enumerate() {
                            let l = frame.local(*base);
                            let (target, alpha) = surface.sample(DVec2::new(l.x, l.y));
                            let delta = target - *base;
                            let dist = delta.length();
                            if let Some(v) = disp.normals.get_mut(k) {
                                *v = if dist > 1e-9 { delta / dist } else { up };
                            }
                            if let Some(v) = disp.distances.get_mut(k) {
                                *v = dist;
                            }
                            if let Some(v) = disp.offsets.get_mut(k) {
                                *v = DVec3::ZERO;
                            }
                            if let Some(v) = disp.alphas.get_mut(k) {
                                *v = alpha;
                            }
                        }
                    });
                    pieces.push(Piece { sides, disp_side: Some(top), power, shape: Some(shape) });
                }
            }
            replaced.push(plan.face.solid);
        }
        let face_count = plans.len();
        let tiles = pieces.len();
        self.transaction(UNDO_EVEN, |doc| {
            let mut resampled = 0;
            for p in 2..=4u32 {
                let list: Vec<FaceRef> = resample.iter().filter(|(_, q)| *q == p).map(|(f, _)| *f).collect();
                if !list.is_empty() {
                    resampled += doc.resample_displacements(&list, p)?;
                }
            }
            let mut solids = Vec::new();
            if !pieces.is_empty() {
                let (ids, _) = add_pieces(doc, pieces)?;
                solids = ids;
                let remove: Vec<ObjRef> = replaced.iter().map(|id| ObjRef::Solid(*id)).collect();
                doc.delete(&remove)?;
            }
            Ok::<_, EditError>(EvenResult { spacing, faces: face_count, tiles, resampled, skipped, solids })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_and_tiles_follow_the_spacing() {
        assert_eq!(power_for(256.0, 64.0), 2);
        assert_eq!(power_for(512.0, 64.0), 3);
        assert_eq!(power_for(1024.0, 64.0), 4);
        assert_eq!(power_for(2048.0, 64.0), 4);
        assert_eq!(tiles_for(1024.0, 64.0), 1);
        assert_eq!(tiles_for(2048.0, 64.0), 2);
        assert_eq!(tiles_for(1500.0, 64.0), 2);
    }
}
