use glam::DVec3;
use hp_bspc::cubemap::boxproj::{ProbeBox, to_room};

const SPREAD: f64 = 48.0;
const REACH: f64 = 8192.0;
const MIN_HALF: f64 = 16.0;
const WALL_RAYS: u32 = 48;
const WALL_STEP: f64 = 4.0;

fn origin_of(e: &hp_vmf::Entity) -> Option<DVec3> {
    let v: Vec<f64> = e.get("origin")?.split_ascii_whitespace().filter_map(|x| x.parse().ok()).collect();
    (v.len() == 3 && v.iter().all(|x| x.is_finite())).then(|| DVec3::new(v[0], v[1], v[2]))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn quarter(angle: f64) -> f64 {
    let a = angle.rem_euclid(90.0);
    if a > 45.0 { a - 90.0 } else { a }
}

fn turned(yaw: f64) -> [DVec3; 3] {
    let (s, c) = yaw.to_radians().sin_cos();
    [DVec3::new(c, s, 0.0), DVec3::new(-s, c, 0.0), DVec3::Z]
}

fn room_yaw(idx: &hp_editor::optimize::SolidIndex, o: DVec3) -> f64 {
    let mut walls: Vec<f64> = Vec::new();
    for k in 0..WALL_RAYS {
        let a = f64::from(k) / f64::from(WALL_RAYS) * std::f64::consts::TAU;
        let dir = DVec3::new(a.cos(), a.sin(), 0.0);
        let near = o + DVec3::new(-dir.y, dir.x, 0.0) * WALL_STEP;
        if !idx.clear_line(o, near) {
            continue;
        }
        let (Some(t0), Some(t1)) = (idx.ray_hit(o, dir, REACH), idx.ray_hit(near, dir, REACH)) else { continue };
        let along = near + dir * t1 - (o + dir * t0);
        if along.length() < WALL_STEP * 6.0 {
            walls.push(quarter(along.y.atan2(along.x).to_degrees()));
        }
    }
    let alike = |w: f64| walls.iter().filter(|v| quarter(**v - w).abs() < 1.5).count();
    let Some(best) = walls.iter().copied().max_by_key(|w| alike(*w)) else { return 0.0 };
    if alike(best) * 5 < walls.len() * 2 || alike(best) <= alike(0.0) {
        return 0.0;
    }
    let group: Vec<f64> = walls.iter().map(|v| quarter(v - best)).filter(|d| d.abs() < 1.5).collect();
    let yaw = quarter(best + group.iter().sum::<f64>() / group.len() as f64);
    if yaw.abs() < 0.5 { 0.0 } else { (yaw * 100.0).round() / 100.0 }
}

pub(crate) fn room_box(idx: &hp_editor::optimize::SolidIndex, o: DVec3) -> Option<ProbeBox> {
    if idx.contains(o).is_some() {
        return None;
    }
    let yaw = room_yaw(idx, o);
    let axes = turned(yaw);
    let mut lo = DVec3::ZERO;
    let mut hi = DVec3::ZERO;
    for (a, axis) in axes.iter().enumerate() {
        let (u, v) = (axes[(a + 1) % 3], axes[(a + 2) % 3]);
        for sign in [-1.0, 1.0] {
            let dir = *axis * sign;
            let mut hits = Vec::new();
            for du in [-SPREAD, 0.0, SPREAD] {
                for dv in [-SPREAD, 0.0, SPREAD] {
                    let start = o + u * du + v * dv;
                    if idx.contains(start).is_some() || !idx.clear_line(o, start) {
                        continue;
                    }
                    if let Some(t) = idx.ray_hit(start, dir, REACH) {
                        hits.push(t);
                    }
                }
            }
            if hits.len() < 3 {
                return None;
            }
            let d = median(hits).max(MIN_HALF);
            if sign < 0.0 {
                lo[a] = o[a] - d;
            } else {
                hi[a] = o[a] + d;
            }
        }
    }
    Some(ProbeBox { lo, hi, yaw })
}

fn brush_box(e: &hp_vmf::Entity, o: DVec3) -> Option<ProbeBox> {
    let solids = hp_geom::build_solids(&e.solids);
    let points: Vec<DVec3> =
        solids.iter().filter(|g| g.valid).flat_map(|g| &g.faces).flat_map(|f| f.vertices.iter().copied()).collect();
    let edge = solids
        .iter()
        .filter(|g| g.valid)
        .flat_map(|g| &g.faces)
        .flat_map(|f| (0..f.vertices.len()).map(move |k| f.vertices[(k + 1) % f.vertices.len()] - f.vertices[k]))
        .filter(|d| d.z.abs() < 0.1 && d.length() > 1.0)
        .max_by(|a, b| a.length().total_cmp(&b.length()));
    let yaw = edge.map_or(0.0, |d| quarter(d.y.atan2(d.x).to_degrees()));
    let yaw = if yaw.abs() < 0.1 { 0.0 } else { (yaw * 1000.0).round() / 1000.0 };
    let mut lo = DVec3::INFINITY;
    let mut hi = DVec3::NEG_INFINITY;
    for p in points {
        let q = to_room(yaw, p - o) + o;
        (lo, hi) = (lo.min(q), hi.max(q));
    }
    (lo.is_finite() && hi.is_finite() && (hi - lo).min_element() > 1.0).then_some(ProbeBox { lo, hi, yaw })
}

pub(crate) fn place_boxes(map: &mut hp_vmf::Map) -> String {
    let doc = hp_editor::Document::from_map(map.clone());
    let idx = hp_editor::optimize::SolidIndex::new(&doc, false);
    let obbs: Vec<(String, hp_vmf::Entity)> = map
        .entities
        .iter()
        .filter(|e| e.classname.eq_ignore_ascii_case(hp_bspc::cubemap::PARALLAX_OBB_CLASS))
        .filter_map(|e| Some((e.get("targetname")?.trim().to_ascii_lowercase(), e.clone())))
        .collect();
    let (mut boxed, mut open, mut total) = (0usize, 0usize, 0usize);
    for e in map.entities.iter_mut().filter(|e| e.classname.eq_ignore_ascii_case("env_cubemap")) {
        total += 1;
        if e.get(hp_bspc::cubemap::boxproj::BOX_KEY).is_some_and(|v| hp_bspc::cubemap::boxproj::parse_box(v).is_some())
        {
            boxed += 1;
            continue;
        }
        let named = e.get("parallaxobb").map(|n| n.trim().to_ascii_lowercase()).filter(|n| !n.is_empty());
        let found = origin_of(e).and_then(|o| {
            named
                .and_then(|n| obbs.iter().find(|(name, _)| *name == n).and_then(|(_, b)| brush_box(b, o.trunc())))
                .or_else(|| room_box(&idx, o))
        });
        match found {
            Some(b) => {
                e.set(hp_bspc::cubemap::boxproj::BOX_KEY, hp_bspc::cubemap::boxproj::box_text(&b));
                boxed += 1;
            }
            None => open += 1,
        }
    }
    format!(
        "Parallax corrected cubemaps: {boxed} of {total} env_cubemap got the box of their room{}",
        if open > 0 {
            format!(", {open} outdoors or in an open area keep the plain reflection")
        } else {
            String::new()
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: &mut u32, a: DVec3, b: DVec3) -> String {
        let mut out = String::new();
        *id += 1;
        out.push_str(&format!("\tsolid\n\t{{\n\t\t\"id\" \"{id}\"\n"));
        let planes = [
            ((a.x, b.y, b.z), (b.x, b.y, b.z), (b.x, a.y, b.z)),
            ((a.x, a.y, a.z), (b.x, a.y, a.z), (b.x, b.y, a.z)),
            ((a.x, b.y, b.z), (a.x, a.y, b.z), (a.x, a.y, a.z)),
            ((b.x, b.y, a.z), (b.x, a.y, a.z), (b.x, a.y, b.z)),
            ((b.x, b.y, b.z), (a.x, b.y, b.z), (a.x, b.y, a.z)),
            ((b.x, a.y, a.z), (a.x, a.y, a.z), (a.x, a.y, b.z)),
        ];
        for (p, q, r) in planes {
            *id += 1;
            out.push_str(&format!(
                "\t\tside\n\t\t{{\n\t\t\t\"id\" \"{id}\"\n\t\t\t\"plane\" \"({} {} {}) ({} {} {}) ({} {} {})\"\n\t\t\t\"material\" \"BRICK/BRICKWALL001A\"\n\t\t\t\"uaxis\" \"[1 0 0 0] 0.25\"\n\t\t\t\"vaxis\" \"[0 -1 0 0] 0.25\"\n\t\t}}\n",
                p.0, p.1, p.2, q.0, q.1, q.2, r.0, r.1, r.2
            ));
        }
        out.push_str("\t}\n");
        out
    }

    #[test]
    fn cubemaps_get_the_box_of_their_room() {
        let mut id = 1;
        let (lo, hi) = (DVec3::new(0.0, 0.0, 0.0), DVec3::new(512.0, 384.0, 256.0));
        let t = 16.0;
        let mut world = String::new();
        world.push_str(&block(&mut id, DVec3::new(lo.x - t, lo.y - t, lo.z - t), DVec3::new(hi.x + t, hi.y + t, lo.z)));
        world.push_str(&block(&mut id, DVec3::new(lo.x - t, lo.y - t, hi.z), DVec3::new(hi.x + t, hi.y + t, hi.z + t)));
        world.push_str(&block(&mut id, DVec3::new(lo.x - t, lo.y - t, lo.z), DVec3::new(lo.x, hi.y + t, hi.z)));
        world.push_str(&block(&mut id, DVec3::new(hi.x, lo.y - t, lo.z), DVec3::new(hi.x + t, hi.y + t, hi.z)));
        world.push_str(&block(&mut id, DVec3::new(lo.x, lo.y - t, lo.z), DVec3::new(hi.x, lo.y, hi.z)));
        world.push_str(&block(&mut id, DVec3::new(lo.x, hi.y, lo.z), DVec3::new(hi.x, hi.y + t, hi.z)));
        let text = format!(
            "world\n{{\n\t\"id\" \"1\"\n\t\"classname\" \"worldspawn\"\n{world}}}\nentity\n{{\n\t\"id\" \"900\"\n\t\"classname\" \"env_cubemap\"\n\t\"origin\" \"128 100 64\"\n}}\nentity\n{{\n\t\"id\" \"901\"\n\t\"classname\" \"env_cubemap\"\n\t\"origin\" \"4000 4000 4000\"\n}}\n"
        );
        let mut map = hp_vmf::parse(&text).expect("vmf");
        let line = place_boxes(&mut map);
        assert!(line.contains("1 of 2"), "{line}");
        let key = map.entities[0].get(hp_bspc::cubemap::boxproj::BOX_KEY).expect("box");
        let b = hp_bspc::cubemap::boxproj::parse_box(key).expect("parsed");
        assert!(b.lo.distance(lo) < 1.0 && b.hi.distance(hi) < 1.0 && b.yaw == 0.0, "{b:?}");
        assert!(
            map.entities[1].get(hp_bspc::cubemap::boxproj::BOX_KEY).is_none(),
            "the cubemap in the void has no box"
        );
    }

    #[test]
    fn a_room_at_an_angle_gets_a_turned_box() {
        let mut id = 1;
        let (lo, hi, t) = (DVec3::new(-200.0, -120.0, 0.0), DVec3::new(300.0, 160.0, 256.0), 16.0);
        let walls = [
            (DVec3::new(lo.x - t, lo.y - t, lo.z - t), DVec3::new(hi.x + t, hi.y + t, lo.z)),
            (DVec3::new(lo.x - t, lo.y - t, hi.z), DVec3::new(hi.x + t, hi.y + t, hi.z + t)),
            (DVec3::new(lo.x - t, lo.y - t, lo.z), DVec3::new(lo.x, hi.y + t, hi.z)),
            (DVec3::new(hi.x, lo.y - t, lo.z), DVec3::new(hi.x + t, hi.y + t, hi.z)),
            (DVec3::new(lo.x, lo.y - t, lo.z), DVec3::new(hi.x, lo.y, hi.z)),
            (DVec3::new(lo.x, hi.y, lo.z), DVec3::new(hi.x, hi.y + t, hi.z)),
        ];
        let world: String = walls.iter().map(|(a, b)| block(&mut id, *a, *b)).collect();
        let text = format!(
            "world\n{{\n\t\"id\" \"1\"\n\t\"classname\" \"worldspawn\"\n{world}}}\nentity\n{{\n\t\"id\" \"900\"\n\t\"classname\" \"env_cubemap\"\n\t\"origin\" \"0 0 64\"\n}}\n"
        );
        let mut map = hp_vmf::parse(&text).expect("vmf");
        let x = turned(30.0)[0];
        for p in map.world.solids.iter_mut().flat_map(|s| &mut s.sides).flat_map(|s| &mut s.plane) {
            *p = DVec3::new(p.x * x.x - p.y * x.y, p.x * x.y + p.y * x.x, p.z);
        }
        place_boxes(&mut map);
        let key = map.entities[0].get(hp_bspc::cubemap::boxproj::BOX_KEY).expect("box");
        let b = hp_bspc::cubemap::boxproj::parse_box(key).expect("parsed");
        assert!((b.yaw - 30.0).abs() < 0.2, "{b:?}");
        assert!(b.lo.distance(lo) < 3.0 && b.hi.distance(hi) < 3.0, "{b:?}");
    }
}
