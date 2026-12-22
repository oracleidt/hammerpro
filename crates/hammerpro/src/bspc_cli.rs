use std::path::{Path, PathBuf};

use hp_bspc::materials::{MaterialFacts, MaterialOptions, facts_by_name, facts_from_vmt_with};

pub const BSPC_ARG: &str = "--bspc";

pub const RAD_ARG: &str = "--rad";
pub const CUBEMAPS_ARG: &str = hp_compile::CUBEMAPS_ARG;

pub(crate) struct GameMaterials {
    pub(crate) fs: hp_fs::GameFs,
    pub(crate) opts: MaterialOptions,
}

impl hp_bspc::MaterialSource for GameMaterials {
    fn facts(&self, name: &str) -> MaterialFacts {
        let Some(mat) = self.fs.material(name) else {
            let mut f = facts_by_name(name);
            f.found = false;
            f.has_surfaceprop = true;
            let mounted = !self.fs.sources().is_empty();
            if mounted && f.surf == 0 && f.contents == hp_bspc::materials::contents::SOLID {
                f.surf = if self.opts.light_if_missing { 0 } else { hp_bspc::materials::surf::NOLIGHT };
                f.width = 0;
                f.height = 0;
                f.reflectivity = [0.0; 3];
            }
            return f;
        };
        let mat = mat.resolve_fallbacks(hp_vmt::DEFAULT_DX_LEVEL, false);
        let base = mat.base_texture();
        let texture = base
            .clone()
            .or_else(|| ["$envmapmask", "$bumpmap", "$dudvmap", "$normalmap"].iter().find_map(|k| mat.texture(k)));
        let info = texture.as_deref().and_then(|t| self.fs.texture_info(t));
        const ERROR_SIZE: (i32, i32) = (128, 128);
        let tool = mat.get("%tooltexture").map(str::trim).filter(|t| !t.is_empty());
        let size = match tool {
            Some(t) => Some(self.fs.texture_info(t).map_or(ERROR_SIZE, |i| (i.width as i32, i.height as i32))),
            None => match &info {
                Some(i) => Some((i.width as i32, i.height as i32)),
                None => texture.is_some().then_some(ERROR_SIZE),
            },
        };
        let base_info = if base.is_some() { info.as_ref() } else { None };
        let base_missing = base.is_some() && base_info.is_none();
        let explicit = mat.get("$reflectivity").and_then(|v| {
            let n: Vec<f32> = v
                .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
                .filter_map(|x| x.parse().ok())
                .collect();
            (n.len() == 3).then(|| [n[0], n[1], n[2]])
        });
        let reflectivity = explicit
            .or_else(|| base_info.map(|i| i.reflectivity))
            .or_else(|| base_missing.then_some([0.0; 3]))
            .filter(|r| r.iter().all(|v| v.is_finite()))
            .or(Some([0.2; 3]));
        let key = |k: &str| mat.get(k).map(str::to_owned);
        let mut f = facts_from_vmt_with(&mat.shader, &key, size, reflectivity, &self.opts);
        let by_name = facts_by_name(name);
        if by_name.surf != 0 && f.surf == 0 && f.contents == hp_bspc::materials::contents::SOLID {
            f.contents = by_name.contents;
            f.raw_contents = by_name.raw_contents;
            f.surf = by_name.surf;
        }
        f
    }

    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        self.fs.read(path).or_else(|| loose_file(&self.fs, path))
    }
}

fn loose_file(fs: &hp_fs::GameFs, path: &str) -> Option<Vec<u8>> {
    let rel = Path::new(path.trim_start_matches(['/', '\\']));
    if rel.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return None;
    }
    let sources = fs.sources();
    let dirs = [hp_fs::SourceOrigin::Extra, hp_fs::SourceOrigin::GameLoose]
        .iter()
        .flat_map(|o| sources.iter().filter(move |s| s.origin == *o).map(|s| s.path.clone()))
        .chain(fs.game_dir().map(Path::to_path_buf));
    dirs.filter(|d| d.is_dir()).find_map(|d| std::fs::read(d.join(rel)).ok())
}

pub(crate) struct GameModels<'a> {
    pub(crate) fs: &'a hp_fs::GameFs,
    pub(crate) allow_dynamic: bool,
}

impl hp_bspc::props::ModelSource for GameModels<'_> {
    fn bounds(&self, path: &str) -> Option<(glam::DVec3, glam::DVec3)> {
        let bytes = self.fs.read(path)?;
        let info = hp_mdl::read_header(&bytes).ok()?;
        let (lo, hi) = info.bounds();
        let lo = glam::DVec3::new(f64::from(lo[0]), f64::from(lo[1]), f64::from(lo[2]));
        let hi = glam::DVec3::new(f64::from(hi[0]), f64::from(hi[1]), f64::from(hi[2]));
        (lo.cmplt(hi).all()).then_some((lo, hi))
    }

    fn loads(&self, path: &str) -> Option<bool> {
        (!self.fs.sources().is_empty()).then(|| model_header(self.fs, path).is_some())
    }

    fn is_static_prop(&self, path: &str) -> Option<bool> {
        Some(model_header(self.fs, path).is_some_and(|h| h.is_static_prop()))
    }

    fn static_prop_error(&self, path: &str) -> Option<String> {
        let h = model_header(self.fs, path)?;
        hp_bspc::props::static_prop_error(path, "prop_static", h.is_static_prop(), &h.keyvalues, self.allow_dynamic)
    }

    fn hull_center(&self, path: &str) -> Option<glam::DVec3> {
        model_header(self.fs, path).map(|h| hull_center(&h))
    }

    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        self.fs.read(path)
    }

    fn mesh_points(&self, path: &str) -> Option<Vec<Vec<glam::DVec3>>> {
        let mdl = self.fs.read(path)?;
        let vvd = self.fs.read(&hp_mdl::sibling_paths(path).0)?;
        let meshes = hp_mdl::raw_mesh_positions(&mdl, &vvd).ok()?;
        let out: Vec<Vec<glam::DVec3>> = meshes
            .into_iter()
            .filter(|m| !m.is_empty())
            .map(|m| {
                m.into_iter().map(|p| glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))).collect()
            })
            .collect();
        (!out.is_empty()).then_some(out)
    }

    fn model_check(&self, path: &str) -> Option<hp_bspc::props::ModelCheck> {
        if self.fs.sources().is_empty() {
            return None;
        }
        Some(model_check(self.fs, path))
    }
}

fn model_check(fs: &hp_fs::GameFs, path: &str) -> hp_bspc::props::ModelCheck {
    let mut c = hp_bspc::props::ModelCheck::default();
    let Some(mdl) = fs.read(path) else { return c };
    c.exists = true;
    let Ok(h) = hp_mdl::read_header(&mdl) else { return c };
    c.loads = true;
    c.skins = h.num_skin_families;
    c.bodies = body_combinations(&mdl, h.num_body_parts);
    let i32_at = |d: &[u8], o: usize| d.get(o..o + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (vvd_path, vtx_paths) = hp_mdl::sibling_paths(path);
    if let Some(vvd) = fs.read(&vvd_path) {
        c.has_vvd = true;
        c.vvd_matches = i32_at(&vvd, 8) == Some(h.checksum);
        c.vertices = i32_at(&vvd, 16).map_or(0, |v| v.max(0) as u32);
    }
    if let Some(vtx) = vtx_paths.iter().find_map(|p| fs.read(p)) {
        c.has_vtx = true;
        c.vtx_matches = i32_at(&vtx, 16) == Some(h.checksum);
    }
    if let Some(phy) = fs.read(&hp_mdl::phy_path(path)) {
        c.has_phy = true;
        c.phy_solids = i32_at(&phy, 8).map_or(0, |v| v.max(0) as u32);
        c.phy_matches = i32_at(&phy, 12) == Some(h.checksum);
    }
    c
}

fn body_combinations(mdl: &[u8], parts: u32) -> u32 {
    let i32_at = |o: usize| mdl.get(o..o + 4).map_or(0, |b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let index = i32_at(236).max(0) as usize;
    (0..parts as usize).fold(1u32, |n, k| n.saturating_mul(i32_at(index + k * 16 + 4).max(1) as u32))
}

fn model_header(fs: &hp_fs::GameFs, path: &str) -> Option<hp_mdl::MdlHeaderInfo> {
    hp_mdl::read_header(&fs.read(path)?).ok()
}

fn hull_center(h: &hp_mdl::MdlHeaderInfo) -> glam::DVec3 {
    let (lo, hi) = (h.hull_min, h.hull_max);
    glam::DVec3::new(f64::from(lo[0] + hi[0]), f64::from(lo[1] + hi[1]), f64::from(lo[2] + hi[2])) * 0.5
}

pub(crate) struct LazyModels {
    gmod: Option<PathBuf>,
    game: Option<PathBuf>,
    profile: Option<hp_fs::GameProfile>,
    mount: hp_fs::MountOptions,
    search_paths: Vec<PathBuf>,
    fs: std::sync::OnceLock<Option<hp_fs::GameFs>>,
}

impl hp_bspc::props::ModelSource for LazyModels {
    fn bounds(&self, _path: &str) -> Option<(glam::DVec3, glam::DVec3)> {
        None
    }

    fn prepare(&self) {
        let _ = self.game_fs();
    }

    fn hull_center(&self, path: &str) -> Option<glam::DVec3> {
        model_header(self.game_fs()?, path).map(|h| hull_center(&h))
    }

    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        self.game_fs()?.read(path)
    }
}

impl LazyModels {
    fn game_fs(&self) -> Option<&hp_fs::GameFs> {
        self.fs
            .get_or_init(|| {
                let root = self
                    .gmod
                    .clone()
                    .or_else(|| self.game.as_deref().and_then(gmod_root_of))
                    .or_else(hp_fs::detect_gmod_root);
                let fs = mount_content(self.profile.as_ref(), root.as_deref(), &self.mount)?.ok()?;
                let own = self.profile.as_ref().map(|p| p.game_dir.clone());
                for g in self.game.iter().filter(|g| Some(*g) != own.as_ref()).chain(&self.search_paths) {
                    say(&format!("Mounting search path: {}", g.display()));
                    let _ = fs.add_game_dir(g);
                }
                hp_fs::flush_index();
                Some(fs)
            })
            .as_ref()
    }
}

fn mount_content(
    profile: Option<&hp_fs::GameProfile>,
    root: Option<&Path>,
    options: &hp_fs::MountOptions,
) -> Option<Result<hp_fs::GameFs, hp_fs::FsError>> {
    if profile.is_none() && root.is_none() {
        return None;
    }
    say("Mounting game content...");
    let options = hp_fs::MountOptions { lookup_only: true, ..options.clone() };
    let progress = hp_fs::MountProgress::new();
    let started = std::time::Instant::now();
    let result = std::thread::scope(|scope| {
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let tracking = &progress;
        scope.spawn(move || {
            while matches!(
                wait.recv_timeout(std::time::Duration::from_secs(2)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                let status = tracking.snapshot();
                say(&format!(
                    "Game content: {:?}, {}/{} sources, {:.0} s: {}",
                    status.stage,
                    status.done,
                    status.total,
                    started.elapsed().as_secs_f64(),
                    status.current
                ));
            }
        });
        let staged = match profile {
            Some(profile) => hp_fs::GameFs::for_game_staged_with(profile, &options, &progress),
            None => hp_fs::GameFs::for_gmod_staged_with(root.unwrap_or_else(|| Path::new(".")), &options, &progress),
        };
        let result = staged.map(|(fs, rest)| {
            fs.finish_mount_with(rest, &progress);
            fs
        });
        let _ = done.send(());
        result
    });
    hp_fs::flush_index();
    match &result {
        Ok(fs) => say(&format!(
            "Game content ready: {} sources in {:.3} s",
            fs.sources().len(),
            started.elapsed().as_secs_f64()
        )),
        Err(_) => say(&format!("Game content mount failed after {:.3} s", started.elapsed().as_secs_f64())),
    }
    Some(result)
}

static LOG_FILE: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

pub(crate) fn say(line: &str) {
    println!("{line}");
    if let Ok(mut log) = LOG_FILE.lock()
        && let Some(f) = log.as_mut()
    {
        use std::io::Write as _;
        let _ = write!(f, "{}\r\n", line.replace('\n', "\r\n"));
    }
}

pub(crate) fn say_now(line: &str) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stdout(), "{line}");
    let _ = std::io::stdout().flush();
    if let Ok(mut log) = LOG_FILE.try_lock()
        && let Some(f) = log.as_mut()
    {
        let _ = write!(f, "{line}\r\n");
        let _ = f.flush();
    }
}

pub(crate) fn open_log(map: &Path) {
    let path = map.with_extension("log");
    match std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        Ok(f) => {
            if let Ok(mut log) = LOG_FILE.lock() {
                *log = Some(f);
            }
        }
        Err(e) => println!("Can't create LogFile:\"{}\" ({e})", path.display()),
    }
}

fn set_low_priority() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, IDLE_PRIORITY_CLASS, SetPriorityClass};
        let ok = unsafe { SetPriorityClass(GetCurrentProcess(), IDLE_PRIORITY_CLASS) };
        if ok == 0 {
            say("Warning: -low: the priority could not be lowered");
        }
    }
}

