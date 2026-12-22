mod common;

use common::lumps::{Lumps, vertex_of};
use common::{Side, Solid};
use glam::{DMat3, DVec3};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn plane(s: &Side) -> (DVec3, f64) {
    let p = s.points;
    let n = (p[0] - p[1]).cross(p[2] - p[1]).normalize();
    (n, n.dot(p[1]))
}

fn hull(points: &[[DVec3; 4]; 2], material: &str) -> Solid {
    let [a, b] = points;
    let inside = a.iter().chain(b).sum::<DVec3>() / 8.0;
    let mut sides = vec![[a[0], a[1], a[2]], [b[0], b[1], b[2]]];
    for k in 0..4 {
        let j = (k + 1) % 4;
        sides.push([a[k], a[j], b[j]]);
    }
    common::convex(&sides, inside, material)
}

#[allow(clippy::too_many_arguments)]
fn pipe(
    sides: usize,
    inner: f64,
    outer: f64,
    length: f64,
    turn: DMat3,
    at: DVec3,
    round: bool,
    material: &str,
) -> Vec<Solid> {
    let ring = |r: f64, k: usize, x: f64| {
        let a = (k as f64 + 0.5) / sides as f64 * std::f64::consts::TAU;
        let p = turn * DVec3::new(x, r * a.cos(), r * a.sin()) + at;
        if round { p.round() } else { p }
    };
    let h = length * 0.5;
    (0..sides)
        .map(|k| {
            let end = |x: f64| [ring(inner, k, x), ring(outer, k, x), ring(outer, k + 1, x), ring(inner, k + 1, x)];
            hull(&[end(-h), end(h)], material)
        })
        .collect()
}

fn bend(sides: usize, rng: &mut Rng, round: bool, material: &str) -> Vec<Solid> {
    let steps = 5;
    let radius = rng.range(180.0, 300.0);
    let (inner, outer) = (rng.range(60.0, 110.0), 0.0);
    let outer = outer + inner + rng.range(6.0, 20.0);
    let flat = rng.next() < 0.5;
    let ring = |r: f64, k: usize, s: usize| {
        let t = s as f64 / steps as f64 * std::f64::consts::FRAC_PI_2;
        let a = (k as f64 + 0.5) / sides as f64 * std::f64::consts::TAU;
        let d = radius + r * a.cos();
        let p = if flat {
            DVec3::new(d * t.cos() - 150.0, d * t.sin() - 150.0, r * a.sin() + 60.0)
        } else {
            DVec3::new(d * t.cos() - 150.0, r * a.sin(), d * t.sin() - 50.0)
        };
        if round { p.round() } else { p }
    };
    let mut out = Vec::new();
    for s in 0..steps {
        for k in 0..sides {
            let end = |s: usize| [ring(inner, k, s), ring(outer, k, s), ring(outer, k + 1, s), ring(inner, k + 1, s)];
            out.push(hull(&[end(s), end(s + 1)], material));
        }
    }
    out
}

fn outline(planes: &[(DVec3, f64)], k: usize) -> Vec<DVec3> {
    let (n, d) = planes[k];
    let up = if n.z.abs() > 0.7 { DVec3::X } else { DVec3::Z };
    let u = up.cross(n).normalize();
    let v = n.cross(u);
    let c = n * d;
    let r = 65536.0;
    let mut poly = vec![c - u * r - v * r, c + u * r - v * r, c + u * r + v * r, c - u * r + v * r];
    for (i, (pn, pd)) in planes.iter().enumerate() {
        if i == k {
            continue;
        }
        let mut next = Vec::new();
        for j in 0..poly.len() {
            let (a, b) = (poly[j], poly[(j + 1) % poly.len()]);
            let (da, db) = (pn.dot(a) - pd, pn.dot(b) - pd);
            if da <= 0.0 {
                next.push(a);
            }
            if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                next.push(a + (b - a) * (da / (da - db)));
            }
        }
        poly = next;
        if poly.len() < 3 {
            return Vec::new();
        }
    }
    poly
}

