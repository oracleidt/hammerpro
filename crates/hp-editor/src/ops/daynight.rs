use glam::DVec3;
use hp_vmf::Connection;

use crate::{Document, EditError, EditResult, Id};

pub const LAMP_NAME: &str = "dn_lamp";
pub const DEFAULT_CYCLE_SECONDS: f64 = 1200.0;
pub const MIN_CYCLE_SECONDS: f64 = 60.0;
pub const MAX_CYCLE_SECONDS: f64 = 86_400.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Phase {
    name: &'static str,
    at: f64,
    top: &'static str,
    bottom: &'static str,
    dusk: &'static str,
    sun: &'static str,
    stars: &'static str,
    fog: &'static str,
    shadow_pitch: f64,
    lamps: Option<bool>,
}

const PHASES: [Phase; 4] = [
    Phase {
        name: "dn_dawn",
        at: 0.0,
        top: "0.22 0.32 0.55",
        bottom: "0.85 0.55 0.4",
        dusk: "1",
        sun: "1 0.6 0.35",
        stars: "1",
        fog: "190 140 120",
        shadow_pitch: 170.0,
        lamps: Some(false),
    },
    Phase {
        name: "dn_day",
        at: 0.25,
        top: "0.2 0.5 1",
        bottom: "0.8 1 1",
        dusk: "0",
        sun: "1 1 0.9",
        stars: "0",
        fog: "200 215 230",
        shadow_pitch: 90.0,
        lamps: None,
    },
    Phase {
        name: "dn_dusk",
        at: 0.5,
        top: "0.25 0.2 0.45",
        bottom: "0.95 0.45 0.25",
        dusk: "1",
        sun: "1 0.45 0.2",
        stars: "1",
        fog: "170 110 90",
        shadow_pitch: 10.0,
        lamps: Some(true),
    },
    Phase {
        name: "dn_night",
        at: 0.75,
        top: "0.01 0.02 0.06",
        bottom: "0.03 0.05 0.1",
        dusk: "0",
        sun: "0 0 0",
        stars: "3",
        fog: "20 25 40",
        shadow_pitch: 90.0,
        lamps: None,
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct DayNightCycle {
    pub created: Vec<Id>,
    pub sky: String,
    pub fog: String,
    pub shadow: String,
    pub painted_sky: bool,
}

fn out(output: &str, target: &str, input: &str, param: &str, delay: f64) -> Connection {
    Connection {
        output: output.to_owned(),
        target: target.to_owned(),
        input: input.to_owned(),
        param: param.to_owned(),
        delay: delay as f32,
        times: -1,
        ..Connection::default()
    }
}

fn fmt_seconds(x: f64) -> String {
    let r = (x * 100.0).round() / 100.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r}") }
}

impl Document {
    fn first_of_class(&self, class: &str) -> Option<Id> {
        let mut ids: Vec<Id> = self
            .scene()
            .entities()
            .iter()
            .filter(|(_, n)| n.entity.classname.eq_ignore_ascii_case(class))
            .map(|(id, _)| *id)
            .collect();
        ids.sort_unstable();
        ids.first().copied()
    }

    fn named_or_new(
        &mut self,
        class: &str,
        name: &str,
        origin: DVec3,
        keys: &[(&str, &str)],
        created: &mut Vec<Id>,
    ) -> EditResult<String> {
        if let Some(id) = self.first_of_class(class) {
            let existing = self.scene().entity(id).and_then(|n| n.entity.get("targetname")).map(str::to_owned);
            return match existing.filter(|n| !n.trim().is_empty()) {
                Some(n) => Ok(n),
                None => {
                    self.set_entity_key(&[id], "targetname", name)?;
                    Ok(name.to_owned())
                }
            };
        }
        let mut kv: Vec<(String, String)> = keys.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
        kv.push(("targetname".to_owned(), name.to_owned()));
        created.push(self.create_point_entity(class, origin, &kv)?);
        Ok(name.to_owned())
    }

    pub fn create_day_night_cycle(&mut self, origin: DVec3, cycle_seconds: f64) -> EditResult<DayNightCycle> {
        if !origin.is_finite() {
            return Err(EditError::Invalid("origin is not finite".to_owned()));
        }
        let cycle = if cycle_seconds.is_finite() {
            cycle_seconds.clamp(MIN_CYCLE_SECONDS, MAX_CYCLE_SECONDS)
        } else {
            DEFAULT_CYCLE_SECONDS
        };
        self.transaction("Create day and night cycle", |doc| {
            let mut created = Vec::new();
            let at = |i: f64| origin + DVec3::new(i * 32.0, 0.0, 0.0);
            let sky = doc.named_or_new(
                "env_skypaint",
                "dn_sky",
                at(0.0),
                &[("topcolor", "0.2 0.5 1"), ("bottomcolor", "0.8 1 1"), ("drawstars", "1"), ("duskscale", "0.5")],
                &mut created,
            )?;
            let fog = doc.named_or_new(
                "env_fog_controller",
                "dn_fog",
                at(1.0),
                &[("fogenable", "1"), ("fogstart", "1024"), ("fogend", "8192"), ("fogcolor", "200 215 230")],
                &mut created,
            )?;
            let shadow = doc.named_or_new(
                "shadow_control",
                "dn_shadow",
                at(2.0),
                &[("angles", "80 30 0"), ("color", "128 128 128"), ("distance", "75")],
                &mut created,
            )?;
            for (i, p) in PHASES.iter().enumerate() {
                let relay = doc.create_point_entity(
                    "logic_relay",
                    at(3.0 + i as f64),
                    &[("targetname".to_owned(), p.name.to_owned())],
                )?;
                created.push(relay);
                let mut list = vec![
                    out("OnTrigger", &sky, "SetTopColor", p.top, 0.0),
                    out("OnTrigger", &sky, "SetBottomColor", p.bottom, 0.0),
                    out("OnTrigger", &sky, "SetDuskIntensity", p.dusk, 0.0),
                    out("OnTrigger", &sky, "SetSunColor", p.sun, 0.0),
                    out("OnTrigger", &sky, "SetStarScale", p.stars, 0.0),
                    out("OnTrigger", &fog, "SetColor", p.fog, 0.0),
                    out("OnTrigger", &shadow, "SetAngles", &format!("{} 30 0", p.shadow_pitch), 0.0),
                ];
                if let Some(on) = p.lamps {
                    list.push(out("OnTrigger", LAMP_NAME, if on { "TurnOn" } else { "TurnOff" }, "", 0.0));
                }
                doc.set_connections(relay, list)?;
            }
            let timer = doc.create_point_entity(
                "logic_timer",
                at(7.0),
                &[
                    ("targetname".to_owned(), "dn_timer".to_owned()),
                    ("RefireTime".to_owned(), fmt_seconds(cycle)),
                    ("StartDisabled".to_owned(), "0".to_owned()),
                ],
            )?;
            created.push(timer);
            let starts: Vec<Connection> =
                PHASES.iter().map(|p| out("OnTimer", p.name, "Trigger", "", p.at * cycle)).collect();
            doc.set_connections(timer, starts)?;
            let auto = doc.create_point_entity("logic_auto", at(8.0), &[("spawnflags".to_owned(), "1".to_owned())])?;
            created.push(auto);
            let first: Vec<Connection> =
                PHASES.iter().map(|p| out("OnMapSpawn", p.name, "Trigger", "", p.at * cycle)).collect();
            doc.set_connections(auto, first)?;
            let painted = doc.scene().world.get("skyname").is_some_and(|s| s.trim().eq_ignore_ascii_case("painted"));
            Ok(DayNightCycle { created, sky, fog, shadow, painted_sky: painted })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle_wires_four_phases_from_a_timer_and_reuses_existing_entities() {
        let mut d = Document::from_map(
            hp_vmf::parse(
                r#"world { "id" "1" "classname" "worldspawn" "skyname" "painted" }
                entity { "id" "5" "classname" "env_fog_controller" "origin" "0 0 0" }"#,
            )
            .unwrap(),
        );
        let made = d.create_day_night_cycle(DVec3::new(0.0, 0.0, 128.0), 600.0).unwrap();
        assert_eq!(made.fog, "dn_fog");
        assert_eq!(d.scene().entity(5).unwrap().entity.get("targetname"), Some("dn_fog"), "the map's fog is reused");
        assert!(made.painted_sky);
        assert_eq!(made.created.len(), 2 + 4 + 2, "sky, shadow, 4 relays, timer, logic_auto");
        let timer = d.entities_named("dn_timer")[0];
        let t = &d.scene().entity(timer).unwrap().entity;
        assert_eq!(t.get("RefireTime"), Some("600"));
        assert_eq!(t.connections.len(), 4);
        assert!(t.connections.iter().any(|c| c.target == "dn_night" && (c.delay - 450.0).abs() < 1e-3));
        let dusk = d.entities_named("dn_dusk")[0];
        let c = &d.scene().entity(dusk).unwrap().entity.connections;
        assert!(c.iter().any(|c| c.target == LAMP_NAME && c.input == "TurnOn"));
        assert!(c.iter().any(|c| c.target == "dn_sky" && c.input == "SetTopColor"));
        assert!(d.undo());
        assert!(d.entities_named("dn_timer").is_empty(), "one undo step removes it all");
    }

    #[test]
    fn the_cycle_length_is_kept_sane() {
        let mut d = Document::from_map(hp_vmf::parse(r#"world { "id" "1" "classname" "worldspawn" }"#).unwrap());
        let made = d.create_day_night_cycle(DVec3::ZERO, 1.0).unwrap();
        assert!(!made.painted_sky);
        let timer = d.entities_named("dn_timer")[0];
        assert_eq!(d.scene().entity(timer).unwrap().entity.get("RefireTime"), Some("60"));
        assert!(d.create_day_night_cycle(DVec3::NAN, 600.0).is_err());
    }
}