const UNSUPPORTED: &[&str] = &[
    "-glview",
    "-nocsg",
    "-noshare",
    "-noweld",
    "-noopt",
    "-nomergewater",
    "-snapaxial",
    "-dumpcollide",
    "-dumpstaticprop",
    "-dumpstaticprops",
    "-allowdetailcracks",
    "-notjuncsdetail",
    "-xbox",
    "-fullminidumps",
];

const UNSUPPORTED_WITH_VALUE: &[(&str, usize)] = &[("-block", 2), ("-blocks", 4), ("-mpi_pw", 1)];

const ACCEPTED: &[&str] = &["-novconfig", "-allowdebug", "-steam", "-verboseentities", "-tmpout", "-tmpin"];

#[derive(Debug, Default)]
pub(crate) struct BspcArgs {
    pub(crate) game: Option<PathBuf>,
    pub(crate) target: Option<String>,
    pub(crate) gmod: Option<PathBuf>,
    pub(crate) map: Option<PathBuf>,
    pub(crate) opts: hp_bspc::CompileOptions,
    pub(crate) only_ents: bool,
    pub(crate) only_props: bool,
    pub(crate) mount: hp_fs::MountOptions,
    pub(crate) materials: MaterialOptions,
    pub(crate) allow_dynamic: bool,
    pub(crate) low: bool,
    pub(crate) threads: Option<usize>,
    pub(crate) embed: Option<PathBuf>,
    pub(crate) keep_stale_zip: bool,
    pub(crate) clean_pak: bool,
    pub(crate) replace_materials: bool,
    pub(crate) dx_level: Option<i32>,
    pub(crate) search_paths: Vec<PathBuf>,
    pub(crate) verbose: bool,
    pub(crate) fast: bool,
    pub(crate) notes: Vec<String>,
    pub(crate) optimize: crate::bspc_optimize::OptimizeArgs,
    pub(crate) rt_auto_cubemaps: bool,
}

pub(crate) fn app_ids_arg(value: &str) -> Result<Vec<u32>, String> {
    let ids: Vec<u32> = value
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| {
            v.parse::<u32>()
                .ok()
                .filter(|id| *id > 0 && *id <= hp_fs::MAX_APP_ID)
                .ok_or_else(|| format!("\"{v}\" is not a Steam AppID (-mount_appid 240 or -mount_appid 240,440)"))
        })
        .collect::<Result<_, _>>()?;
    if ids.is_empty() {
        return Err("expected an AppID after -mount_appid".to_owned());
    }
    Ok(ids)
}

fn exe_salt() -> u64 {
    let stamp = std::env::current_exe().and_then(std::fs::metadata).ok().map(|m| {
        let mtime = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        (m.len(), mtime.map_or(0, |d| d.as_nanos() as u64))
    });
    let (size, mtime) = stamp.unwrap_or((0, 0));
    size.rotate_left(32) ^ mtime
}

pub(crate) fn parse_bspc_args(args: &[String]) -> Result<BspcArgs, String> {
    let mut a = BspcArgs {
        opts: hp_bspc::CompileOptions::default(),
        mount: hp_fs::MountOptions { mount_workshop: false, ..hp_fs::MountOptions::default() },
        ..BspcArgs::default()
    };
    let mut i = 0;
    let value = |i: usize, name: &str| args.get(i + 1).cloned().ok_or_else(|| format!("expected a value after {name}"));
    let number = |i: usize, name: &str| -> Result<f64, String> {
        let v = value(i, name)?;
        v.trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("expected a number after {name}, not \"{v}\""))
    };
    while i < args.len() {
        let arg = args[i].as_str();
        let lower = arg.to_ascii_lowercase();
        match lower.as_str() {
            "-game" | "-vproject" => {
                a.game = Some(PathBuf::from(value(i, arg)?));
                i += 1;
            }
            "-insert_search_path" => {
                a.search_paths.push(PathBuf::from(value(i, arg)?));
                i += 1;
            }
            "-target" => {
                a.target = Some(value(i, arg)?);
                i += 1;
            }
            "-gmod" => {
                a.gmod = Some(PathBuf::from(value(i, arg)?));
                i += 1;
            }
            "-threads" => {
                let n = number(i, arg)?;
                a.threads = (n >= 1.0).then_some(n as usize);
                a.opts.threads = a.threads;
                i += 1;
            }
            "-low" => a.low = true,
            "-v" | "-verbose" => a.verbose = true,
            "-leaktest" => a.opts.leak_test = true,
            "-forceskyvis" | "-skyvis" => a.opts.sky_vis = true,
            "-onlyents" => a.only_ents = true,
            "-onlyprops" => a.only_props = true,
            "-vis" => a.opts.vis = hp_bspc::VisLevel::Full,
            "-fastvis" => a.opts.vis = hp_bspc::VisLevel::Fast,
            "-fast" => a.fast = true,
            "-nodetail" => a.opts.no_detail = true,
            "-nowater" => a.opts.no_water = true,
            "-fulldetail" => a.opts.full_detail = true,
            "-nomerge" => a.opts.no_merge = true,
            "-nosubdiv" => a.opts.no_subdiv = true,
            "-notjunc" => a.opts.no_tjunc = true,
            "-noprune" => a.opts.no_prune = true,
            "-novirtualmesh" => a.opts.no_virtual_mesh = true,
            "-propdebug" => a.opts.prop_debug = true,
            "-cullverts" => a.opts.cull_verts = true,
            "-culltjunc" => a.opts.cull_tjunc = true,
            "-cullbrushes" => a.opts.cull_brushes = true,
            "-blocksize" => {
                let v = number(i, arg)?;
                match hp_bspc::compile::block_size_of(v) {
                    Some(size) => {
                        a.opts.block_size = size;
                        a.notes.push(if size == 0 {
                            "blocksize = 0 (no blocks)".to_owned()
                        } else {
                            format!("blocksize = {size}")
                        });
                    }
                    None => a.notes.push(format!(
                        "Ignoring invalid value {v:.6} for -blocksize, must be 0 (no blocks) or in range of [{}-{}]",
                        hp_bspc::compile::MIN_BLOCK_SIZE,
                        hp_bspc::compile::MAX_BLOCK_SIZE
                    )),
                }
                i += 1;
            }
            "-nosort" => a.opts.vis_sort = false,
            "-micro" => {
                a.opts.micro_volume = number(i, arg)?;
                a.notes.push(format!("microvolume = {:.6}", a.opts.micro_volume));
                i += 1;
            }
            "-luxelscale" => {
                a.opts.luxel_scale = number(i, arg)?;
                i += 1;
            }
            "-minluxelscale" => {
                a.opts.min_luxel_scale = number(i, arg)?.max(1.0);
                i += 1;
            }
            "-defaultluxelsize" => {
                let v = number(i, arg)?;
                if v >= 1.0 {
                    a.opts.default_luxel_size = v;
                } else {
                    a.notes.push(format!("Invalid value {v:.6} for -defaultluxelsize"));
                }
                i += 1;
            }
            "-maxlightmapdim" => {
                let v = number(i, arg)?;
                if (1.0..=hp_bspc::compile::MAX_LIGHTMAP_DIM_LIMIT).contains(&v) {
                    a.opts.max_lightmap_dim = v.floor();
                } else {
                    a.notes.push(format!(
                        "Ignoring invalid value {v:.6} for -maxlightmapdim, must be in range of [1-{}]",
                        hp_bspc::compile::MAX_LIGHTMAP_DIM_LIMIT
                    ));
                }
                i += 1;
            }
            "-bumpall" => a.materials.bump_all = true,
            "-lightifmissing" => a.materials.light_if_missing = true,
            "-nodrawtriggers" => a.materials.nodraw_triggers = true,
            "-allowdynamicpropsasstatic" => a.allow_dynamic = true,
            "-replacematerials" => a.replace_materials = true,
            "-keepstalezip" => a.keep_stale_zip = true,
            "-cleanpak" => a.clean_pak = true,
            "-autolightmapscale" => a.opts.auto_lightmap_scale = true,
            "-autocubemaps" => a.opts.auto_cubemaps = true,
            "-parallaxcubemaps" => a.opts.parallax_cubemaps = true,
            "-parallaxdepth" => {
                a.opts.parallax_cubemaps = true;
                a.opts.parallax_depth = true;
            }
            "-rtautocubemaps" => {
                a.opts.auto_cubemaps = true;
                a.rt_auto_cubemaps = true;
            }
            "-dxlevel" => {
                a.dx_level = Some(number(i, arg)? as i32);
                i += 1;
            }
            "-embed" => {
                a.embed = Some(PathBuf::from(value(i, arg)?));
                i += 1;
            }
            "-mergestaticprops" => a.optimize.merge_props = true,
            "-autohints" => a.optimize.hints = true,
            "-autofade" => a.optimize.fade = true,
            "-autofadeskip" => {
                a.optimize.fade_skip.extend(crate::bspc_optimize::fade_patterns(&value(i, arg)?));
                i += 1;
            }
            "-autooccluders" => a.optimize.occluders = true,
            "-terrainoccluders" => a.optimize.terrain_occluders = true,
            "-occludermax" => {
                a.optimize.occluder_max =
                    Some((number(i, arg)? as usize).clamp(1, crate::bspc_optimize::OCCLUDER_LIMIT));
                i += 1;
            }
            "-mergenolod" => a.optimize.merge_no_lod = true,
            "-mergemax" => {
                a.optimize.merge_max =
                    Some((number(i, arg)? as usize).clamp(1, crate::bspc_optimize::MERGE_MODELS_LIMIT));
                i += 1;
            }
            "-modelcompiler" => {
                a.optimize.model_compiler = Some(PathBuf::from(value(i, arg)?));
                i += 1;
            }
            "-modelcompilerargs" => {
                a.optimize.model_compiler_args = value(i, arg)?;
                i += 1;
            }
            "-radius_override" => {
                a.opts.radius_override = Some(number(i, arg)?);
                i += 1;
            }
            "-viscache" => {
                a.opts.vis_cache =
                    Some(hp_bspc::vis::VisCache { dir: PathBuf::from(value(i, arg)?), salt: exe_salt() });
                i += 1;
            }
            "-trace" => {
                let c1 = number(i, arg)?;
                let c2 = number(i + 1, arg)?;
                a.opts.vis_trace = Some((c1.max(0.0) as u32, c2.max(0.0) as u32));
                i += 2;
            }
            "-noaddons" => a.mount.mount_addons = false,
            "-nowsaddons" => {
                a.mount.mount_addons = false;
                a.mount.mount_workshop = false;
            }
            "-wsaddons" => a.mount.mount_workshop = true,
            "-serveraddons" => a.mount.mount_downloads = true,
            "-mount_appid" => {
                a.mount.app_ids.extend(app_ids_arg(&value(i, arg)?)?);
                i += 1;
            }
            _ if ACCEPTED.contains(&lower.as_str()) => {}
            _ if UNSUPPORTED.contains(&lower.as_str())
                || UNSUPPORTED_WITH_VALUE.iter().any(|(n, _)| *n == lower)
                || lower.starts_with("-mpi") =>
            {
                let skip = UNSUPPORTED_WITH_VALUE.iter().find(|(n, _)| *n == lower).map_or(0, |(_, k)| *k);
                a.notes.push(format!("Warning: {arg} is not supported by the Hammer Pro compiler (ignored)"));
                i += skip;
            }
            _ if arg.starts_with('-') => a.notes.push(format!("Warning: VBSP: Unknown option \"{arg}\" (ignored)")),
            _ => a.map = Some(PathBuf::from(arg)),
        }
        i += 1;
    }
    if a.fast && a.opts.vis == hp_bspc::VisLevel::Full {
        a.opts.vis = hp_bspc::VisLevel::Fast;
    }
    Ok(a)
}

pub(crate) const RT_CUBEMAP_GAP: f64 = 256.0;

