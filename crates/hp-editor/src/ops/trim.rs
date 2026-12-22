use glam::DVec3;
use hp_geom::{Aabb, Primitive, PrimitiveParams};

use crate::scene::Owner;
use crate::selection::{FaceRef, ObjRef, SelectOp};
use crate::{Document, EditError, EditResult, Id};

pub const DEFAULT_TRIM_WIDTH: f64 = 8.0;
pub const DEFAULT_TRIM_THICKNESS: f64 = 2.0;
pub const MAX_TRIM_BOARDS: usize = 2048;
const WALL_MAX_Z: f64 = 0.7;
const KEY_STEP: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct TrimOptions {
    pub width: f64,
    pub thickness: f64,
    pub vertical: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Default for TrimOptions {
    fn default() -> Self {
        Self { width: DEFAULT_TRIM_WIDTH, thickness: DEFAULT_TRIM_THICKNESS, vertical: true, top: false, bottom: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrimFace {
    pub points: Vec<DVec3>,
    pub normal: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeKind {
    Vertical,
    Top,
    Bottom,
    Other,
}

fn kind_of(a: DVec3, b: DVec3, center: DVec3) -> EdgeKind {
    let Some(dir) = (b - a).try_normalize() else { return EdgeKind::Other };
    if dir.z.abs() > 0.95 {
        return EdgeKind::Vertical;
    }
    if dir.z.abs() > 0.2 {
        return EdgeKind::Other;
    }
    if (a.z + b.z) * 0.5 >= center.z { EdgeKind::Top } else { EdgeKind::Bottom }
}

fn wanted(kind: EdgeKind, o: &TrimOptions) -> bool {
    match kind {
        EdgeKind::Vertical => o.vertical,
        EdgeKind::Top => o.top,
        EdgeKind::Bottom => o.bottom,
        EdgeKind::Other => false,
    }
}

fn key(a: DVec3, b: DVec3) -> [i64; 6] {
    let q =
        |p: DVec3| [(p.x / KEY_STEP).round() as i64, (p.y / KEY_STEP).round() as i64, (p.z / KEY_STEP).round() as i64];
    let (qa, qb) = (q(a), q(b));
    let (lo, hi) = if qa <= qb { (qa, qb) } else { (qb, qa) };
    [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]]
}

fn prism(a: DVec3, b: DVec3, across: [DVec3; 3]) -> [DVec3; 8] {
    let [p, q, r] = across;
    [a, b, b + p, a + p, a + q, b + q, b + r, a + r]
}

fn center(points: &[DVec3]) -> DVec3 {
    points.iter().fold(DVec3::ZERO, |s, p| s + *p) / points.len().max(1) as f64
}

pub fn trim_boards(faces: &[TrimFace], o: &TrimOptions) -> Vec<[DVec3; 8]> {
    if !(o.width.is_finite() && o.width > 0.0 && o.thickness.is_finite() && o.thickness > 0.0) {
        return Vec::new();
    }
    let walls: Vec<(&TrimFace, DVec3)> = faces
        .iter()
        .filter(|f| f.points.len() >= 3 && f.normal.is_finite() && f.normal.z.abs() < WALL_MAX_Z)
        .map(|f| (f, center(&f.points)))
        .collect();
    let mut seen: Vec<([i64; 6], usize, DVec3, DVec3)> = Vec::new();
    let mut out = Vec::new();
    for (fi, (face, c)) in walls.iter().enumerate() {
        let n = face.normal.normalize();
        let pts = &face.points;
        let count = pts.len();
        for i in 0..count {
            let (a, b) = (pts[i], pts[(i + 1) % count]);
            let kind = kind_of(a, b, *c);
            if !wanted(kind, o) {
                continue;
            }
            let Some(dir) = (b - a).try_normalize() else { continue };
            let mut w = n.cross(dir);
            if (*c - a).dot(w) < 0.0 {
                w = -w;
            }
            let mut start = 0.0;
            let k = key(a, b);
            if let Some(&(_, other, on, oc)) = seen.iter().find(|s| s.0 == k && s.1 != fi) {
                let mid = (a + b) * 0.5;
                let side = (oc - mid).dot(n);
                if side < -1e-3 && on.dot(n) < 0.99 {
                    let _ = other;
                    out.push(prism(a, b, [n * o.thickness, on * o.thickness, (n + on) * o.thickness]));
                } else if side > 1e-3 {
                    start = o.thickness;
                }
            }
            seen.push((k, fi, n, *c));
            let (mut a2, mut b2) = (a, b);
            if matches!(kind, EdgeKind::Top | EdgeKind::Bottom) && o.vertical {
                let prev = (pts[(i + count - 1) % count], a);
                let next = (b, pts[(i + 2) % count]);
                if kind_of(prev.0, prev.1, *c) == EdgeKind::Vertical {
                    a2 += dir * o.width;
                }
                if kind_of(next.0, next.1, *c) == EdgeKind::Vertical {
                    b2 -= dir * o.width;
                }
                if (b2 - a2).dot(dir) <= 0.05 {
                    continue;
                }
            }
            let far = o.width.max(start + 0.5);
            let base = [a2 + w * start, b2 + w * start, b2 + w * far, a2 + w * far];
            let t = n * o.thickness;
            out.push([base[0], base[1], base[2], base[3], base[0] + t, base[1] + t, base[2] + t, base[3] + t]);
            if out.len() >= MAX_TRIM_BOARDS {
                return out;
            }
        }
    }
    out
}

impl Document {
    pub fn trim_faces(&self, faces: &[FaceRef]) -> Vec<FaceRef> {
        if !faces.is_empty() {
            return faces.to_vec();
        }
        let mut out = Vec::new();
        for id in self.selected_solid_ids() {
            let Some(node) = self.scene.solids.get(&id) else { continue };
            for f in &node.geom.faces {
                let Some(side) = node.solid.sides.get(f.side_index) else { continue };
                let tool = side.material.trim().get(..6).is_some_and(|p| p.eq_ignore_ascii_case("tools/"));
                if !tool && f.normal().z.abs() < WALL_MAX_Z {
                    out.push(FaceRef::new(id, f.side_index));
                }
            }
        }
        out
    }

    pub fn trim_plan(&self, faces: &[FaceRef], o: &TrimOptions) -> Vec<[DVec3; 8]> {
        let list: Vec<TrimFace> = self
            .trim_faces(faces)
            .iter()
            .filter_map(|f| {
                let node = self.scene.solids.get(&f.solid)?;
                let face = node.geom.face_for_side(f.side)?;
                Some(TrimFace { points: face.vertices.clone(), normal: face.plane.normal })
            })
            .collect();
        trim_boards(&list, o)
    }

    pub fn add_trims(&mut self, faces: &[FaceRef], o: &TrimOptions, material: &str) -> EditResult<Vec<Id>> {
        let boards = self.trim_plan(faces, o);
        if boards.is_empty() {
            return Err(EditError::Nothing("no wall edge to trim"));
        }
        self.tx("Add trims", |doc| {
            let mut ids = Vec::with_capacity(boards.len());
            for points in &boards {
                let bounds = Aabb::from_points(points.iter().copied());
                if bounds.size().min_element() < 0.05 {
                    continue;
                }
                let params = PrimitiveParams {
                    kind: Primitive::Block,
                    bounds,
                    material: material.to_owned(),
                    ..PrimitiveParams::default()
                };
                let made = doc.create_primitive(&params, Owner::World)?;
                let id = *made.first().ok_or(EditError::Nothing("no solid created"))?;
                doc.set_solid_vertices(id, points)?;
                ids.push(id);
            }
            let objs: Vec<ObjRef> = ids.iter().map(|id| ObjRef::Solid(*id)).collect();
            if objs.len() > 1 {
                doc.group(&objs)?;
            }
            doc.select(&objs, SelectOp::Replace);
            Ok(ids)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(x0: f64, x1: f64, y: f64, normal: DVec3) -> TrimFace {
        TrimFace {
            points: vec![
                DVec3::new(x0, y, 0.0),
                DVec3::new(x1, y, 0.0),
                DVec3::new(x1, y, 128.0),
                DVec3::new(x0, y, 128.0),
            ],
            normal,
        }
    }

    fn side(x: f64, y0: f64, y1: f64, normal: DVec3) -> TrimFace {
        TrimFace {
            points: vec![
                DVec3::new(x, y0, 0.0),
                DVec3::new(x, y1, 0.0),
                DVec3::new(x, y1, 128.0),
                DVec3::new(x, y0, 128.0),
            ],
            normal,
        }
    }

    fn bounds(b: &[DVec3; 8]) -> Aabb {
        Aabb::from_points(b.iter().copied())
    }

    #[test]
    fn an_outside_corner_gets_two_boards_and_a_corner_post() {
        let front = wall(0.0, 256.0, 0.0, DVec3::NEG_Y);
        let right = side(256.0, 0.0, 256.0, DVec3::X);
        let o = TrimOptions::default();
        let boards = trim_boards(&[front, right], &o);
        assert_eq!(boards.len(), 5, "two ends per wall, one shared corner post");
        let post = boards.iter().map(bounds).find(|b| b.min.x >= 255.9 && b.max.y <= 0.1).expect("corner post");
        assert!(
            (post.size().x - 2.0).abs() < 1e-9
                && (post.size().y - 2.0).abs() < 1e-9
                && (post.size().z - 128.0).abs() < 1e-9
        );
        let corner_front = boards
            .iter()
            .map(bounds)
            .find(|b| b.max.x >= 255.9 && b.min.x >= 247.9 && b.max.y <= 0.1)
            .expect("front board");
        assert_eq!((corner_front.size().x, corner_front.size().y), (8.0, 2.0), "8 wide on the wall, 2 thick outward");
        assert!(corner_front.max.y <= 0.0 + 1e-9, "the board sits on the outside of the wall");
    }

    #[test]
    fn an_inside_corner_does_not_overlap() {
        let back = wall(0.0, 256.0, 256.0, DVec3::NEG_Y);
        let left = side(0.0, 0.0, 256.0, DVec3::X);
        let boards = trim_boards(&[back, left], &TrimOptions::default());
        let at_corner: Vec<Aabb> = boards.iter().map(bounds).filter(|b| b.min.x < 16.0 && b.max.y > 240.0).collect();
        assert_eq!(at_corner.len(), 2);
        let (a, b) = (at_corner[0], at_corner[1]);
        let overlap = a.min.x < b.max.x - 1e-6
            && b.min.x < a.max.x - 1e-6
            && a.min.y < b.max.y - 1e-6
            && b.min.y < a.max.y - 1e-6;
        assert!(!overlap, "{a:?} {b:?}");
    }

    #[test]
    fn top_and_bottom_boards_stop_at_the_corner_boards() {
        let front = wall(0.0, 256.0, 0.0, DVec3::NEG_Y);
        let o = TrimOptions { top: true, bottom: true, ..TrimOptions::default() };
        let boards = trim_boards(std::slice::from_ref(&front), &o);
        assert_eq!(boards.len(), 4);
        let top = boards.iter().map(bounds).find(|b| b.max.z >= 127.9 && b.min.z >= 119.9).expect("top");
        assert_eq!((top.min.x, top.max.x), (8.0, 248.0));
        let floor =
            TrimFace { points: front.points.iter().map(|p| DVec3::new(p.x, p.z, 0.0)).collect(), normal: DVec3::Z };
        assert!(trim_boards(&[floor], &o).is_empty(), "floors and roofs are not walls");
        assert!(trim_boards(&[front], &TrimOptions { width: 0.0, ..o }).is_empty());
    }
}
