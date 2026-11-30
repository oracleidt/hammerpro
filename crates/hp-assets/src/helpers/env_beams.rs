use ahash::AHashSet;
use glam::DVec3;
use hp_editor::{Document, Id};
use hp_render::{MaterialId, ObjectId, WorldBeam};
use hp_vmf::Entity;

use crate::entities::entity_object;
use crate::material::{AnaLook, MatKind};
use crate::producer::{DerivedBuild, DerivedProducer, ProducerChanges, ProducerCx};

pub(crate) const DEFAULT_TEXTURE: &str = "sprites/laserbeam";
const DEFAULT_WIDTH: f64 = 2.0;
const MAX_WIDTH: f64 = 102.3;
const DEFAULT_BRIGHTNESS: f64 = 100.0;
const MAX_BEAMS: usize = 512;
const SF_START_ON: i64 = 1;

pub(crate) fn is_env_beam(class: &str) -> bool {
    class.trim().eq_ignore_ascii_case("env_beam")
}

fn num(e: &Entity, key: &str) -> Option<f64> {
    e.get(key).and_then(|s| s.split_ascii_whitespace().next()?.parse::<f64>().ok()).filter(|v| v.is_finite())
}

pub(crate) fn beam_material(e: &Entity) -> String {
    let raw = e.get("texture").map(str::trim).filter(|t| !t.is_empty()).unwrap_or(DEFAULT_TEXTURE);
    let mut t = raw.replace('\\', "/").to_ascii_lowercase();
    if let Some(rest) = t.strip_prefix("materials/") {
        t = rest.to_owned();
    }
    for ext in [".spr", ".vmt"] {
        if let Some(rest) = t.strip_suffix(ext) {
            t = rest.to_owned();
        }
    }
    t
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EnvBeam {
    pub start: DVec3,
    pub end: DVec3,
    pub width: f64,
    pub color: [f32; 3],
    pub hdr_scale: f32,
    pub material: String,
}

fn color(e: &Entity) -> [f32; 3] {
    let rgb: Vec<f32> = e
        .get("rendercolor")
        .unwrap_or("255 255 255")
        .split_ascii_whitespace()
        .take(3)
        .filter_map(|c| c.parse::<f32>().ok())
        .filter(|c| c.is_finite())
        .map(|c| (c / 255.0).clamp(0.0, 1.0))
        .collect();
    let amount = (num(e, "renderamt").unwrap_or(DEFAULT_BRIGHTNESS) / 255.0).clamp(0.0, 1.0) as f32;
    match rgb.as_slice() {
        [r, g, b] => [r * amount, g * amount, b * amount],
        _ => [amount; 3],
    }
}

fn end_point(e: &Entity, key: &str, own: DVec3, find: &dyn Fn(&str) -> Option<DVec3>) -> Option<DVec3> {
    match e.get(key).map(str::trim).filter(|v| !v.is_empty()) {
        Some(name) => find(name),
        None => Some(own),
    }
}

pub(crate) fn env_beam(e: &Entity, find: &dyn Fn(&str) -> Option<DVec3>) -> Option<EnvBeam> {
    let own = e.origin().filter(|o| o.is_finite())?;
    let flags = num(e, "spawnflags").map_or(SF_START_ON, |f| f as i64);
    if flags & SF_START_ON == 0 {
        return None;
    }
    let start = end_point(e, "LightningStart", own, find)?;
    let end = end_point(e, "LightningEnd", own, find)?;
    if start.distance(end) < 1.0 {
        return None;
    }
    Some(EnvBeam {
        start,
        end,
        width: num(e, "BoltWidth").unwrap_or(DEFAULT_WIDTH).clamp(0.1, MAX_WIDTH),
        color: color(e),
        hdr_scale: num(e, "HDRColorScale").unwrap_or(1.0).clamp(0.0, 64.0) as f32,
        material: beam_material(e),
    })
}

fn named_origin(doc: &Document, name: &str) -> Option<DVec3> {
    let mut ids = doc.entities_named(name);
    ids.sort_unstable();
    ids.into_iter().find_map(|id| doc.scene().entity(id).and_then(|n| n.entity.origin()).filter(|o| o.is_finite()))
}

pub(crate) fn world_beam(b: &EnvBeam, material: MaterialId, srgb: bool, object: ObjectId) -> WorldBeam {
    WorldBeam {
        object,
        material,
        start: b.start.as_vec3().to_array(),
        end: b.end.as_vec3().to_array(),
        width: b.width as f32,
        color: b.color,
        srgb_color: srgb,
        hdr_scale: b.hdr_scale,
        halo_scale: 0.0,
        glow: None,
    }
}

#[derive(Default)]
pub(crate) struct EnvBeamProducer {
    ids: AHashSet<Id>,
    materials: Vec<String>,
    waiting: bool,
    dirty: bool,
}

impl DerivedProducer for EnvBeamProducer {
    fn name(&self) -> &'static str {
        "env_beams"
    }

    fn changed(&mut self, changes: &ProducerChanges<'_>, cx: &ProducerCx<'_>) -> bool {
        if changes.full || changes.entities || changes.doc.everything {
            self.dirty = true;
            return true;
        }
        if self.waiting && self.materials.iter().all(|m| !matches!(cx.assets.mats.ana_look(m), AnaLook::Loading)) {
            self.dirty = true;
        }
        let scene = cx.doc.scene();
        let beam_touched =
            |id: &Id| self.ids.contains(id) || scene.entity(*id).is_some_and(|n| is_env_beam(&n.entity.classname));
        let endpoints_may_move = !self.ids.is_empty() && !changes.doc.entities_changed.is_empty();
        if changes.doc.entities_changed.iter().any(beam_touched)
            || endpoints_may_move
            || changes.doc.entities_removed.iter().any(|id| self.ids.contains(id))
            || changes.doc.visibility_changed
        {
            self.dirty = true;
        }
        self.dirty
    }

    fn build(&mut self, cx: &mut ProducerCx<'_>) -> DerivedBuild {
        self.dirty = false;
        self.ids.clear();
        let doc = cx.doc;
        let find = |name: &str| named_origin(doc, name);
        let mut found: Vec<(Id, EnvBeam)> = doc
            .scene()
            .entities()
            .iter()
            .filter(|(id, n)| is_env_beam(&n.entity.classname) && doc.is_entity_visible(**id))
            .filter_map(|(id, n)| Some((*id, env_beam(&n.entity, &find)?)))
            .collect();
        found.sort_unstable_by_key(|(id, _)| *id);
        found.truncate(MAX_BEAMS);
        let mut materials: Vec<String> = found.iter().map(|(_, b)| b.material.clone()).collect();
        materials.sort_unstable();
        materials.dedup();
        let mut waiting = false;
        let mut beams = Vec::with_capacity(found.len());
        for (id, b) in found {
            self.ids.insert(id);
            let material = cx.assets.asset_material(&b.material, MatKind::EntitySprite);
            let srgb = match cx.assets.mats.ana_look(&b.material) {
                AnaLook::Ready(a) => a.sprite_srgb,
                AnaLook::Missing => true,
                AnaLook::Loading => {
                    waiting = true;
                    true
                }
            };
            beams.push(world_beam(&b, material, srgb, entity_object(id)));
        }
        self.materials = materials;
        self.waiting = waiting;
        DerivedBuild { beams: Some(beams), ..DerivedBuild::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ent(keys: &[(&str, &str)]) -> Entity {
        let mut e = Entity { classname: "env_beam".to_owned(), ..Default::default() };
        e.set("origin", "0 0 64");
        for (k, v) in keys {
            e.set(k, *v);
        }
        e
    }

    fn targets(name: &str) -> Option<DVec3> {
        match name {
            "a" => Some(DVec3::new(0.0, 0.0, 0.0)),
            "b" => Some(DVec3::new(256.0, 0.0, 0.0)),
            _ => None,
        }
    }

    #[test]
    fn a_beam_runs_between_its_start_and_end_targets() {
        let b = env_beam(&ent(&[("LightningStart", "a"), ("LightningEnd", "b")]), &targets).expect("beam");
        assert_eq!((b.start, b.end), (DVec3::ZERO, DVec3::new(256.0, 0.0, 0.0)));
        assert_eq!(b.width, 2.0);
        assert_eq!(b.material, "sprites/laserbeam");
        assert!((b.color[0] - 100.0 / 255.0).abs() < 1e-6, "renderamt defaults to 100");
        let own = env_beam(&ent(&[("LightningEnd", "b")]), &targets).expect("from its own origin");
        assert_eq!(own.start, DVec3::new(0.0, 0.0, 64.0));
    }

    #[test]
    fn keys_follow_the_game() {
        let b = env_beam(
            &ent(&[
                ("LightningStart", "a"),
                ("LightningEnd", "b"),
                ("BoltWidth", "8"),
                ("texture", "Materials\\Sprites\\PhysBeam.vmt"),
                ("rendercolor", "255 0 0"),
                ("renderamt", "255"),
            ]),
            &targets,
        )
        .expect("beam");
        assert_eq!(b.width, 8.0);
        assert_eq!(b.material, "sprites/physbeam");
        assert_eq!(b.color, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn beams_that_cannot_show_are_skipped() {
        assert!(
            env_beam(&ent(&[("LightningStart", "a"), ("LightningEnd", "b"), ("spawnflags", "0")]), &targets).is_none(),
            "not Start On"
        );
        assert!(env_beam(&ent(&[("LightningStart", "missing"), ("LightningEnd", "b")]), &targets).is_none());
        assert!(env_beam(&ent(&[]), &targets).is_none(), "no target: no length");
    }
}