pub(crate) fn rt_place_cubemaps(map: &mut hp_vmf::Map, fs: &hp_fs::GameFs) -> String {
    let existing: Vec<glam::DVec3> = map
        .entities
        .iter()
        .filter(|e| e.classname.eq_ignore_ascii_case("env_cubemap"))
        .map(|e| {
            let v: Vec<f64> =
                e.get("origin").unwrap_or("").split_ascii_whitespace().filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 { glam::DVec3::new(v[0], v[1], v[2]) } else { glam::DVec3::splat(f64::NAN) }
        })
        .collect();
    let doc = hp_editor::Document::from_map(map.clone());
    let fs = Some(fs);
    let class = |m: &str| crate::dispatch::health::cubemaps::material_class(fs, m);
    let strength = |m: &str| crate::dispatch::health::cubemaps::material_strength(fs, m);
    let k = hp_editor::optimize::cubemaps::CubemapKnowledge { material: &class, strength: &strength };
    let report = hp_editor::optimize::cubemaps::analyze(&doc, &k, None);
    let idx = hp_editor::optimize::SolidIndex::new(&doc, true);
    let dirs =
        [glam::DVec3::X, glam::DVec3::NEG_X, glam::DVec3::Y, glam::DVec3::NEG_Y, glam::DVec3::Z, glam::DVec3::NEG_Z];
    let enclosed =
        |p: glam::DVec3| idx.contains(p).is_none() && dirs.iter().all(|d| idx.ray_hit(p, *d, 65536.0).is_some());
    let uncovered = |s: &hp_editor::optimize::cubemaps::Suggestion| {
        existing.is_empty()
            || (s.room.and_then(|r| report.rooms.get(r)).is_none_or(|r| r.probes.is_empty())
                && existing.iter().all(|e| !e.is_finite() || e.distance(s.origin) >= RT_CUBEMAP_GAP))
    };
    let room = hp_bspc::cubemap::MAX_SAMPLES.saturating_sub(existing.len());
    let new: Vec<_> = report
        .suggestions
        .iter()
        .filter(|s| s.is_new() && s.origin.is_finite() && enclosed(s.origin) && uncovered(s))
        .take(room)
        .collect();
    if new.is_empty() {
        if !existing.is_empty() {
            return format!(
                "Ray tracing automatic cubemaps: the map already has {} env_cubemap covering its reflective rooms, kept (automatic cubemap sizing on)",
                existing.len()
            );
        }
        return format!(
            "Ray tracing automatic cubemaps: no env_cubemap placed ({} reflective faces need none)",
            report.reflective
        );
    }
    let first = map.entities.iter().map(|e| e.id).chain([map.world.id]).max().unwrap_or(0) + 1;
    let rooms = new.iter().filter_map(|s| s.room).collect::<std::collections::BTreeSet<_>>().len();
    for (id, sug) in (first..).zip(&new) {
        let o = sug.origin.round();
        let mut e = hp_vmf::Entity { id, classname: "env_cubemap".to_owned(), ..Default::default() };
        e.set("origin", format!("{} {} {}", o.x, o.y, o.z));
        e.set("cubemapsize", sug.size.clamp(0, 12).to_string());
        let sides = sug.sides.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
        if !sides.is_empty() {
            e.set("sides", sides);
        }
        map.entities.push(e);
    }
    if !existing.is_empty() {
        return format!(
            "Ray tracing automatic cubemaps: the map has {} env_cubemap, kept; placed {} more in {} reflective rooms and facades none of them covers (sizes from the cubemap analysis, the VMF on disk is not changed)",
            existing.len(),
            new.len(),
            rooms.max(1)
        );
    }
    format!(
        "Ray tracing automatic cubemaps: placed {} env_cubemap in {} rooms with {} reflective faces (the map has none; sizes from the cubemap analysis, the VMF on disk is not changed; ray traced reflections or buildcubemaps in game render them)",
        new.len(),
        rooms.max(1),
        report.reflective
    )
}

pub(crate) fn material_substitutions(game: Option<&Path>, map_name: &str) -> Option<Vec<(String, String)>> {
    let path = game?.join("cfg").join("materialsub.cfg");
    say("Loading Replacement Keys");
    let Some(text) = std::fs::read(&path).ok().map(|b| String::from_utf8_lossy(&b).into_owned()) else {
        say(&format!("File path: {}Failed to load KeyValues file!", path.display()));
        return None;
    };
    let kv = hp_kv::parse(&text).ok()?;
    let root = kv.child("MaterialReplacements").unwrap_or(&kv);
    let norm = |s: &str| s.trim().replace('\\', "/").to_ascii_lowercase();
    let mut out = Vec::new();
    for block in [root.child("AllMaps"), root.child(map_name)].into_iter().flatten() {
        out.extend(block.props.iter().map(|(k, v)| (norm(k), v.trim().to_owned())));
    }
    Some(out)
}

pub(crate) fn replace_materials(map: &mut hp_vmf::Map, subs: &[(String, String)]) -> usize {
    let find = |name: &str| {
        let key = name.trim().replace('\\', "/").to_ascii_lowercase();
        subs.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())
    };
    let mut n = 0;
    for e in std::iter::once(&mut map.world).chain(map.entities.iter_mut()) {
        for s in e.solids.iter_mut().flat_map(|s| s.sides.iter_mut()) {
            if let Some(new) = find(&s.material) {
                s.material = new;
                n += 1;
            }
        }
        let overlay = e.classname.eq_ignore_ascii_case("info_overlay")
            || e.classname.eq_ignore_ascii_case("info_overlay_transition");
        if overlay && let Some(new) = e.get("material").and_then(find) {
            e.set("material", new);
            n += 1;
        }
    }
    n
}

pub(crate) fn apply_dx_level(map: &mut hp_vmf::Map, level: i32) -> usize {
    let before = map.entities.len();
    map.entities.retain(|e| {
        let read = |k: &str| e.get(k).map_or(0, c_atoi);
        let (min, max) = (read("mindxlevel"), read("maxdxlevel"));
        if min == 0 && max == 0 {
            return true;
        }
        let min = if min == 0 { level } else { min };
        let max = if max == 0 { level } else { max };
        level == 0 || (min..=max).contains(&level)
    });
    before - map.entities.len()
}

fn c_atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let end = t
        .char_indices()
        .find(|&(k, c)| !(c.is_ascii_digit() || (k == 0 && (c == '-' || c == '+'))))
        .map_or(t.len(), |(k, _)| k);
    t[..end].parse().unwrap_or(0)
}

fn folder_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(dir) {
                out.push((rel.to_string_lossy().replace('\\', "/"), p));
            }
        }
    }
    out.sort();
    out
}

fn pack_extra(bsp: Vec<u8>, embed: &[(String, PathBuf)], stale: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let file = hp_bsp::Bsp::from_vec(bsp).map_err(|e| e.to_string())?;
    let mut writer = file.pakfile().and_then(|p| p.to_writer()).map_err(|e| e.to_string())?;
    let mut kept = 0usize;
    if let Some(old) = stale.and_then(|b| hp_bsp::Bsp::from_vec(b.to_vec()).ok()) {
        let pak = old.pakfile().map_err(|e| e.to_string())?;
        for entry in pak.entries() {
            if !writer.contains(&entry.key) {
                let data = pak.read(entry).map_err(|e| e.to_string())?.into_owned();
                writer.add(&entry.key, data).map_err(|e| e.to_string())?;
                kept += 1;
            }
        }
    }
    for (inner, path) in embed {
        writer.add_file(inner, path.clone()).map_err(|e| format!("{inner}: {e}"))?;
    }
    if kept > 0 {
        say(&format!("{kept} files kept from the previous pakfile (-keepstalezip)"));
    }
    if !embed.is_empty() {
        say(&format!("{} files embedded (-embed)", embed.len()));
    }
    let zip = writer.finish(hp_bsp::PakOptions::default()).map_err(|e| e.to_string())?;
    let mut edit = file.edit();
    edit.set_pakfile(zip).map_err(|e| e.to_string())?;
    edit.to_vec().map_err(|e| e.to_string())
}

pub fn run(args: &[String]) -> i32 {
    let a = match parse_bspc_args(args) {
        Ok(a) => a,
        Err(e) => {
            println!("Error: {e}");
            return 1;
        }
    };
    if let Some(map) = &a.map {
        open_log(&map.with_extension(""));
    }
    say(&format!("Hammer Pro map compiler (hp-bspc {})", env!("CARGO_PKG_VERSION")));
    say(&format!("Command line: {}", args.join(" ")));
    for n in &a.notes {
        say(n);
    }
    if a.verbose {
        say("verbose = true");
        say(&format!("{:#?}", a.opts));
    }
    if a.low {
        set_low_priority();
    }
    let Some(map) = a.map.clone() else {
        say("Error: no map given (hammerpro --bspc [-game dir] [-leaktest] <map.vmf>)");
        return 1;
    };
    if a.embed.is_some() && (a.only_ents || a.only_props) {
        say("Error: -embed only makes sense alongside full BSP compiles.");
        return 1;
    }
    match a.threads {
        Some(n) => match rayon::ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => {
                say(&format!("{n} threads"));
                pool.install(|| run_compile(&a, &map))
            }
            Err(e) => {
                say(&format!("Warning: -threads {n}: {e}"));
                run_compile(&a, &map)
            }
        },
        None => run_compile(&a, &map),
    }
}

