use std::collections::HashMap;

use glam::{DVec3, Vec3A};

use super::super::data::MapData;
use super::{SPRP, USE_LIGHTING_ORIGIN, angle_matrix, model};
use crate::materials::contents;
use crate::props::ModelSource;

const STEPS: i32 = 4;
const REACH: f64 = 16.0;
const CLEAR: f64 = 4.0;
const FACE_MARGIN: f64 = 0.1;

pub(crate) fn in_brush(map: &MapData, p: DVec3, margin: f64) -> bool {
    let head = map.models.first().map_or(-1, |m| m.head);
    let Some(leaf) = map.point_leaf(head, p).and_then(|l| map.leafs.get(l)) else { return false };
    (leaf.first_brush..leaf.first_brush + leaf.num_brushes)
        .filter_map(|k| map.leafbrushes.get(k).and_then(|b| map.brushes.get(usize::from(*b))))
        .filter(|b| b.contents as u32 & contents::SOLID != 0)
        .any(|b| {
            map.sides.get(b.first_side..b.first_side + b.num_sides).is_some_and(|sides| {
                !sides.is_empty()
                    && sides
                        .iter()
                        .all(|s| map.planes.get(s.plane).is_some_and(|pl| p.dot(pl.normal) - pl.dist < margin))
            })
        })
}

fn blocked(map: &MapData, p: DVec3) -> bool {
    let head = map.models.first().map_or(-1, |m| m.head);
    map.point_leaf(head, p)
        .and_then(|l| map.leafs.get(l))
        .is_none_or(|l| l.cluster < 0 || l.contents as u32 & contents::SOLID != 0)
        || in_brush(map, p, FACE_MARGIN)
}

fn open_point(map: &MapData, (lo, hi): (DVec3, DVec3), place: &dyn Fn(DVec3) -> DVec3, from: DVec3) -> Option<DVec3> {
    let (lo, hi) = (lo - REACH, hi + REACH);
    let mut spots: Vec<(f64, DVec3)> = Vec::new();
    for x in 0..=STEPS * 2 {
        for y in 0..=STEPS * 2 {
            for z in 0..=STEPS * 2 {
                let t = DVec3::new(f64::from(x), f64::from(y), f64::from(z)) / f64::from(STEPS * 2);
                let p = place(lo + (hi - lo) * t);
                spots.push((p.distance_squared(from), p));
            }
        }
    }
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let clear = |p: DVec3| {
        !blocked(map, p)
            && [DVec3::X, DVec3::Y, DVec3::Z]
                .iter()
                .all(|a| !blocked(map, p + *a * CLEAR) && !blocked(map, p - *a * CLEAR))
    };
    spots.iter().map(|s| s.1).find(|p| clear(*p)).or_else(|| spots.iter().map(|s| s.1).find(|p| !blocked(map, *p)))
}

pub(crate) fn move_lighting_origins(
    games: &mut hp_bsp::GameLumps,
    map: &MapData,
    models: &dyn ModelSource,
) -> Result<usize, String> {
    let Some(g) = games.get(SPRP) else { return Ok(0) };
    let version = g.version;
    let data = g.data().map_err(|e| e.to_string())?.into_owned();
    let (mut lump, format) =
        hp_bsp::staticprops::StaticPropLump::parse(&data, version, None).map_err(|e| e.to_string())?;
    let Some(format) = format else { return Ok(0) };
    let mut headers: HashMap<usize, Option<([f32; 3], [f32; 3], [f32; 3])>> = HashMap::new();
    let names = lump.names.clone();
    let mut moved = 0;
    for p in &mut lump.props {
        if p.flags & USE_LIGHTING_ORIGIN != 0 {
            continue;
        }
        let kind = usize::from(p.prop_type);
        let header = *headers.entry(kind).or_insert_with(|| {
            let mdl = models.read_file(&names.get(kind)?.replace('\\', "/"))?;
            let s = model::studio_header(&mdl)?;
            Some((model::vec_at(&mdl, 92)?, s.hull_min, s.hull_max))
        });
        let Some((light, lo, hi)) = header else { continue };
        let m = angle_matrix(p.angles);
        let origin = Vec3A::from_array(p.origin);
        let place = |v: DVec3| (m * v.as_vec3a() + origin).as_dvec3();
        let from = place(Vec3A::from_array(light).as_dvec3());
        if !from.is_finite() || !blocked(map, from) {
            continue;
        }
        let bounds = (Vec3A::from_array(lo).as_dvec3(), Vec3A::from_array(hi).as_dvec3());
        let Some(open) = open_point(map, bounds, &place, from) else { continue };
        p.lighting_origin = open.as_vec3().to_array();
        p.flags |= USE_LIGHTING_ORIGIN;
        moved += 1;
    }
    if moved > 0 {
        games.set(SPRP, version, lump.to_bytes(format)).map_err(|e| e.to_string())?;
    }
    Ok(moved)
}
