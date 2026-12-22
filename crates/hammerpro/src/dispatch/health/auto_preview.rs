use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use hp_app::AppState;
use hp_app::runtime::AutoPreview;

use crate::bspc_optimize::{OCCLUDER_MAX, PreviewInputs, fade_patterns, preview_auto};

pub(crate) struct Job {
    rx: Receiver<AutoPreview>,
}

fn choice(state: &AppState, flag: &str) -> Option<String> {
    state
        .settings
        .compile
        .bsp_flag_choices
        .iter()
        .find(|(k, c)| k.eq_ignore_ascii_case(flag) && c.on)
        .map(|(_, c)| c.value.trim().to_owned())
}

pub(crate) fn compute(
    map: &hp_vmf::Map,
    fs: Option<&hp_fs::GameFs>,
    occluder_max: usize,
    skip: &str,
) -> Vec<hp_app::runtime::AutoItem> {
    use hp_bspc::MaterialSource;
    use hp_bspc::props::ModelSource;
    let models = fs.map(|fs| crate::bspc_cli::GameModels { fs, allow_dynamic: true });
    let materials = fs.map(|fs| crate::bspc_cli::GameMaterials { fs: fs.clone(), opts: Default::default() });
    let bounds = |p: &str| models.as_ref().and_then(|m| m.bounds(p));
    let facts = |m: &str| match &materials {
        Some(g) => g.facts(m),
        None => hp_bspc::materials::facts_by_name(m),
    };
    let cache = std::cell::RefCell::new(HashMap::<String, Option<String>>::new());
    let mats = |e: &hp_vmf::Entity| -> Option<String> {
        let Some(fs) = fs else { return Some(String::new()) };
        let id = format!(
            "{}|{}|{}",
            e.get("model").unwrap_or(""),
            e.get("skin").unwrap_or("0").trim(),
            e.get("body").unwrap_or("0").trim()
        );
        cache
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| {
                hp_ui_mapping::propper::combine::prop_materials(fs, e)
                    .ok()
                    .filter(|(m, tris)| !m.is_empty() && *tris > 0)
                    .map(|(m, _)| m.into_iter().collect::<Vec<_>>().join(","))
            })
            .clone()
    };
    let input = PreviewInputs {
        bounds: &bounds,
        facts: &facts,
        materials: &mats,
        occluder_max,
        fade_skip: fade_patterns(skip),
    };
    preview_auto(map, &input)
}

impl Job {
    pub(crate) fn start(state: &mut AppState) -> Option<Job> {
        let map = state.doc.to_map();
        let fs = state.assets.fs().cloned();
        let revision = state.doc.revision();
        let occluder_max = choice(state, "-occludermax").and_then(|v| v.parse::<usize>().ok()).unwrap_or(OCCLUDER_MAX);
        let skip = choice(state, "-autofadeskip").unwrap_or_default();
        let (tx, rx) = channel();
        let spawned = std::thread::Builder::new()
            .name("hp-auto-preview".to_owned())
            .stack_size(super::optimize::STACK)
            .spawn(move || {
                let items = hp_editor::background::run(|| compute(&map, fs.as_ref(), occluder_max, &skip));
                let _ = tx.send(AutoPreview { revision, items });
            })
            .is_ok();
        state.runtime.optimize.auto_running = spawned;
        spawned.then_some(Job { rx })
    }

    pub(crate) fn poll(&self, state: &mut AppState) -> bool {
        match self.rx.try_recv() {
            Ok(preview) => {
                let rt = &mut state.runtime.optimize;
                rt.auto = Some(Arc::new(preview));
                rt.auto_running = false;
                rt.auto_show = true;
                rt.version = rt.version.wrapping_add(1);
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                state.runtime.optimize.auto_running = false;
                true
            }
        }
    }
}