fn run_compile(a: &BspcArgs, map: &Path) -> i32 {
    let mut opts = a.opts.clone();
    let vmf = if map.extension().is_some_and(|e| e.eq_ignore_ascii_case("vmf")) {
        map.to_path_buf()
    } else {
        map.with_extension("vmf")
    };
    let vmf = std::path::absolute(&vmf).unwrap_or(vmf);
    let text = match std::fs::read_to_string(&vmf) {
        Ok(t) => t,
        Err(e) => {
            say(&format!("Error: cannot read {}: {e}", vmf.display()));
            return 1;
        }
    };
    let mut parsed = match hp_vmf::parse(&text) {
        Ok(m) => m,
        Err(e) => {
            say(&format!("Error: {}: {e}", vmf.display()));
            return 1;
        }
    };
    say(&format!("Loading {}", vmf.display()));
    opts.map_name = vmf.file_stem().map(|s| s.to_string_lossy().into_owned());
    let cli = match crate::bspc_game::resolve(a.target.as_deref(), a.game.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            say(&format!("Error: {e}"));
            return 1;
        }
    };
    opts.format = cli.format;
    if a.target.is_some() || cli.profile.is_some() {
        say(&cli.describe());
    }
    let root = a.gmod.clone().or_else(|| a.game.as_deref().and_then(gmod_root_of)).or_else(hp_fs::detect_gmod_root);
    let mounted = mount_content(cli.profile.as_ref(), root.as_deref(), &a.mount);
    let fs = match mounted {
        Some(Ok(fs)) => fs,
        Some(Err(e)) => {
            say(&format!("Warning: cannot mount the game ({e}): materials are guessed from their names"));
            hp_fs::GameFs::empty()
        }
        None => {
            say("Warning: Garry's Mod not found: materials are guessed from their names");
            hp_fs::GameFs::empty()
        }
    };
    for g in
        a.game.iter().filter(|g| Some(g.as_path()) != cli.game_dir()).chain(a.search_paths.iter()).chain(a.embed.iter())
    {
        say(&format!("Mounting search path: {}", g.display()));
        if let Err(e) = fs.add_game_dir(g) {
            say(&format!("Warning: {}: {e}", g.display()));
        }
    }
    hp_fs::flush_index();
    if crate::bspc_instances::has_instances(&parsed) {
        let files = crate::bspc_instances::InstanceFiles { vmf: &vmf, game_dir: a.game.as_deref(), fs: Some(&fs) };
        if cli.profile.is_some() {
            let fgd = cli.fgd();
            if fgd.is_none() {
                say("Could not locate the GameData file of the game: instance keys are fixed up by their names");
            }
            crate::bspc_instances::collapse(&mut parsed, &files, fgd.as_ref(), &mut |l| say(l));
        } else {
            crate::bspc_instances::merge_instances(&mut parsed, &files, root.as_deref(), &mut |l| say(l));
        }
    }
    if a.replace_materials {
        let name = opts.map_name.clone().unwrap_or_default().to_ascii_lowercase();
        if let Some(subs) = material_substitutions(a.game.as_deref(), &name) {
            let n = replace_materials(&mut parsed, &subs);
            say(&format!("{n} materials replaced (-replacematerials)"));
        }
    }
    if let Some(level) = a.dx_level {
        say(&format!("DXLevel = {level}"));
        let n = apply_dx_level(&mut parsed, level);
        if n > 0 {
            say(&format!("{n} entities left out by their mindxlevel/maxdxlevel"));
        }
    }
    if a.rt_auto_cubemaps && !a.only_ents && !a.only_props {
        say(&rt_place_cubemaps(&mut parsed, &fs));
    }
    if a.opts.parallax_cubemaps && !a.only_ents && !a.only_props {
        say(&crate::bspc_parallax::place_boxes(&mut parsed));
    }
    let models = GameModels { fs: &fs, allow_dynamic: a.allow_dynamic };
    let materials = GameMaterials { fs: fs.clone(), opts: a.materials };
    let merged = if a.optimize.any() && (a.only_ents || a.only_props) {
        say(
            "Note: the optimization options (-mergestaticprops, -autohints, -autofade, -autooccluders) only apply to full compiles",
        );
        None
    } else if a.optimize.any() || crate::bspc_optimize::merged_dir(&vmf).is_dir() {
        optimize_map(&mut parsed, a, &vmf, &fs, &models, &materials, opts.vis, root.as_deref())
    } else {
        None
    };
    let mut log = |l: &str| say(l);
    let bsp = vmf.with_extension("bsp");
    let lin = vmf.with_extension("lin");
    if a.only_ents || a.only_props {
        let Ok(existing) = std::fs::read(&bsp) else {
            say(&format!("Error: {} does not exist: compile the whole map first", bsp.display()));
            return 1;
        };
        let mut data = existing;
        if a.only_ents {
            match hp_bspc::compile::entities_only_for(&parsed, &materials, &data, opts.format) {
                Ok(d) => {
                    data = d;
                    say("Entities updated");
                }
                Err(e) => {
                    say(&format!("Error: {e}"));
                    return 1;
                }
            }
        }
        if a.only_props {
            match hp_bspc::compile::props_only_for(
                &parsed,
                &materials,
                &models,
                &data,
                a.opts.prop_debug,
                opts.format,
                &mut log,
            ) {
                Ok(d) => data = d,
                Err(e) => {
                    say(&format!("Error: {e}"));
                    return 1;
                }
            }
        }
        let problems = hp_bspc::validate::validate(&data);
        if !problems.is_empty() {
            for p in &problems {
                say(&format!("Error! {p}"));
            }
            return 1;
        }
        if let Err(e) = std::fs::write(&bsp, &data) {
            say(&format!("Error: cannot write {}: {e}", bsp.display()));
            return 1;
        }
        say(&format!("Wrote {}", bsp.display()));
        return 0;
    }
    let stale = if a.keep_stale_zip { std::fs::read(&bsp).ok() } else { None };
    let mut lines: Vec<String> = Vec::new();
    let result = hp_bspc::compile(&parsed, &materials, &models, &opts, &mut |l: &str| {
        say(l);
        lines.push(l.to_owned());
    });
    say_hints(&lines);
    match result {
        Ok(out) => {
            if let Some(path) = &out.leak {
                write_lin(&lin, path);
                say(&format!("Leak pointfile written to {}", lin.display()));
            } else if let Some(trace) = &out.trace {
                let _ = std::fs::write(&lin, trace);
                say(&format!("Trace written to {}", lin.display()));
            } else {
                let _ = std::fs::remove_file(&lin);
            }
            if out.leak.is_some() {
                let _ = std::fs::remove_file(vmf.with_extension("prt"));
            } else {
                let _ = std::fs::write(vmf.with_extension("prt"), out.prt.replace('\n', "\r\n"));
            }
            let mut data = out.bsp;
            let mut embed = a.embed.as_deref().map(folder_files).unwrap_or_default();
            if let Some(dir) = &merged {
                embed.extend(folder_files(dir));
            }
            if !embed.is_empty() || stale.is_some() {
                match pack_extra(data.clone(), &embed, stale.as_deref()) {
                    Ok(d) => data = d,
                    Err(e) => {
                        say(&format!("Error: cannot add the files to the pakfile: {e}"));
                        return 1;
                    }
                }
            }
            if a.clean_pak {
                let name = opts.map_name.clone().unwrap_or_default();
                match hp_bsp::pakclean::clean(data.clone(), &name) {
                    Ok((d, report)) => {
                        data = d;
                        say(&report.summary());
                    }
                    Err(e) => say(&format!("Warning: the pakfile could not be cleaned (-cleanpak): {e}")),
                }
            }
            if let Err(e) = std::fs::write(&bsp, &data) {
                say(&format!("Error: cannot write {}: {e}", bsp.display()));
                return 1;
            }
            say(&format!("Wrote {}", bsp.display()));
            0
        }
        Err(hp_bspc::CompileError::Leaked { path }) => {
            write_lin(&lin, &path);
            say(&format!("Leak pointfile written to {}", lin.display()));
            say("Error: the map leaked (-leaktest)");
            1
        }
        Err(e) => {
            say(&format!("Error: {e}"));
            1
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct RadArgs {
    pub(crate) opts: hp_bspc::rad::RadOptions,
    pub(crate) map: Option<PathBuf>,
    pub(crate) gmod: Option<PathBuf>,
    pub(crate) game: Option<PathBuf>,
    pub(crate) target: Option<String>,
    pub(crate) designer: Option<String>,
    pub(crate) low: bool,
    pub(crate) mount: hp_fs::MountOptions,
    pub(crate) search_paths: Vec<PathBuf>,
    pub(crate) ignored: Vec<String>,
    pub(crate) notes: Vec<String>,
}

#[allow(clippy::too_many_arguments)]
fn optimize_map(
    map: &mut hp_vmf::Map,
    a: &BspcArgs,
    vmf: &Path,
    fs: &hp_fs::GameFs,
    models: &GameModels<'_>,
    materials: &GameMaterials,
    vis: hp_bspc::VisLevel,
    root: Option<&Path>,
) -> Option<PathBuf> {
    use hp_bspc::MaterialSource;
    use hp_bspc::props::ModelSource;
    let o = &a.optimize;
    let bounds = |p: &str| models.bounds(p);
    let facts = |m: &str| materials.facts(m);
    if o.any() {
        say(&format!(
            "Optimization options on: {} (Compile settings, geometry options, Optimization group)",
            o.flags().join(", ")
        ));
    }
    if o.hints {
        if vis == hp_bspc::VisLevel::Off {
            say("-autohints: skipped, it needs the visibility (-vis or -fastvis)");
        } else {
            say(&format!(
                "-autohints: measuring at most {} suggested hint brushes with fast visibility compiles (at most {} s)...",
                crate::bspc_optimize::HINT_CANDIDATES,
                crate::bspc_optimize::HINT_BUDGET_SECS
            ));
            let t = std::time::Instant::now();
            let mounted = (!fs.sources().is_empty()).then_some(fs);
            match crate::bspc_optimize::auto_hints(map, mounted, &say) {
                Ok(r) => {
                    say(&format!(
                        "-autohints: {} hint brushes added of {} measured (visibility total {} lowered by {}) in {:.1} s",
                        r.added,
                        r.measured,
                        r.base_pvs,
                        r.gain,
                        t.elapsed().as_secs_f64()
                    ));
                    if let Some(n) = r.note {
                        say(&format!("-autohints: {n}"));
                    }
                }
                Err(e) => say(&format!("-autohints: skipped ({e})")),
            }
        }
    }
    if o.occluders {
        let max = o.occluder_max.unwrap_or(crate::bspc_optimize::OCCLUDER_MAX);
        let mut list = crate::bspc_optimize::plan_occluders(map, &bounds, &facts, max);
        let hidden: usize = list.iter().map(|o| o.props).sum();
        let walls = list.len();
        if o.terrain_occluders && list.len() < max {
            list.extend(crate::bspc_optimize::plan_terrain_occluders(map, max - list.len()));
        }
        let n = crate::bspc_optimize::add_occluders(map, &list);
        say(&format!(
            "-autooccluders: {n} func_occluder added ({walls} on walls hiding {hidden} props, {} inside displacement terrain, {max} at most)",
            n.saturating_sub(walls)
        ));
    }
    if o.fade {
        let world = map.world.clone();
        let detail = |types: &[String]| crate::bspc_optimize::detail_size(fs, &world, types, &bounds);
        let r = crate::bspc_optimize::auto_fade(map, &o.fade_skip, &bounds, &facts, &detail);
        say(&format!(
            "-autofade: {} static props got fade distances ({} already had one, {} too big, {} in the 3D skybox, {} skipped by -autofadeskip or hp_nofade)",
            r.props, r.kept, r.big, r.skybox, r.skipped
        ));
        if let Some((min, max)) = r.detail {
            say(&format!("-autofade: detail props fade from {min} to {max} units (env_detail_controller added)"));
        }
    }
    let dir = crate::bspc_optimize::merged_dir(vmf);
    let _ = std::fs::remove_dir_all(&dir);
    if !o.merge_props {
        return None;
    }
    let exe = o.model_compiler.clone().or_else(|| root.and_then(crate::bspc_optimize::default_model_compiler));
    let Some(exe) = exe.filter(|p| p.is_file()) else {
        say("-mergestaticprops: skipped, no model compiler (studiomdl) found (Settings > Compile > Model compiler)");
        return None;
    };
    if fs.sources().is_empty() {
        say("-mergestaticprops: skipped, the game content is not mounted");
        return None;
    }
    let stem = vmf.file_stem().map_or_else(|| "map".into(), |s| s.to_string_lossy().into_owned());
    let t = std::time::Instant::now();
    let r = crate::bspc_optimize::merge_static_props(
        map,
        fs,
        &exe,
        &o.model_compiler_args,
        &dir,
        &stem,
        &facts,
        (o.merge_max.unwrap_or(crate::bspc_optimize::MERGE_MAX_MODELS), !o.merge_no_lod),
        &say,
    );
    for e in r.failed.iter().take(8) {
        say(&format!("-mergestaticprops: a group was left as is: {e}"));
    }
    say(&format!(
        "-mergestaticprops: {} static props merged into {} models ({} unchanged since the last compile, not rebuilt), draw calls {} -> {} ({:.1} s)",
        r.props,
        r.models,
        r.reused,
        r.draw_before,
        r.draw_after,
        t.elapsed().as_secs_f64()
    ));
    if r.models == 0 {
        return None;
    }
    if let Err(e) = fs.add_game_dir(&dir) {
        say(&format!("Warning: {}: {e}", dir.display()));
    }
    Some(dir)
}

pub(crate) fn parse_rad_args(args: &[String]) -> Result<RadArgs, String> {
    let mut r = RadArgs {
        opts: hp_bspc::rad::RadOptions { hdr: false, ldr: true, ..Default::default() },
        ..RadArgs::default()
    };
    let opts = &mut r.opts;
    let mut ao_on: Option<bool> = None;
    let mut ao_options = hp_bspc::rad::AoOptions::default();
    let mut rt: Option<hp_bspc::rad::RayTracing> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let next = || args.get(i + 1).and_then(|v| v.parse::<u32>().ok());
        match a.to_ascii_lowercase().as_str() {
            "-ldr" => (opts.ldr, opts.hdr) = (true, false),
            "-hdr" => (opts.ldr, opts.hdr) = (false, true),
            "-both" => (opts.ldr, opts.hdr) = (true, true),
            "-final" => {
                opts.quality = hp_bspc::rad::RadQuality::Final;
                (opts.props.sky_sample_scale, opts.props.sample_scale) = (4.0, 4.0);
            }
            "-staticpropsamplescale" | "-staticpropsamplingscale" | "-extrasky" => {
                let v =
                    args.get(i + 1).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0);
                match (a.eq_ignore_ascii_case("-extrasky"), v) {
                    (true, Some(v)) => {
                        opts.props.sky_sample_scale = v;
                        opts.extra_sky = Some(v);
                    }
                    (false, Some(v)) => opts.props.sample_scale = v,
                    (_, None) => return Err(format!("expected a scale factor after '{a}'")),
                }
                i += 1;
            }
            "-noextra" => opts.no_extra = true,
            "-fast" => {
                opts.quality = hp_bspc::rad::RadQuality::Draft;
                opts.props.fast = true;
                opts.texlights.fast = true;
            }
            "-smooth" | "-softsun" | "-luxeldensity" => {
                let Some(v) =
                    args.get(i + 1).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0)
                else {
                    return Err(format!("expected a value after '{a}'"));
                };
                match a.to_ascii_lowercase().as_str() {
                    "-smooth" => opts.smooth_angle = v,
                    "-softsun" => opts.soft_sun = v as f32,
                    _ if v < 1.0 && v > 0.0 => opts.luxel_density = v as f32,
                    _ => r.notes.push(format!("Warning: -luxeldensity {v} ignored (it must be below 1)")),
                }
                i += 1;
            }
            "-noskyboxrecurse" => opts.no_skybox_recurse = true,
            "-noaddons" => r.mount.mount_addons = false,
            "-nowsaddons" => (r.mount.mount_addons, r.mount.mount_workshop) = (false, false),
            "-wsaddons" => r.mount.mount_workshop = true,
            "-serveraddons" => r.mount.mount_downloads = true,
            "-mount_appid" => {
                let Some(v) = args.get(i + 1) else { return Err(format!("expected an AppID after '{a}'")) };
                r.mount.app_ids.extend(app_ids_arg(v)?);
                i += 1;
            }
            "-insert_search_path" => {
                let Some(v) = args.get(i + 1) else { return Err(format!("expected a folder after '{a}'")) };
                r.search_paths.push(PathBuf::from(v));
                i += 1;
            }
            "-fastambient" => opts.fast_ambient = true,
            "-centersamples" => {}
            "-low" => r.low = true,
            "-staticproplighting" => opts.props.lighting = true,
            "-staticproppolys" => opts.props.polys = true,
            "-textureshadows" => opts.props.texture_shadows = true,
            "-nossprops" => opts.props.no_self_shadowing = true,
            "-staticpropnormals" => opts.props.show_normals = true,
            "-nostaticpropshadows" => opts.props.shadows = false,
            "-nodispshadows" => opts.no_disp_shadows = true,
            "-nostylebounce" => opts.no_style_bounce = true,
            "-buildcubemaps" => opts.cubemaps = Some(true),
            "-propalpha" => opts.props.sun_alpha = true,
            "-propsinwalls" => opts.props.ignore_walls = true,
            "-cubemapsize" => {
                let v = next().ok_or_else(|| "expected a size in pixels after '-cubemapsize'".to_owned())?;
                opts.cubemap_size = Some(v.clamp(16, 1024));
                i += 1;
            }
            "-nobuildcubemaps" => opts.cubemaps = Some(false),
            "-lightmapformat" => {
                let v = args.get(i + 1).map(|v| v.trim().to_ascii_lowercase()).unwrap_or_default();
                match v.as_str() {
                    "rgbe" => opts.lightmap_alpha = false,
                    "rgbeastyle3" => opts.lightmap_alpha = true,
                    _ => r.notes.push(format!(
                        "Warning: -lightmapformat {v} is not supported by the Hammer Pro compiler, use rgbe or rgbeastyle3 (the lightmaps are written in the standard format)"
                    )),
                }
                i += 1;
            }
            "-raytracing" => {
                let quality = args.get(i + 1).and_then(|v| hp_bspc::rad::RtQuality::parse(v));
                let on = rt.get_or_insert_with(hp_bspc::rad::RayTracing::default);
                if let Some(q) = quality {
                    on.quality = q;
                    i += 1;
                }
            }
            low if hp_compile::raytracing::RT_FLAGS.iter().any(|(f, value)| !value && *f == low) => {
                rt_switch(rt.get_or_insert_with(hp_bspc::rad::RayTracing::default), low);
            }
            low if hp_compile::raytracing::is_raytracing_flag(low) => {
                let on = rt.get_or_insert_with(hp_bspc::rad::RayTracing::default);
                rt_option(on, low, args.get(i + 1).map(String::as_str))?;
                i += 1;
            }
            "-ao" | "-ambientocclusion" | "-aodebug" => {
                let switch = args.get(i + 1).and_then(|v| v.trim().parse::<f32>().ok());
                if switch.is_some() {
                    i += 1;
                }
                if switch == Some(0.0) {
                    ao_on = Some(false);
                } else {
                    ao_on = Some(true);
                    if a.eq_ignore_ascii_case("-aodebug") {
                        ao_options.debug = true;
                    }
                }
            }
            "-noao" => ao_on = Some(false),
            "-aoradius" | "-aoscale" | "-aostrength" | "-aofacesamples" | "-aopropsamples" | "-aosamples" => {
                let low = a.to_ascii_lowercase();
                let v = args.get(i + 1).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite());
                let Some(v) = v else { return Err(format!("expected a value after '{a}'")) };
                let o = &mut ao_options;
                match low.as_str() {
                    "-aoradius" if v > 0.0 => o.radius = v,
                    "-aoscale" | "-aostrength" if (0.0..=1.0).contains(&v) => o.scale = v,
                    "-aoscale" | "-aostrength" => {
                        o.scale = v.clamp(0.0, 1.0);
                        r.notes.push(format!("Warning: {a} {v} clamped to {} (0 to 1)", o.scale));
                    }
                    "-aofacesamples" | "-aosamples" if v >= 1.0 => o.face_samples = Some(v.round() as u32),
                    "-aopropsamples" if v >= 1.0 => o.prop_samples = Some(v.round() as u32),
                    _ => return Err(format!("expected a positive value after '{a}'")),
                }
                i += 1;
            }
            "-bounce" => {
                if let Some(n) = next() {
                    opts.bounces = n;
                }
                i += 1;
            }
            "-threads" => {
                opts.threads = next().filter(|n| *n > 0).map(|n| n as usize);
                i += 1;
            }
            "-game" => {
                r.game = args.get(i + 1).map(PathBuf::from);
                i += 1;
            }
            "-gmod" => {
                r.gmod = args.get(i + 1).map(PathBuf::from);
                i += 1;
            }
            "-target" => {
                let Some(v) = args.get(i + 1) else { return Err(format!("expected a game after '{a}'")) };
                r.target = Some(v.clone());
                i += 1;
            }
            "-lights" => {
                r.designer = args.get(i + 1).filter(|v| !v.is_empty()).cloned();
                i += 1;
            }
            "-chop" | "-maxchop" | "-dispchop" => {
                let v = args.get(i + 1).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite());
                let t = &mut opts.texlights;
                match (a.to_ascii_lowercase().as_str(), v) {
                    (_, Some(v)) if v < 1.0 => return Err(format!("expected positive value after '{a}'")),
                    ("-chop", Some(v)) => t.minchop = v.min(t.maxchop),
                    ("-maxchop", Some(v)) => t.maxchop = v,
                    (_, Some(v)) => t.dispchop = v,
                    (_, None) => return Err(format!("expected a value after '{a}'")),
                }
                i += 1;
            }
            "-radius_override" => i += 1,
            _ if a.starts_with('-') => {
                let low = a.to_ascii_lowercase();
                let takes_value = [
                    "-vproject",
                    "-sunsamplesarealight",
                    "-leafambientsamplereduction",
                    "-maxdispsamplesize",
                    "-disppatchradius",
                    "-mpi_workercount",
                    "-dumptrace",
                ];
                if takes_value.contains(&low.as_str()) {
                    i += 1;
                }
                r.ignored.push(a.to_owned());
            }
            _ => r.map = Some(PathBuf::from(a)),
        }
        i += 1;
    }
    r.opts.raytracing = rt;
    if ao_on == Some(true) {
        r.opts.ao = Some(ao_options);
    } else if ao_options != hp_bspc::rad::AoOptions::default() {
        r.notes.push("Note: the ambient occlusion options are ignored without -ao".to_owned());
    }
    Ok(r)
}

