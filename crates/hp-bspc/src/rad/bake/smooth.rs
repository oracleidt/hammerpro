use ahash::{HashMap, HashMapExt};
use glam::Vec3A;
use rayon::prelude::*;

use super::{Ctx, Gather};
use crate::rad::surface::LitFace;

pub(crate) const BOUNCE_BLUR_UNITS: f32 = 64.0;
const SPACING_REACH: f32 = 2.0;
const MAX_REACH: f32 = 512.0;
const SAME_PLANE: f32 = 2.0;
const SAME_FACING: f32 = 0.98;
const LIFT: f32 = 1.0;
const MAX_NEIGHBOURS: usize = 160;

pub(crate) fn luxel_units(f: &LitFace) -> f32 {
    let v = glam::DVec3::new(f.lm[0][0], f.lm[0][1], f.lm[0][2]).length();
    if v > 0.0 && v.is_finite() { (1.0 / v) as f32 } else { 16.0 }
}

#[derive(Clone, Copy)]
struct Point {
    face: u32,
    index: u32,
    pos: Vec3A,
    normal: Vec3A,
    reach: f32,
}

fn cell_of(p: Vec3A, size: f32) -> (i32, i32, i32) {
    let c = (p / size).floor();
    (c.x as i32, c.y as i32, c.z as i32)
}

pub(crate) fn reach_of(f: &LitFace, step: usize) -> f32 {
    let spacing = luxel_units(f) * step.max(1) as f32;
    BOUNCE_BLUR_UNITS.max(spacing * SPACING_REACH).min(MAX_REACH)
}

impl Ctx<'_> {
    pub(super) fn smooth_bounce(&self, grids: &[Gather], total: &mut [Vec<Vec3A>], keep: &[Vec<bool>]) {
        if grids.len() != total.len() || keep.len() != total.len() {
            return;
        }
        let mut points: Vec<Point> = Vec::new();
        let mut first: Vec<usize> = Vec::with_capacity(grids.len());
        for (fi, g) in grids.iter().enumerate() {
            first.push(points.len());
            let reach = self.faces.get(fi).map_or(BOUNCE_BLUR_UNITS, |f| reach_of(f, g.step));
            for (gp, pos) in g.pos.iter().enumerate() {
                let normal = g.normals.get(gp).map_or(Vec3A::Z, |n| n[0]);
                points.push(Point { face: fi as u32, index: gp as u32, pos: *pos, normal, reach });
            }
        }
        if points.is_empty() {
            return;
        }
        let cell = points.iter().map(|p| p.reach).fold(BOUNCE_BLUR_UNITS, f32::min).max(8.0);
        let mut cells: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            cells.entry(cell_of(p.pos, cell)).or_default().push(i as u32);
        }
        let kept = |p: &Point| keep[p.face as usize].get(p.index as usize).copied().unwrap_or(true);
        let neighbours: Vec<Vec<(u32, f32)>> = points
            .par_iter()
            .map(|p| {
                let mut out: Vec<(u32, f32)> = Vec::new();
                let cross = kept(p);
                let span = (p.reach / cell).ceil() as i32;
                let (cx, cy, cz) = cell_of(p.pos, cell);
                let from = p.pos + p.normal * LIFT;
                for dz in -span..=span {
                    for dy in -span..=span {
                        for dx in -span..=span {
                            let Some(list) = cells.get(&(cx + dx, cy + dy, cz + dz)) else { continue };
                            for &qi in list {
                                let q = &points[qi as usize];
                                let d = q.pos.distance(p.pos);
                                if d > p.reach || !kept(q) {
                                    continue;
                                }
                                if q.face != p.face {
                                    if !cross {
                                        continue;
                                    }
                                    if q.normal.dot(p.normal) < SAME_FACING
                                        || p.normal.dot(q.pos - p.pos).abs() > SAME_PLANE
                                    {
                                        continue;
                                    }
                                    let to = q.pos + q.normal * LIFT;
                                    let (dir, len) = ((to - from).normalize_or_zero(), to.distance(from));
                                    if len > 1e-3
                                        && (self.blocked(from, dir, len, false) || self.blocked(to, -dir, len, false))
                                    {
                                        continue;
                                    }
                                }
                                out.push((qi, 1.0 - d / p.reach));
                            }
                        }
                    }
                }
                if out.len() > MAX_NEIGHBOURS {
                    out.sort_by(|a, b| b.1.total_cmp(&a.1));
                    out.truncate(MAX_NEIGHBOURS);
                }
                out
            })
            .collect();
        let source: Vec<Vec<Vec3A>> = total.to_vec();
        let layout: Vec<(usize, usize)> = grids
            .iter()
            .zip(&source)
            .map(|(g, t)| {
                let npts = g.gw * g.gh;
                (npts, t.len().checked_div(npts).unwrap_or(0))
            })
            .collect();
        total.par_iter_mut().enumerate().for_each(|(fi, planes)| {
            let (npts, count) = layout[fi];
            if npts == 0 || count == 0 {
                return;
            }
            for gp in 0..npts {
                let Some(list) = neighbours.get(first[fi] + gp) else { continue };
                if list.is_empty() {
                    continue;
                }
                for plane in 0..count {
                    let (mut sum, mut weight) = (Vec3A::ZERO, 0.0f32);
                    for &(qi, w) in list {
                        let q = &points[qi as usize];
                        let qf = q.face as usize;
                        let (qn, qc) = layout[qf];
                        if qc != count {
                            continue;
                        }
                        if let Some(v) = source[qf].get(plane * qn + q.index as usize) {
                            sum += *v * w;
                            weight += w;
                        }
                    }
                    if weight > 0.0 {
                        planes[plane * npts + gp] = sum / weight;
                    }
                }
            }
        });
    }
}