fn missing(world: &[Solid], detail: &[Solid], out: &[u8], shift: DVec3, rng: &mut Rng) -> (usize, Vec<String>) {
    let l = Lumps::from_bytes(out);
    let (faces, verts, edges, surf) = (l.faces(), l.vertices(), l.edges(), l.surfedges());
    let polys: Vec<(DVec3, Vec<DVec3>)> = faces
        .iter()
        .map(|f| {
            let pts: Vec<DVec3> = (0..i32::from(f.num_edges))
                .map(|k| verts[vertex_of(&edges, surf[(f.first_edge + k) as usize]) as usize])
                .map(|p| DVec3::new(p[0].into(), p[1].into(), p[2].into()))
                .collect();
            let mut n = DVec3::ZERO;
            for k in 1..pts.len().saturating_sub(1) {
                n -= (pts[k] - pts[0]).cross(pts[k + 1] - pts[0]);
            }
            (n.normalize_or_zero(), pts)
        })
        .collect();
    let (prims, indices) = (l.raw(37), l.raw(39));
    let word = |b: &[u8], at: usize| usize::from(u16::from_le_bytes([b[at], b[at + 1]]));
    let triangles: Vec<Vec<[usize; 3]>> = faces
        .iter()
        .map(|f| {
            if f.num_prims & 0x7fff == 0 {
                return (1..f.num_edges as usize - 1).map(|k| [0, k, k + 1]).collect();
            }
            let at = usize::from(f.first_prim) * 10;
            let (first, count) = (word(prims, at + 2), word(prims, at + 4));
            (0..count / 3).map(|t| [0, 1, 2].map(|k| word(indices, (first + t * 3 + k) * 2))).collect()
        })
        .collect();
    let (nodes, planes, leaves, leaf_faces, head) =
        (l.nodes(), l.planes(), l.leaves(), l.leaf_faces(), l.models()[0].head_node);
    let hulls: Vec<Vec<(DVec3, f64)>> =
        world.iter().chain(detail).map(|s| s.sides.iter().map(plane).collect()).collect();
    let mut lost = Vec::new();
    let mut tested = 0;
    for (bi, h) in hulls.iter().enumerate() {
        for k in 0..h.len() {
            let poly = if bi < 6 { Vec::new() } else { outline(h, k) };
            if poly.is_empty() {
                continue;
            }
            let (n, _) = h[k];
            for _ in 0..40 {
                let mut w: Vec<f64> = poly.iter().map(|_| rng.next().powi(3)).collect();
                let sum: f64 = w.iter().sum();
                w.iter_mut().for_each(|x| *x /= sum);
                let p: DVec3 = poly.iter().zip(&w).map(|(p, w)| *p * *w).sum();
                if h.iter().enumerate().any(|(i, (pn, pd))| i != k && pn.dot(p) - pd > -1.5) {
                    continue;
                }
                let o = p + n * 0.6;
                if hulls.iter().any(|h| h.iter().all(|(pn, pd)| pn.dot(o) - pd < 0.5)) {
                    continue;
                }
                let solid = if bi < world.len() { &world[bi] } else { &detail[bi - world.len()] };
                if solid.sides[k].material.contains("nodraw") {
                    continue;
                }
                let r = o - shift;
                if r.x.abs() > 500.0 || r.y.abs() > 500.0 || r.z > 500.0 || r.z < -60.0 {
                    continue;
                }
                tested += 1;
                let covers = |f: usize| {
                    let (fnormal, pts) = &polys[f];
                    fnormal.dot(n) > 0.999
                        && (fnormal.dot(p - pts[0])).abs() < 0.8
                        && triangles[f].iter().any(|t| {
                            let t = t.map(|k| pts[k]);
                            (t[2] - t[0]).cross(t[1] - t[0]).dot(*fnormal) > 0.0
                                && (0..3).all(|q| {
                                    let (a, b) = (t[q], t[(q + 1) % 3]);
                                    let e = b - a;
                                    e.length() < 1e-6 || fnormal.dot((p - a).cross(e)) / e.length() > -0.5
                                })
                        })
                };
                let listed = [0.05, 0.3, 0.6].iter().any(|step| {
                    let o = p + n * *step;
                    let mut at = head;
                    while at >= 0 {
                        let node = &nodes[at as usize];
                        let pl = &planes[node.plane as usize];
                        let pn = DVec3::new(pl.normal[0].into(), pl.normal[1].into(), pl.normal[2].into());
                        at = node.children[usize::from(pn.dot(o) - f64::from(pl.dist) < 0.0)];
                    }
                    let leaf = &leaves[(-1 - at) as usize];
                    let first = leaf.first_leaf_face as usize;
                    leaf_faces[first..first + leaf.num_leaf_faces as usize].iter().any(|f| covers(*f as usize))
                });
                if !listed {
                    let any = (0..polys.len()).any(covers);
                    lost.push(format!(
                        "brush {bi} side {k} at {p} normal {n}: {}",
                        if any { "not listed by its leaf" } else { "no face" }
                    ));
                }
            }
        }
    }
    (tested, lost)
}