fn rt_switch(rt: &mut hp_bspc::rad::RayTracing, flag: &str) {
    let e = &mut rt.effects;
    match flag {
        "-rtnobump" => rt.bump = false,
        "-rtao" => e.ao = true,
        "-rtnoao" => e.ao = false,
        "-rtshafts" => e.shafts = true,
        "-rtnoshafts" => e.shafts = false,
        "-rtshaftwhite" => e.shaft_light_color = false,
        "-rtshaftdust" => e.shaft_dust = true,
        "-rtglow" => e.glow = true,
        "-rtnocubemaps" => e.auto_cubemaps = false,
        "-rtreflections" => e.reflections = Some(true),
        "-rtnoreflections" => e.reflections = Some(false),
        "-rtnotonemap" => e.tonemap = false,
        "-rtcolorcorrection" => e.color_correction = true,
        _ => {}
    }
}

fn rt_option(rt: &mut hp_bspc::rad::RayTracing, flag: &str, value: Option<&str>) -> Result<(), String> {
    let text = value.map(str::trim).unwrap_or_default();
    let int = |min: u32, max: u32| -> Result<u32, String> {
        text.parse::<u32>()
            .ok()
            .filter(|v| (min..=max).contains(v))
            .ok_or_else(|| format!("expected a whole number from {min} to {max} after '{flag}'"))
    };
    let real = |min: f32, max: f32| -> Result<f32, String> {
        text.parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && (min..=max).contains(v))
            .ok_or_else(|| format!("expected a number from {min} to {max} after '{flag}'"))
    };
    match flag {
        "-rtquality" => {
            rt.quality = hp_bspc::rad::RtQuality::parse(text)
                .ok_or_else(|| format!("expected draft, normal, final or optimal after '{flag}'"))?;
        }
        "-rtdevice" => {
            rt.device = hp_bspc::rad::RtDevice::parse(text)
                .ok_or_else(|| format!("expected auto, gpu or cpu after '{flag}'"))?;
        }
        "-rtseed" => rt.seed = int(0, u32::MAX)?,
        "-rtsamples" => rt.min_samples = Some(int(1, 65536)?),
        "-rtmaxsamples" => rt.max_samples = Some(int(1, 65536)?),
        "-rtbounces" => rt.bounces = Some(int(0, 64)?),
        "-rtthreshold" => rt.adaptive_threshold = Some(real(0.0, 1.0)?),
        "-rtlightsize" => rt.light_size_scale = Some(real(0.0, 64.0)?),
        "-rtsunangle" => rt.sun_angle = Some(real(0.0, 45.0)?),
        "-rtskysamples" => rt.sky_samples = Some(int(1, 64)?),
        "-rtdenoise" => rt.denoise = Some(real(0.0, 4.0)?),
        "-rtsupersample" => rt.supersample = Some(int(1, 8)?),
        "-rtpropsamples" => rt.prop_samples = Some(int(1, 4096)?),
        "-rtchunk" => rt.chunk_luxels = Some(int(0, u32::MAX)?).filter(|n| *n > 0),
        "-rtluxels" => rt.luxel_detail = Some(real(1.0, 4.0)?),
        "-rtlook" => {
            rt.look = if text.eq_ignore_ascii_case("auto") {
                None
            } else {
                Some(
                    hp_bspc::rad::RtLook::parse(text)
                        .ok_or_else(|| format!("expected classic, cinematic or auto after '{flag}'"))?,
                )
            };
        }
        "-rtaostrength" => rt.effects.ao_strength = real(0.0, 1.0)?,
        "-rtaoradius" => rt.effects.ao_radius = real(4.0, 1024.0)?,
        "-rtshaftintensity" => rt.effects.shaft_intensity = real(0.0, 8.0)?,
        "-rtshaftlength" => rt.effects.shaft_length = real(0.1, 8.0)?,
        "-rtshaftsoftness" => rt.effects.shaft_softness = real(0.0, 4.0)?,
        "-rtglowintensity" => rt.effects.glow_intensity = real(0.0, 8.0)?,
        "-rtshaftsource" => {
            rt.effects.shaft_source = hp_bspc::rad::ShaftSource::parse(text)
                .ok_or_else(|| format!("expected sun or sun_and_spots after '{flag}'"))?;
        }
        "-rtgpushare" => {
            rt.gpu_share = if text.eq_ignore_ascii_case("auto") { None } else { Some(real(0.1, 1.0)?) };
        }
        "-rtlang" => {
            if text.is_empty() || text.starts_with('-') {
                return Err(format!("expected a language code (en, fr, ru) after '{flag}'"));
            }
            rt.lang = text.to_ascii_lowercase();
        }
        _ => return Err(format!("unknown ray tracing option '{flag}'")),
    }
    Ok(())
}

pub fn run_rad(args: &[String]) -> i32 {
    let parsed = match parse_rad_args(args) {
        Ok(p) => p,
        Err(e) => {
            println!("Error: {e}");
            return 1;
        }
    };
    let RadArgs { mut opts, map, gmod, game, target, designer, low, mount, mut search_paths, ignored, notes } = parsed;
    if let Some(dir) = map.as_deref().map(|m| crate::bspc_optimize::merged_dir(&m.with_extension("vmf")))
        && dir.is_dir()
    {
        search_paths.push(dir);
    }
    if low {
        set_low_priority();
    }
    for n in &notes {
        println!("{n}");
    }
    let cli = match crate::bspc_game::resolve(target.as_deref(), game.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            println!("Error: {e}");
            return 1;
        }
    };
    opts.limits = cli.format.limits;
    let models =
        LazyModels { gmod, game, profile: cli.profile.clone(), mount, search_paths, fs: std::sync::OnceLock::new() };
    if let Some(m) = &map {
        open_log(&m.with_extension(""));
    }
    say(&format!("Hammer Pro lighting (hp-bspc {})", env!("CARGO_PKG_VERSION")));
    for a in &ignored {
        say(&format!("Warning: option {a} is not supported by this lighting compiler: ignored"));
    }
    let Some(map) = map else {
        say("Error: no map given (hammerpro --rad [-both] [-final] <map.bsp>)");
        return 1;
    };
    let map = std::path::absolute(&map).unwrap_or(map);
    let bsp = map.with_extension("bsp");
    let data = match std::fs::read(&bsp) {
        Ok(d) => d,
        Err(e) => {
            say(&format!("Error: cannot read {}: {e}", bsp.display()));
            return 1;
        }
    };
    let mut log = |l: &str| say(l);
    if target.is_some() || cli.profile.is_some() {
        say(&cli.describe());
    }
    let root = match cli.profile.as_ref() {
        Some(_) => cli.root(),
        None => models
            .gmod
            .clone()
            .or_else(|| models.game.as_deref().and_then(gmod_root_of))
            .or_else(hp_fs::detect_gmod_root),
    };
    let game = match cli.game_dir() {
        Some(g) => Some(g.to_path_buf()),
        None => models.game.clone().or_else(|| root.as_deref().map(|r| r.join("garrysmod"))),
    };
    let world_rad = world_lights_rad(&data);
    opts.texlights.files =
        light_files(game.as_deref(), root.as_deref(), designer.as_deref(), world_rad.as_deref(), Some(&map), &mut log);
    opts.texlights.map_name = map.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let lit = match hp_bspc::rad::light_bsp_report(&data, &opts, &models, &mut log) {
        Ok((d, report)) => {
            if let Ok(file) = hp_bsp::Bsp::from_vec(d.clone()) {
                let lines = hp_bspc::stats::lighting_lines(&file, &report);
                for l in &lines {
                    say(l);
                }
                say_hints(&lines);
            }
            d
        }
        Err(e) => {
            say(&format!("Error: {e}"));
            return 1;
        }
    };
    let before = hp_bspc::validate::validate(&data);
    let (old, new): (Vec<String>, Vec<String>) =
        hp_bspc::validate::validate(&lit).into_iter().partition(|p| before.contains(p));
    for p in &old {
        say(&format!("Warning: {p} (already in the map before the lighting)"));
    }
    if !new.is_empty() {
        for p in &new {
            say(&format!("Error! {p}"));
        }
        return 1;
    }
    if let Err(e) = std::fs::write(&bsp, &lit) {
        say(&format!("Error: cannot write {}: {e}", bsp.display()));
        return 1;
    }
    say(&format!("Wrote {}", bsp.display()));
    0
}

pub fn run_cubemaps(args: &[String]) -> i32 {
    let parsed = match parse_rad_args(args) {
        Ok(p) => p,
        Err(e) => {
            println!("Error: {e}");
            return 1;
        }
    };
    let RadArgs { opts, map, gmod, game, target, low, mount, search_paths, notes, .. } = parsed;
    if low {
        set_low_priority();
    }
    for n in &notes {
        println!("{n}");
    }
    let cli = match crate::bspc_game::resolve(target.as_deref(), game.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            println!("Error: {e}");
            return 1;
        }
    };
    let models =
        LazyModels { gmod, game, profile: cli.profile.clone(), mount, search_paths, fs: std::sync::OnceLock::new() };
    let Some(map) = map else {
        println!("Error: no map given (hammerpro --cubemaps [-final] <map.bsp>)");
        return 1;
    };
    let map = std::path::absolute(&map).unwrap_or(map);
    open_log(&map.with_extension(""));
    say(&format!("Hammer Pro cubemaps (hp-bspc {})", env!("CARGO_PKG_VERSION")));
    let bsp = map.with_extension("bsp");
    let data = match std::fs::read(&bsp) {
        Ok(d) => d,
        Err(e) => {
            say(&format!("Error: cannot read {}: {e}", bsp.display()));
            return 1;
        }
    };
    let fine = opts.quality == hp_bspc::rad::RadQuality::Final;
    let out = match hp_bspc::rad::build_cubemaps(data.clone(), &models, fine, opts.cubemap_size, &mut |l| say(l)) {
        Ok(d) => d,
        Err(e) => {
            say(&format!("Error: {e}"));
            return 1;
        }
    };
    if out == data {
        return 0;
    }
    let before = hp_bspc::validate::validate(&data);
    let new: Vec<String> = hp_bspc::validate::validate(&out).into_iter().filter(|p| !before.contains(p)).collect();
    if !new.is_empty() {
        for p in &new {
            say(&format!("Error! {p}"));
        }
        return 1;
    }
    if let Err(e) = std::fs::write(&bsp, &out) {
        say(&format!("Error: cannot write {}: {e}", bsp.display()));
        return 1;
    }
    say(&format!("Wrote {}", bsp.display()));
    0
}

