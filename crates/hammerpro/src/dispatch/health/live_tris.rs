use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, TryRecvError};
use hp_app::AppState;
use hp_editor::limits::world::BspWorld;

const SETTLE: Duration = Duration::from_millis(350);

#[derive(Default)]
pub(crate) struct LiveTriangles {
    job: Option<(u64, Receiver<Option<BspWorld>>)>,
    built: Option<u64>,
    changed: Option<(u64, Instant)>,
}

pub(crate) fn build_world(map: &hp_vmf::Map, fs: Option<&hp_fs::GameFs>) -> Option<BspWorld> {
    let opts = hp_bspc::CompileOptions {
        vis: hp_bspc::VisLevel::Off,
        relaxed_limits: true,
        lean_planes: true,
        preview: true,
        ..Default::default()
    };
    let mut log = |_: &str| {};
    let out = match fs {
        Some(fs) => {
            let materials = crate::bspc_cli::GameMaterials { fs: fs.clone(), opts: Default::default() };
            let models = crate::bspc_cli::GameModels { fs, allow_dynamic: true };
            hp_bspc::compile(map, &materials, &models, &opts, &mut log)
        }
        None => hp_bspc::compile(map, &super::optimize::ByName, &hp_bspc::props::NoModels, &opts, &mut log),
    }
    .ok()?;
    let bsp = hp_bsp::Bsp::from_vec(out.bsp).ok()?;
    let leaf_version = bsp.lump_info(hp_bsp::lump::LEAFS).ok()?.version;
    super::portals::world_of(&bsp, leaf_version)
}

impl LiveTriangles {
    pub(crate) fn tick(&mut self, state: &mut AppState) -> bool {
        let wanted = state.settings.render.compiled_triangles && state.settings.render.live_triangles;
        if !wanted {
            self.job = None;
            self.built = None;
            self.changed = None;
            if state.runtime.health.live_world.take().is_some() {
                state.runtime.health.live_serial = state.runtime.health.live_serial.wrapping_add(1);
            }
            return false;
        }
        if let Some((revision, rx)) = &self.job {
            match rx.try_recv() {
                Ok(world) => {
                    self.built = Some(*revision);
                    let rt = &mut state.runtime.health;
                    rt.live_world = world.map(Arc::new);
                    rt.live_serial = rt.live_serial.wrapping_add(1);
                    self.job = None;
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => self.job = None,
            }
        }
        let revision = state.doc.scene_revision();
        if self.built == Some(revision) {
            return false;
        }
        let now = Instant::now();
        match self.changed {
            Some((r, _)) if r == revision => {}
            _ => self.changed = Some((revision, now)),
        }
        let settled = self.changed.is_some_and(|(_, at)| now.duration_since(at) >= SETTLE) || self.built.is_none();
        if !settled || state.doc.in_transaction() {
            return true;
        }
        let map = state.doc.to_map();
        let fs = state.assets.fs().cloned();
        let (tx, rx) = crossbeam_channel::bounded(1);
        let spawned = std::thread::Builder::new()
            .name("hp-live-triangles".to_owned())
            .stack_size(super::optimize::STACK)
            .spawn(move || {
                let world = hp_editor::background::run(|| build_world(&map, fs.as_ref()));
                let _ = tx.send(world);
            })
            .is_ok();
        if spawned {
            self.job = Some((revision, rx));
        } else {
            self.built = Some(revision);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_box_room_gives_the_triangles_the_compiler_makes() {
        let mut state = hp_app::testing::test_state();
        state.settings.render.compiled_triangles = true;
        let mut live = super::LiveTriangles::default();
        let mut waited = 0;
        while live.tick(&mut state) && waited < 400 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            waited += 1;
        }
        let world = state.runtime.health.live_world.clone().expect("the live triangles are built without a compile");
        assert!(!world.faces.is_empty(), "the faces of the test map are built");
    }
}