fn check(bends: bool) {
    let mut bad = Vec::new();
    for seed in 1..=10u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let m = "dev/dev_measuregeneric01b";
        let mut world = common::room(DVec3::splat(-512.0), DVec3::splat(512.0), m);
        world.push(common::block(DVec3::new(-512.0, -512.0, -100.0), DVec3::new(512.0, 512.0, -60.0), m));
        let round = seed % 3 != 0;
        let count = 8 + (seed % 3) as usize * 2;
        let mut detail = if bends {
            bend(count, &mut rng, round, m)
        } else {
            let big = DMat3::from_rotation_z(if seed % 2 == 0 { 0.0 } else { rng.range(0.0, 3.0) });
            let mut detail = pipe(count, 120.0, 136.0, 700.0, big, DVec3::ZERO, round, m);
            let small = big * DMat3::from_rotation_z(std::f64::consts::FRAC_PI_2);
            let off = big * DVec3::new(rng.range(-100.0, 100.0), 180.0, rng.range(-40.0, 40.0));
            detail.extend(pipe(count, 60.0, 72.0, 200.0, small, off, round, m));
            detail
        };
        let shift =
            DVec3::new(rng.range(-12000.0, 12000.0), rng.range(-12000.0, 12000.0), rng.range(-8000.0, 8000.0)).round();
        for side in world.iter_mut().chain(&mut detail).flat_map(|s| &mut s.sides) {
            side.points = side.points.map(|p| p + shift);
        }
        let mut map = common::Vmf::new();
        map.world = world.clone();
        map.point("info_player_start", DVec3::new(0.0, 0.0, -20.0) + shift, &[]);
        map.brush_entity("func_detail", &[], detail.clone());
        let out = common::compile(&map.text());
        let (tested, lost) = missing(&world, &detail, &out.bsp, shift, &mut rng);
        assert!(tested > 200, "seed {seed}: only {tested} points");
        if lost.len() > 2 {
            bad.push(format!("seed {seed}: {} of {tested} points lost, first {:?}", lost.len(), &lost[..3]));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn every_open_side_of_overlapping_detail_pipes_has_a_face() {
    check(false);
}

#[test]
fn every_open_side_of_a_bent_detail_tunnel_has_a_face() {
    check(true);
}

#[test]
fn a_leak_through_a_detail_brush_names_it() {
    let mut map = common::maps::leaking();
    map.brush_entity(
        "func_detail",
        &[],
        vec![common::block(DVec3::new(256.0, -16.0, 64.0), DVec3::new(272.0, 16.0, 96.0), "dev/dev_measuregeneric01b")],
    );
    let map = hp_vmf::parse(&map.text()).unwrap();
    let mut lines = Vec::new();
    let out = hp_bspc::compile(
        &map,
        &common::GameMats,
        &hp_bspc::props::NoModels,
        &hp_bspc::CompileOptions::default(),
        &mut |l| lines.push(l.to_owned()),
    )
    .unwrap();
    assert!(out.leak.is_some());
    assert!(lines.iter().any(|l| l.contains("goes through func_detail brush")), "{lines:?}");
}