fn say_hints(lines: &[String]) {
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    for l in hp_compile::stats::hint_lines(&hp_compile::stats::parse_lines(&lines)) {
        say(&l);
    }
}

fn write_lin(path: &Path, points: &[glam::DVec3]) {
    let text: String = points.iter().map(|p| format!("{:.6} {:.6} {:.6}\r\n", p.x, p.y, p.z)).collect();
    let _ = std::fs::write(path, text);
}

pub(crate) fn light_files(
    game: Option<&Path>,
    root: Option<&Path>,
    designer: Option<&str>,
    world: Option<&str>,
    map: Option<&Path>,
    log: &mut dyn FnMut(&str),
) -> Vec<hp_bspc::rad::LightFile> {
    let read = |p: &Path| {
        std::fs::read(p).ok().map(|b| hp_bspc::rad::LightFile {
            path: p.display().to_string(),
            text: String::from_utf8_lossy(&b).into_owned(),
        })
    };
    let mut out = Vec::new();
    let mut global = Vec::new();
    if let Some(g) = game {
        global.push(g.join("lights.rad"));
    }
    if let Some(root) = root.or_else(|| game.and_then(Path::parent)) {
        for dir in ["garrysmod", "sourceengine", "garrysmod/download", "bin", "bin/win64"] {
            global.push(root.join(dir).join("lights.rad"));
        }
    }
    match global.iter().find_map(|p| read(p)) {
        Some(f) => out.push(f),
        None => log("Warning: Couldn't open texlight file lights.rad."),
    }
    if let Some(d) = designer {
        let p = Path::new(d);
        let found = read(p).or_else(|| game.filter(|_| p.is_relative()).and_then(|g| read(&g.join(p))));
        match found {
            Some(f) => out.push(f),
            None => log(&format!("Warning: Couldn't open texlight file {d}.")),
        }
    }
    if let Some(w) = world.map(|w| w.trim().replace('\\', "/")).filter(|w| !w.is_empty()) {
        let p = Path::new(&w);
        let mut places: Vec<PathBuf> = Vec::new();
        if p.is_absolute() {
            places.push(p.to_path_buf());
        } else {
            places.extend(game.map(|g| g.join(p)));
            places.extend(map.and_then(Path::parent).map(|d| d.join(p)));
            places.extend(root.or_else(|| game.and_then(Path::parent)).map(|r| r.join(p)));
            places.extend(root.or_else(|| game.and_then(Path::parent)).map(|r| r.join("garrysmod").join(p)));
        }
        match places.iter().find_map(|p| read(p)) {
            Some(f) if out.iter().any(|o| same_file(&o.path, &f.path)) => {
                log(&format!("_lightsrad {w}: the -lights file, read once"))
            }
            Some(f) => {
                log(&format!("Map light file (_lightsrad): {}", f.path));
                out.push(f);
            }
            None => log(&format!("Warning: Couldn't open texlight file {w} (worldspawn _lightsrad).")),
        }
    }
    if let Some(f) = map.and_then(|m| read(&m.with_extension("rad"))) {
        out.push(f);
    }
    out
}

fn same_file(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        let p = std::path::absolute(Path::new(s)).unwrap_or_else(|_| PathBuf::from(s));
        p.to_string_lossy().replace('\\', "/").to_ascii_lowercase()
    };
    norm(a) == norm(b)
}

pub(crate) fn world_lights_rad(bsp: &[u8]) -> Option<String> {
    let file = hp_bsp::Bsp::from_vec(bsp.to_vec()).ok()?;
    let ents = file.entities().ok()?;
    ents.first()?.get("_lightsrad").map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned)
}

fn gmod_root_of(game: &Path) -> Option<PathBuf> {
    let parent = game.parent()?;
    if parent.join("garrysmod").join("gameinfo.txt").is_file() {
        return Some(parent.to_path_buf());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    static RUN: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn vbsp_and_vvis_options_are_read() {
        let a = parse_bspc_args(&args(
            "-game g -threads 3 -low -nodetail -nowater -fulldetail -forceskyvis -micro 2.5 -luxelscale 2 -minluxelscale 0.5 \
             -defaultluxelsize 8 -maxlightmapdim 64 -nomerge -nosubdiv -notjunc -noprune -novirtualmesh -bumpall -lightifmissing \
             -nodrawtriggers -AllowDynamicPropsAsStatic -replacematerials -keepstalezip -dxlevel 90 -embed e -vis -fast \
             -radius_override 512 -nosort -trace 1 2 -noaddons -insert_search_path p -viscache vc map",
        ))
        .expect("parsed");
        let o = &a.opts;
        assert_eq!(a.game.as_deref(), Some(Path::new("g")));
        assert_eq!((a.threads, o.threads, a.low), (Some(3), Some(3), true));
        assert!(o.no_detail && o.no_water && o.full_detail && o.sky_vis);
        assert_eq!(
            (o.micro_volume, o.luxel_scale, o.min_luxel_scale, o.default_luxel_size, o.max_lightmap_dim),
            (2.5, 2.0, 1.0, 8.0, 64.0)
        );
        assert!(o.no_merge && o.no_subdiv && o.no_tjunc && o.no_prune && o.no_virtual_mesh);
        assert!(a.materials.bump_all && a.materials.light_if_missing && a.materials.nodraw_triggers);
        assert!(a.allow_dynamic && a.replace_materials && a.keep_stale_zip);
        assert_eq!((a.dx_level, a.embed.as_deref()), (Some(90), Some(Path::new("e"))));
        assert_eq!(o.vis, hp_bspc::VisLevel::Fast, "-vis -fast");
        assert_eq!((o.radius_override, o.vis_sort, o.vis_trace), (Some(512.0), false, Some((1, 2))));
        assert_eq!(o.vis_cache.as_ref().map(|c| c.dir.as_path()), Some(Path::new("vc")));
        assert!(!a.mount.mount_addons && !a.mount.mount_workshop);
        assert_eq!(a.search_paths, [PathBuf::from("p")]);
        assert_eq!(a.map.as_deref(), Some(Path::new("map")));
        assert!(a.notes.iter().all(|n| !n.contains("Unknown")), "{:?}", a.notes);
    }

    #[test]
    fn vrad_options_are_read() {
        let r = parse_rad_args(&args(
            "-both -final -bounce 8 -threads 3 -low -noextra -smooth 30 -softsun 2 -extrasky 2 -StaticPropLighting              -StaticPropPolys -textureshadows -nossprops -noskyboxrecurse -fastambient -chop 2 -lights l.rad -game g map",
        ))
        .expect("parsed");
        let o = &r.opts;
        assert!(o.ldr && o.hdr && r.low);
        assert_eq!((o.quality, o.bounces, o.threads), (hp_bspc::rad::RadQuality::Final, 8, Some(3)));
        assert!(o.no_extra && o.no_skybox_recurse && o.fast_ambient);
        assert_eq!((o.smooth_angle, o.soft_sun, o.extra_sky), (30.0, 2.0, Some(2.0)));
        assert!(o.props.lighting && o.props.polys && o.props.texture_shadows && o.props.no_self_shadowing);
        assert!(o.props.shadows, "props cast shadows by default");
        assert_eq!((o.texlights.minchop, r.designer.as_deref()), (2.0, Some("l.rad")));
        assert_eq!((r.game.as_deref(), r.map.as_deref()), (Some(Path::new("g")), Some(Path::new("map"))));
        assert!(r.ignored.is_empty() && r.notes.is_empty(), "{:?} {:?}", r.ignored, r.notes);
        for flag in ["-nostaticpropshadows", "-NoStaticPropShadows"] {
            let r = parse_rad_args(&args(&format!("-ldr {flag} map"))).expect("parsed");
            assert!(!r.opts.props.shadows && r.ignored.is_empty());
            assert!(!r.opts.props.lighting, "the vertex lighting is apart");
        }
        assert!(!parse_rad_args(&args("-ldr map")).expect("parsed").opts.no_disp_shadows);
        let r = parse_rad_args(&args("-ldr -NoDispShadows map")).expect("parsed");
        assert!(r.opts.no_disp_shadows && r.ignored.is_empty());
        assert!(!r.opts.no_style_bounce);
        let r = parse_rad_args(&args("-ldr -NoStyleBounce map")).expect("parsed");
        assert!(r.opts.no_style_bounce && r.ignored.is_empty());
        let r = parse_rad_args(&args("-fast -vproject x -foo -luxeldensity 2 map")).expect("parsed");
        assert_eq!(r.opts.quality, hp_bspc::rad::RadQuality::Draft);
        assert_eq!(r.ignored, ["-vproject", "-foo"]);
        assert_eq!(r.notes.len(), 1);
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        assert!(parse_rad_args(&args("-chop 0 map")).is_err());
        assert!(parse_rad_args(&args("-extrasky")).is_err());
        let r = parse_rad_args(&args("-ldr map")).expect("parsed");
        assert!(r.mount.mount_addons && r.mount.mount_workshop && !r.mount.mount_downloads);
        assert!(r.search_paths.is_empty());
        let r = parse_rad_args(&args("-serveraddons -noaddons -insert_search_path e map")).expect("parsed");
        assert!(r.mount.mount_downloads && !r.mount.mount_addons && r.ignored.is_empty(), "{:?}", r.ignored);
        assert_eq!(r.search_paths, [PathBuf::from("e")]);
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        let r = parse_rad_args(&args("-nowsaddons map")).expect("parsed");
        assert!(!r.mount.mount_addons && !r.mount.mount_workshop);
        assert!(parse_rad_args(&args("-insert_search_path")).is_err());
        for f in hp_compile::flags::FLAGS.iter().filter(|f| f.step == hp_compile::StepKind::Rad) {
            let value = match f.flag {
                "-rtdevice" => "gpu",
                "-rtshaftsource" => "sun",
                "-rtlook" => "cinematic",
                "-rtaoradius" => "48",
                rt if rt.starts_with("-rt") => "1",
                _ => "2",
            };
            let line = if f.value { format!("{} {value} map", f.flag) } else { format!("{} map", f.flag) };
            let r = parse_rad_args(&args(&line)).expect("parsed");
            assert!(r.ignored.is_empty(), "{}", f.flag);
            assert_eq!(r.map.as_deref(), Some(Path::new("map")), "{}", f.flag);
        }
    }

    #[test]
    fn ray_tracing_options() {
        use hp_bspc::rad::{RtDevice, RtQuality};
        assert!(parse_rad_args(&args("-both -final map")).expect("parsed").opts.raytracing.is_none(), "off by default");
        let r = parse_rad_args(&args("-ldr -RayTracing map")).expect("parsed");
        let rt = r.opts.raytracing.expect("on");
        assert_eq!((rt.quality, rt.device, rt.seed, rt.bump), (RtQuality::Normal, RtDevice::Auto, 0, true));
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        assert!(r.ignored.is_empty());
        let r = parse_rad_args(&args("-raytracing final map")).expect("parsed");
        assert_eq!(r.opts.raytracing.map(|rt| rt.quality), Some(RtQuality::Final));
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        let line = "-both -rtquality optimal -rtdevice cpu -rtseed 7 -rtsamples 32 -rtmaxsamples 512 -rtbounces 8 \
            -rtthreshold 0.025 -rtlightsize 1.5 -rtsunangle 0.5 -rtskysamples 3 -rtdenoise 0 -rtsupersample 4 \
            -rtnobump -rtpropsamples 64 -rtchunk 65536 -rtluxels 1.5 -rtlook classic -rtlang FR map";
        let r = parse_rad_args(&args(line)).expect("parsed");
        let rt = r.opts.raytracing.clone().expect("any -rt flag turns it on");
        assert_eq!((rt.quality, rt.device, rt.seed), (RtQuality::Optimal, RtDevice::Cpu, 7));
        assert_eq!((rt.min_samples, rt.max_samples, rt.bounces), (Some(32), Some(512), Some(8)));
        assert_eq!((rt.adaptive_threshold, rt.light_size_scale, rt.sun_angle), (Some(0.025), Some(1.5), Some(0.5)));
        assert_eq!((rt.sky_samples, rt.denoise, rt.supersample), (Some(3), Some(0.0), Some(4)));
        assert_eq!((rt.bump, rt.prop_samples, rt.chunk_luxels, rt.lang.as_str()), (false, Some(64), Some(65536), "fr"));
        assert_eq!(rt.luxel_detail, Some(1.5));
        assert_eq!(rt.look, Some(hp_bspc::rad::RtLook::Classic));
        assert_eq!(rt.no_gpu_message(), hp_bspc::rad::raytrace::no_gpu_message("fr"));
        assert!(r.ignored.is_empty() && r.notes.is_empty(), "{:?} {:?}", r.ignored, r.notes);
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        assert_eq!(rt.effects, hp_bspc::rad::RtEffects::default(), "the default effects");
        let r = parse_rad_args(&args(
            "-rtnoao -rtaostrength 0.75 -rtaoradius 64 -rtnoshafts -rtshaftintensity 2 -rtshaftlength 1.5 \
             -rtshaftsoftness 0.5 -rtshaftwhite -rtshaftsource sun_and_spots -rtshaftdust -rtglow -rtglowintensity 3 \
             -rtnocubemaps -rtnotonemap -rtcolorcorrection -rtnoreflections map",
        ))
        .expect("parsed");
        let e = r.opts.raytracing.expect("effect flags turn it on").effects;
        assert!(!e.ao && !e.shafts && !e.shaft_light_color && e.shaft_dust && e.glow);
        assert!(!e.auto_cubemaps && !e.tonemap && e.color_correction);
        assert_eq!(e.reflections, Some(false));
        let r = parse_rad_args(&args("-raytracing -rtreflections map")).expect("parsed");
        assert_eq!(r.opts.raytracing.expect("on").effects.reflections, Some(true));
        assert_eq!((e.ao_strength, e.ao_radius, e.shaft_intensity), (0.75, 64.0, 2.0));
        assert_eq!((e.shaft_length, e.shaft_softness, e.glow_intensity), (1.5, 0.5, 3.0));
        assert_eq!(e.shaft_source, hp_bspc::rad::ShaftSource::SunAndSpots);
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        let r = parse_rad_args(&args("-rtnoshafts -rtshafts map")).expect("parsed");
        assert!(r.opts.raytracing.expect("on").effects.shafts);
        for bad in ["-rtaostrength 2 map", "-rtaoradius 1 map", "-rtshaftlength 0 map", "-rtshaftsource moon map"] {
            assert!(parse_rad_args(&args(bad)).is_err(), "{bad}");
        }
        let mut opts = hp_compile::RayTracingOptions::default();
        opts.effects.glow = true;
        opts.effects.ao = false;
        let mut line = vec!["map".to_owned()];
        line.splice(0..0, opts.args());
        let e = parse_rad_args(&line).expect("parsed").opts.raytracing.expect("on").effects;
        assert!(e.glow && !e.ao && !e.shafts, "the plan arguments read back");
        let r = parse_rad_args(&args("-rtgpushare 0.3 map")).expect("parsed");
        assert_eq!(r.opts.raytracing.and_then(|rt| rt.gpu_share), Some(0.3));
        let r = parse_rad_args(&args("-rtgpushare 0.3 -rtgpushare AUTO map")).expect("parsed");
        assert_eq!(r.opts.raytracing.map(|rt| rt.gpu_share), Some(None), "auto");
        assert!(parse_rad_args(&args("-rtgpushare 0.05 map")).is_err());
        assert!(parse_rad_args(&args("-rtgpushare fast map")).is_err());
        assert!(
            parse_rad_args(&args("-raytracing map"))
                .expect("parsed")
                .opts
                .raytracing
                .is_some_and(|rt| rt.gpu_share.is_none())
        );
        let r = parse_rad_args(&args("-rtchunk 0 map")).expect("parsed");
        assert_eq!(r.opts.raytracing.and_then(|rt| rt.chunk_luxels), None, "0 is automatic");
        for bad in [
            "-rtquality best map",
            "-rtdevice tpu map",
            "-rtsamples 0 map",
            "-rtbounces x map",
            "-rtdenoise 5 map",
            "-rtsupersample 9 map",
            "-rtthreshold -1 map",
            "-rtsunangle 90 map",
            "-rtlang",
            "-rtseed",
        ] {
            assert!(parse_rad_args(&args(bad)).is_err(), "{bad}");
        }
        let mut plan_args = args("--rad -ldr -raytracing -rtbounces 4 map");
        hp_compile::raytracing::add_lang(&mut plan_args, "ru");
        let r = parse_rad_args(&plan_args[1..]).expect("parsed");
        assert_eq!(r.opts.raytracing.map(|rt| (rt.lang, rt.bounces)), Some(("ru".to_owned(), Some(4))));
    }

    #[test]
    fn ambient_occlusion_options() {
        use hp_bspc::rad::{AoOptions, RadQuality};
        let plain = parse_rad_args(&args("-both -final map")).expect("parsed");
        assert!(plain.opts.ao.is_none(), "off by default, even with -final");
        let r = parse_rad_args(&args("-both -final -ao map")).expect("parsed");
        assert_eq!(r.opts.ao, Some(AoOptions::default()));
        assert_eq!(r.opts.quality, RadQuality::Final);
        assert_eq!(r.map.as_deref(), Some(Path::new("map")));
        let r = parse_rad_args(&args(
            "-AmbientOcclusion -aoradius 48 -AOScale 0.75 -aofacesamples 24 -aopropsamples 12 map",
        ))
        .expect("parsed");
        let o = r.opts.ao.expect("on");
        assert_eq!(
            (o.radius, o.scale, o.face_samples, o.prop_samples, o.debug),
            (48.0, 0.75, Some(24), Some(12), false)
        );
        assert!(r.ignored.is_empty());
        let r = parse_rad_args(&args("-aodebug map")).expect("parsed");
        assert!(r.opts.ao.is_some_and(|o| o.debug));
        let r = parse_rad_args(&args("-ao -aostrength 0.3 -aosamples 40 map")).expect("parsed");
        let o = r.opts.ao.expect("on");
        assert_eq!((o.scale, o.face_samples), (0.3, Some(40)));
        assert!(parse_rad_args(&args("-ao -noao map")).expect("parsed").opts.ao.is_none());
        assert!(parse_rad_args(&args("-ao 0 map")).expect("parsed").opts.ao.is_none());
        let r = parse_rad_args(&args("-ao 1 map")).expect("parsed");
        assert!(r.opts.ao.is_some() && r.map.as_deref() == Some(Path::new("map")));
        let r = parse_rad_args(&args("-aoradius 64 map")).expect("parsed");
        assert!(r.opts.ao.is_none());
        assert!(r.notes.iter().any(|n| n.contains("without -ao")), "{:?}", r.notes);
        let r = parse_rad_args(&args("-ao -aoscale 4 map")).expect("parsed");
        assert_eq!(r.opts.ao.map(|o| o.scale), Some(1.0));
        assert!(r.notes.iter().any(|n| n.contains("clamped")));
        assert!(parse_rad_args(&args("-ao -aoradius map")).is_err());
        assert!(parse_rad_args(&args("-ao -aoradius -5 map")).is_err());
        assert!(parse_rad_args(&args("-ao -aofacesamples 0 map")).is_err());
    }

    #[test]
    fn map_light_file_from_the_worldspawn() {
        let dir = std::env::temp_dir().join(format!("hp_lightsrad_{}", std::process::id()));
        let (game, maps) = (dir.join("game"), dir.join("maps"));
        std::fs::create_dir_all(game.join("cfg")).expect("dirs");
        std::fs::create_dir_all(&maps).expect("dirs");
        std::fs::write(game.join("lights.rad"), "lights/a 255 255 255 100\n").expect("write");
        std::fs::write(game.join("cfg/custom.rad"), "lights/b 255 0 0 50\n").expect("write");
        std::fs::write(maps.join("near.rad"), "lights/c 0 255 0 50\n").expect("write");
        let map = maps.join("m.bsp");
        let files = |designer: Option<&str>, world: Option<&str>| {
            let mut lines = Vec::new();
            let f = light_files(Some(&game), None, designer, world, Some(&map), &mut |l| lines.push(l.to_owned()));
            (f.iter().map(|f| f.text.clone()).collect::<Vec<_>>(), lines)
        };
        let (f, _) = files(None, Some("cfg\\custom.rad"));
        assert_eq!(f, ["lights/a 255 255 255 100\n", "lights/b 255 0 0 50\n"]);
        let (f, _) = files(None, Some("near.rad"));
        assert_eq!(f[1], "lights/c 0 255 0 50\n");
        let (f, _) = files(Some(&maps.join("near.rad").display().to_string()), Some("cfg/custom.rad"));
        assert_eq!(f.len(), 3);
        assert_eq!(f[2], "lights/b 255 0 0 50\n");
        let near = maps.join("near.rad").display().to_string();
        let (f, lines) = files(Some(&near), Some(&near));
        assert_eq!(f.len(), 2, "{lines:?}");
        let (f, lines) = files(None, Some("nope.rad"));
        assert_eq!(f.len(), 1);
        assert!(lines.iter().any(|l| l.contains("nope.rad") && l.contains("_lightsrad")), "{lines:?}");
        let _ = std::fs::remove_dir_all(&dir);
        let mut edit = hp_bsp::Bsp::from_vec(minimal_bsp()).expect("bsp").edit();
        let world = hp_bsp::Entity {
            pairs: vec![
                ("classname".to_owned(), "worldspawn".to_owned()),
                ("_lightsrad".to_owned(), " cfg/custom.rad ".to_owned()),
            ],
        };
        edit.set_entities(&[world]).expect("entities");
        let bytes = edit.to_vec().expect("bsp");
        assert_eq!(world_lights_rad(&bytes).as_deref(), Some("cfg/custom.rad"));
        assert_eq!(world_lights_rad(&minimal_bsp()), None);
        assert_eq!(world_lights_rad(b"nope"), None);
    }

    fn minimal_bsp() -> Vec<u8> {
        let mut b = vec![0u8; 1036];
        b[0..4].copy_from_slice(b"VBSP");
        b[4..8].copy_from_slice(&20i32.to_le_bytes());
        b
    }

    #[test]
    fn ray_tracing_cubemaps_are_placed_only_without_cubemaps() {
        let a = parse_bspc_args(&args("-vis -rtautocubemaps map")).unwrap();
        assert!(a.rt_auto_cubemaps && a.opts.auto_cubemaps && a.notes.is_empty(), "{:?}", a.notes);
        let a = parse_bspc_args(&args("-vis -autocubemaps map")).unwrap();
        assert!(!a.rt_auto_cubemaps && a.opts.auto_cubemaps);
        let fs = hp_fs::GameFs::empty();
        let mut map = hp_vmf::parse(&room_of("METAL/METALFLOOR001A", "METAL/METALWALL001A")).expect("room");
        let before = map.entities.len();
        let line = rt_place_cubemaps(&mut map, &fs);
        let placed: Vec<hp_vmf::Entity> =
            map.entities.iter().filter(|e| e.classname == "env_cubemap").cloned().collect();
        assert!(!placed.is_empty(), "{line}");
        assert_eq!(map.entities.len(), before + placed.len());
        assert!(line.contains(&format!("placed {}", placed.len())), "{line}");
        for e in &placed {
            let o = e.origin().expect("origin");
            assert!(o.x.abs() < 128.0 && o.y.abs() < 128.0 && o.z > 0.0 && o.z < 256.0, "inside the room: {o}");
            assert!(e.get("cubemapsize").is_some());
        }
        let mut ids: Vec<_> = map.entities.iter().map(|e| e.id).chain([map.world.id]).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "new ids are unique");
        let again = rt_place_cubemaps(&mut map, &fs);
        assert!(again.contains(&format!("already has {}", placed.len())), "{again}");
        assert_eq!(map.entities.iter().filter(|e| e.classname == "env_cubemap").count(), placed.len());
        let mut plain =
            hp_vmf::parse(&room_of("CONCRETE/CONCRETEFLOOR001A", "CONCRETE/CONCRETEWALL001A")).expect("room");
        let line = rt_place_cubemaps(&mut plain, &fs);
        assert!(line.contains("no env_cubemap placed"), "{line}");
        assert!(!plain.entities.iter().any(|e| e.classname == "env_cubemap"));
        let mut far = hp_vmf::parse(&room_of("METAL/METALFLOOR001A", "METAL/METALWALL001A")).expect("room");
        let id = far.entities.iter().map(|e| e.id).chain([far.world.id]).max().unwrap_or(0) + 1;
        let mut cube = hp_vmf::Entity { id, classname: "env_cubemap".to_owned(), ..Default::default() };
        cube.set("origin", "9000 9000 9000");
        far.entities.push(cube);
        let line = rt_place_cubemaps(&mut far, &fs);
        let count = far.entities.iter().filter(|e| e.classname == "env_cubemap").count();
        assert!(count > 1 && line.contains("more"), "a room no cubemap covers gets one: {line}");
    }

    #[test]
    fn optimization_options_are_read() {
        let a = parse_bspc_args(&args("-vis map")).unwrap();
        assert!(!a.optimize.any());
        let a = parse_bspc_args(&args(
            "-MergeStaticProps -autohints -autofade -autooccluders -modelcompiler C:/tools/studiomdl.exe -modelcompilerargs -fast map",
        ))
        .unwrap();
        let o = &a.optimize;
        assert!(o.merge_props && o.hints && o.fade && o.occluders);
        assert_eq!(o.model_compiler.as_deref(), Some(Path::new("C:/tools/studiomdl.exe")));
        assert_eq!((o.model_compiler_args.as_str(), a.map.as_deref()), ("-fast", Some(Path::new("map"))));
        assert!(a.notes.is_empty(), "{:?}", a.notes);
    }

    #[test]
    fn unknown_and_unsupported_options_are_reported() {
        let a =
            parse_bspc_args(&args("-foo -glview -block 1 2 -skyvis -maxlightmapdim 500 -tmpin map")).expect("parsed");
        assert!(a.notes.contains(&"Warning: VBSP: Unknown option \"-foo\" (ignored)".to_owned()), "{:?}", a.notes);
        assert!(a.notes.contains(&"Warning: -glview is not supported by the Hammer Pro compiler (ignored)".to_owned()));
        assert!(a.notes.contains(&"Warning: -block is not supported by the Hammer Pro compiler (ignored)".to_owned()));
        assert!(
            a.notes
                .iter()
                .any(|n| n == "Ignoring invalid value 500.000000 for -maxlightmapdim, must be in range of [1-125]")
        );
        assert_eq!(a.map.as_deref(), Some(Path::new("map")));
        assert!(a.opts.sky_vis);
        assert!(a.mount.mount_addons && !a.mount.mount_workshop && !a.mount.mount_downloads);
        assert!(parse_bspc_args(&args("-wsaddons map")).expect("parsed").mount.mount_workshop);
        let rad =
            parse_rad_args(&args("-both -propalpha -propsinwalls -cubemapsize 256 -lightmapformat rgbeastyle3 map"))
                .expect("parsed");
        assert!(rad.opts.props.sun_alpha);
        assert!(rad.opts.props.ignore_walls);
        assert_eq!(rad.opts.cubemap_size, Some(256));
        assert!(rad.opts.lightmap_alpha, "rgbeastyle3 writes the sun alpha of the lightmaps");
        assert!(!rad.notes.iter().any(|n| n.contains("-lightmapformat")), "{:?}", rad.notes);
        let other = parse_rad_args(&args("-both -lightmapformat rgbea map")).expect("parsed");
        assert!(!other.opts.lightmap_alpha && other.notes.iter().any(|n| n.contains("-lightmapformat rgbea")));
        let merged = parse_bspc_args(&args("-mergestaticprops -mergenolod -mergemax 400 map")).expect("parsed");
        assert!(merged.optimize.merge_no_lod);
        assert_eq!(merged.optimize.merge_max, Some(400));
        assert_eq!(parse_bspc_args(&args("-mergemax 99999 map")).expect("parsed").optimize.merge_max, Some(1024));
        let a = parse_bspc_args(&args("-mount_appid 240 -mount_appid 440,220 map")).expect("parsed");
        assert_eq!(a.mount.app_ids, [240, 440, 220]);
        assert!(parse_bspc_args(&args("-mount_appid tf2 map")).is_err());
        assert!(parse_bspc_args(&args("-mount_appid")).is_err());
        let r = parse_rad_args(&args("-mount_appid 4000 map")).expect("parsed");
        assert_eq!(r.mount.app_ids, [4000]);
        assert!(parse_rad_args(&args("-mount_appid 0 map")).is_err());
        let a = parse_bspc_args(&args("-serveraddons map")).expect("parsed");
        assert!(a.mount.mount_downloads && a.notes.is_empty(), "{:?}", a.notes);
        assert!(parse_bspc_args(&args("-micro")).is_err());
        assert!(parse_bspc_args(&args("-threads x map")).is_err());
    }

    #[test]
    fn block_size_and_prop_debug() {
        let a = parse_bspc_args(&args("map")).expect("parsed");
        assert_eq!(a.opts.block_size, 1024);
        assert!(!a.opts.prop_debug);
        let a = parse_bspc_args(&args("-blocksize 0 -propdebug map")).expect("parsed");
        assert_eq!(a.opts.block_size, 0);
        assert!(a.opts.prop_debug);
        assert!(a.notes.contains(&"blocksize = 0 (no blocks)".to_owned()), "{:?}", a.notes);
        assert_eq!(a.map.as_deref(), Some(Path::new("map")));
        assert_eq!(parse_bspc_args(&args("-BlockSize 4096 map")).expect("parsed").opts.block_size, 4096);
        let o = parse_bspc_args(&args("-cullverts -culltjunc -cullbrushes map")).expect("parsed").opts;
        assert!(o.cull_verts && o.cull_tjunc && o.cull_brushes);
        let o = parse_bspc_args(&args("map")).expect("parsed").opts;
        assert!(!o.cull_verts && !o.cull_tjunc && !o.cull_brushes);
        let a = parse_bspc_args(&args("-blocksize 50 map")).expect("parsed");
        assert_eq!(a.opts.block_size, 1024, "an invalid size keeps VBSP's");
        assert!(
            a.notes.iter().any(|n| n.starts_with("Ignoring invalid value 50.000000 for -blocksize")),
            "{:?}",
            a.notes
        );
        assert!(parse_bspc_args(&args("-blocksize")).is_err());
    }

    #[test]
    fn materials_are_replaced_and_dx_levels_filtered() {
        let text = "world\n{\n\"id\" \"1\"\n\"classname\" \"worldspawn\"\nsolid\n{\n\"id\" \"2\"\nside\n{\n\"id\" \"3\"\n\"plane\" \"(0 0 0) (1 0 0) (0 1 0)\"\n\"material\" \"DEV/OLD\"\n}\n}\n}\n\
                    entity\n{\n\"id\" \"4\"\n\"classname\" \"info_overlay\"\n\"material\" \"dev\\old\"\n}\n\
                    entity\n{\n\"id\" \"5\"\n\"classname\" \"light\"\n\"maxdxlevel\" \"80\"\n}\n\
                    entity\n{\n\"id\" \"6\"\n\"classname\" \"light\"\n\"mindxlevel\" \"80\"\n}\n";
        let mut map = hp_vmf::parse(text).expect("vmf");
        let subs = vec![("dev/old".to_owned(), "dev/new".to_owned())];
        assert_eq!(replace_materials(&mut map, &subs), 2);
        assert_eq!(map.world.solids[0].sides[0].material, "dev/new");
        assert_eq!(map.entities[0].get("material"), Some("dev/new"));
        assert_eq!(apply_dx_level(&mut map, 90), 1);
        assert_eq!(map.entities.iter().map(|e| e.id).collect::<Vec<_>>(), [4, 6]);
        assert_eq!(c_atoi(" 12abc"), 12);
    }

    #[test]
    fn embedded_and_stale_files_join_the_pakfile() {
        let dir = std::env::temp_dir().join(format!("hp_bspc_cli_pak_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("embed").join("materials")).unwrap();
        std::fs::write(dir.join("embed").join("materials").join("a.vmt"), "x").unwrap();
        let mut old = hp_bsp::PakWriter::new();
        old.add("materials/old.vmt", b"o".to_vec()).unwrap();
        let old =
            hp_bsp::synthetic_bsp(20, &[(hp_bsp::lump::PAKFILE, old.finish(hp_bsp::PakOptions::default()).unwrap())]);
        let new = hp_bsp::synthetic_bsp(20, &[]);
        let files = folder_files(&dir.join("embed"));
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, "materials/a.vmt");
        let out = pack_extra(new, &files, Some(&old)).expect("packed");
        let bsp = hp_bsp::Bsp::from_vec(out).unwrap();
        let pak = bsp.pakfile().unwrap();
        assert!(pak.contains("materials/a.vmt") && pak.contains("materials/old.vmt"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn room_of(material: &str, inner: &str) -> String {
        let mut out = String::from("world\n{\n\"id\" \"1\"\n\"classname\" \"worldspawn\"\n");
        let mut id = 2;
        let boxes = [
            ([-128, -128, -16], [128, 128, 0]),
            ([-128, -128, 256], [128, 128, 272]),
            ([-144, -128, 0], [-128, 128, 256]),
            ([128, -128, 0], [144, 128, 256]),
            ([-128, 128, 0], [128, 144, 256]),
            ([-128, -144, 0], [128, -128, 256]),
            ([-32, -32, 64], [32, 32, 128]),
        ];
        for (k, ([x0, y0, z0], [x1, y1, z1])) in boxes.into_iter().enumerate() {
            let material = if k == 6 { inner } else { material };
            let planes = [
                format!("({x0} {y1} {z1}) ({x1} {y1} {z1}) ({x1} {y0} {z1})"),
                format!("({x0} {y0} {z0}) ({x1} {y0} {z0}) ({x1} {y1} {z0})"),
                format!("({x0} {y1} {z1}) ({x0} {y0} {z1}) ({x0} {y0} {z0})"),
                format!("({x1} {y1} {z0}) ({x1} {y0} {z0}) ({x1} {y0} {z1})"),
                format!("({x1} {y1} {z1}) ({x0} {y1} {z1}) ({x0} {y1} {z0})"),
                format!("({x1} {y0} {z0}) ({x0} {y0} {z0}) ({x0} {y0} {z1})"),
            ];
            out.push_str(&format!("solid\n{{\n\"id\" \"{id}\"\n"));
            id += 1;
            for p in planes {
                out.push_str(&format!(
                    "side\n{{\n\"id\" \"{id}\"\n\"plane\" \"{p}\"\n\"material\" \"{material}\"\n\"uaxis\" \"[1 0 0 0] 0.25\"\n\"vaxis\" \"[0 -1 0 0] 0.25\"\n\"lightmapscale\" \"16\"\n}}\n"
                ));
                id += 1;
            }
            out.push_str("}\n");
        }
        out.push_str(&format!(
            "}}\nentity\n{{\n\"id\" \"{id}\"\n\"classname\" \"info_player_start\"\n\"origin\" \"0 0 16\"\n}}\n"
        ));
        out
    }

    fn texinfos_of(bsp: &[u8], material: &str) -> Vec<(u32, i32)> {
        let bsp = hp_bsp::Bsp::from_vec(bsp.to_vec()).expect("bsp");
        let lump = |i: usize| bsp.lump(i).expect("lump").into_owned();
        let (texinfo, texdata, table, strings) = (lump(6), lump(hp_bsp::lump::TEXDATA), lump(44), lump(43));
        let int = |b: &[u8], at: usize| i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        let name = |td: usize| {
            let start = usize::try_from(int(&table, 4 * usize::try_from(int(&texdata, td * 32 + 12)).expect("id")))
                .expect("ofs");
            let end = strings[start..].iter().position(|c| *c == 0).map_or(strings.len(), |n| start + n);
            String::from_utf8_lossy(&strings[start..end]).to_ascii_lowercase()
        };
        texinfo
            .chunks_exact(72)
            .filter_map(|t| {
                let td = usize::try_from(int(t, 68)).ok()?;
                (name(td) == material).then(|| (int(t, 64) as u32, int(&texdata, td * 32 + 16)))
            })
            .collect()
    }

    #[test]
    fn server_content_is_found_with_serveraddons() {
        let _run = RUN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("hp_bspc_cli_server_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let gmod = dir.join("GarrysMod");
        let mats = gmod.join("garrysmod").join("download").join("materials").join("hp_server");
        std::fs::create_dir_all(&mats).unwrap();
        let wall = "\"LightmappedGeneric\"\n{\n\t\"$basetexture\" \"hp_server/wall\"\n}\n";
        std::fs::write(mats.join("wall.vmt"), wall).unwrap();
        std::fs::write(
            mats.join("glass.vmt"),
            "\"LightmappedGeneric\"\n{\n\t\"$basetexture\" \"hp_server/glass\"\n\t\"$translucent\" \"1\"\n}\n",
        )
        .unwrap();
        let map = dir.join("hp_server_room.vmf");
        std::fs::write(&map, room_of("HP_SERVER/WALL", "HP_SERVER/GLASS")).unwrap();
        let compile = |extra: &[&str]| {
            let mut a: Vec<String> = extra.iter().map(|s| (*s).to_owned()).collect();
            a.extend(["-gmod".to_owned(), gmod.display().to_string(), map.display().to_string()]);
            assert_eq!(run(&a), 0, "{a:?}");
            let bsp = std::fs::read(map.with_extension("bsp")).expect("bsp written");
            (texinfos_of(&bsp, "hp_server/wall"), texinfos_of(&bsp, "hp_server/glass"))
        };
        let (nolight, trans) = (hp_bspc::materials::surf::NOLIGHT, hp_bspc::materials::surf::TRANS);
        let (wall, glass) = compile(&[]);
        assert!(!wall.is_empty() && !glass.is_empty());
        assert!(wall.iter().all(|(f, w)| f & nolight != 0 && *w == 0), "{wall:?}");
        assert!(glass.iter().all(|(f, _)| f & trans == 0), "{glass:?}");
        let (wall, glass) = compile(&["-serveraddons"]);
        assert!(!wall.is_empty() && !glass.is_empty());
        assert!(wall.iter().all(|(f, w)| f & nolight == 0 && *w > 0), "{wall:?}");
        assert!(glass.iter().all(|(f, _)| f & trans != 0), "{glass:?}");
        if let Ok(mut log) = LOG_FILE.lock() {
            *log = None;
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_output_is_appended_to_the_map_log() {
        let _run = RUN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("hp_bspc_cli_log_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let map = dir.join("m");
        let code = run(&args(&format!("-foo -gmod {} {}", dir.join("nogame").display(), map.display())));
        assert_eq!(code, 1);
        let first = std::fs::read_to_string(dir.join("m.log")).expect("log written");
        assert!(first.contains("Warning: VBSP: Unknown option \"-foo\" (ignored)\r\n"), "{first}");
        assert!(first.contains("Error: cannot read"), "{first}");
        let _ = run(&args(&format!("-gmod {} {}", dir.join("nogame").display(), map.display())));
        let second = std::fs::read_to_string(dir.join("m.log")).expect("log");
        assert!(second.starts_with(&first) && second.len() > first.len(), "appended");
        if let Ok(mut log) = LOG_FILE.lock() {
            *log = None;
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
