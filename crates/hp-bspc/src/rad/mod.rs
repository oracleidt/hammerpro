mod ambient;
mod ao;
mod bake;
mod data;
mod detail;
mod disp;
mod lights;
mod output;
pub mod progress;
mod props;
pub mod raytrace;
pub mod session;
mod sky;
mod surface;
#[cfg(test)]
mod tests;
mod texlights;
mod tiles;

use std::time::Instant;

use rayon::prelude::*;

use glam::Vec3A;

use crate::emit::lump;
use crate::materials::{contents, surf};
pub use ambient::ProbeOptions;
pub use ao::AoOptions;
pub use hp_raytrace::{DevicePreference as RtDevice, Quality as RtQuality};
pub use output::check_lighting;
pub use props::PropOptions;
pub use raytrace::{Effects as RtEffects, Look as RtLook, RayTracing, ShaftSource};
pub use texlights::{LightFile, LightFileData, TexLight, TexLightOptions};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadQuality {
    Draft,
    #[default]
    Normal,
    Final,
}

pub const BOUNCE_BUDGET: usize = 1 << 29;

#[derive(Clone, Debug, PartialEq)]
pub struct RadOptions {
    pub hdr: bool,
    pub ldr: bool,
    pub bounces: u32,
    pub quality: RadQuality,
    pub threads: Option<usize>,
    pub texlights: TexLightOptions,
    pub props: PropOptions,
    pub no_extra: bool,
    pub bounce_budget: usize,
    pub extra_sky: Option<f32>,
    pub smooth_angle: f64,
    pub soft_sun: f32,
    pub no_skybox_recurse: bool,
    pub fast_ambient: bool,
    pub luxel_density: f32,
    pub no_disp_shadows: bool,
    pub no_style_bounce: bool,
    pub min_sun_samples: usize,
    pub normal_sampling: bool,
    pub probes: Option<ProbeOptions>,
    pub ao: Option<AoOptions>,
    pub limits: hp_bsp::limits::LimitSet,
    pub raytracing: Option<RayTracing>,
    pub cubemaps: Option<bool>,
    pub cubemap_size: Option<u32>,
    pub lightmap_alpha: bool,
}

impl Default for RadOptions {
    fn default() -> Self {
        Self {
            hdr: true,
            ldr: true,
            bounces: 100,
            quality: RadQuality::Normal,
            threads: None,
            texlights: TexLightOptions::default(),
            props: PropOptions::default(),
            no_extra: false,
            bounce_budget: BOUNCE_BUDGET,
            extra_sky: None,
            smooth_angle: 45.0,
            soft_sun: 0.0,
            no_skybox_recurse: false,
            fast_ambient: false,
            luxel_density: 1.0,
            no_disp_shadows: false,
            no_style_bounce: false,
            min_sun_samples: 0,
            normal_sampling: false,
            probes: None,
            ao: None,
            limits: hp_bsp::limits::LimitSet::Gmod,
            raytracing: None,
            cubemaps: None,
            cubemap_size: None,
            lightmap_alpha: false,
        }
    }
}

impl RadOptions {
    pub fn builds_cubemaps(&self) -> bool {
        let rt = self.raytracing.as_ref();
        self.cubemaps
            .or_else(|| rt.and_then(|r| r.effects.reflections))
            .unwrap_or_else(|| rt.is_some_and(|r| matches!(r.quality, RtQuality::Final | RtQuality::Optimal)))
    }

    fn cubemap_quality(&self) -> (u32, bool) {
        let rt = self.raytracing.as_ref();
        let fine = match rt {
            Some(r) => matches!(r.quality, RtQuality::Final | RtQuality::Optimal),
            None => self.quality == RadQuality::Final,
        };
        (rt.map_or(0, |r| r.seed), fine)
    }
}

pub fn build_cubemaps(
    bsp: Vec<u8>,
    models: &dyn crate::props::ModelSource,
    fine: bool,
    size: Option<u32>,
    log: &mut dyn FnMut(&str),
) -> Result<Vec<u8>, String> {
    raytrace::reflections::bake(bsp, models, 0, fine, size, log)
}

pub fn light_bsp(bsp: &[u8], opts: &RadOptions, log: &mut dyn FnMut(&str)) -> Result<Vec<u8>, String> {
    light_bsp_with(bsp, opts, &crate::props::NoModels, log)
}

pub fn light_bsp_with(
    bsp: &[u8],
    opts: &RadOptions,
    models: &dyn crate::props::ModelSource,
    log: &mut dyn FnMut(&str),
) -> Result<Vec<u8>, String> {
    light_bsp_with_report(std::borrow::Cow::Borrowed(bsp), opts, models, log, &mut crate::stats::RadReport::default())
}

pub fn light_bsp_owned(
    bsp: Vec<u8>,
    opts: &RadOptions,
    models: &dyn crate::props::ModelSource,
    log: &mut dyn FnMut(&str),
) -> Result<Vec<u8>, String> {
    light_bsp_with_report(std::borrow::Cow::Owned(bsp), opts, models, log, &mut crate::stats::RadReport::default())
}

pub fn light_bsp_report(
    bsp: &[u8],
    opts: &RadOptions,
    models: &dyn crate::props::ModelSource,
    log: &mut dyn FnMut(&str),
) -> Result<(Vec<u8>, crate::stats::RadReport), String> {
    let mut report = crate::stats::RadReport::default();
    let out = light_bsp_with_report(std::borrow::Cow::Borrowed(bsp), opts, models, log, &mut report)?;
    Ok((out, report))
}

fn light_bsp_with_report(
    bsp: std::borrow::Cow<'_, [u8]>,
    opts: &RadOptions,
    models: &dyn crate::props::ModelSource,
    log: &mut dyn FnMut(&str),
    report: &mut crate::stats::RadReport,
) -> Result<Vec<u8>, String> {
    if !opts.hdr && !opts.ldr {
        return Err("nothing to light: neither LDR nor HDR asked".to_owned());
    }
    let tuned;
    let opts = if opts.raytracing.is_some() {
        tuned = raytrace::tuned_options(opts);
        &tuned
    } else {
        opts
    };
    let pool = match opts.threads {
        Some(n) => Some(
            rayon::ThreadPoolBuilder::new()
                .num_threads(n.max(1))
                .build()
                .map_err(|e| format!("cannot start the threads: {e}"))?,
        ),
        None => None,
    };
    let runner = Runner { pool: pool.as_ref() };
    report.limits = opts.limits;
    let work = progress::Work::new();
    progress::watch(&work, log, |log| run_with(bsp, opts, &runner, models, log, report, &work, opts.bounce_budget / 4))
}

struct Runner<'a> {
    pool: Option<&'a rayon::ThreadPool>,
}

impl Runner<'_> {
    fn par<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        match self.pool {
            Some(p) => p.install(f),
            None => f(),
        }
    }
}

struct Phases {
    at: Instant,
    list: Vec<(&'static str, f64)>,
}

impl Phases {
    fn new() -> Phases {
        Phases { at: Instant::now(), list: Vec::new() }
    }

    fn add(&mut self, name: &'static str, secs: f64) {
        match self.list.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += secs,
            None => self.list.push((name, secs)),
        }
    }

    fn mark(&mut self, name: &'static str) {
        let secs = self.at.elapsed().as_secs_f64();
        self.at = Instant::now();
        self.add(name, secs);
    }

    fn split(&mut self, first: &'static str, first_secs: f64, rest: &'static str) {
        let secs = self.at.elapsed().as_secs_f64();
        self.at = Instant::now();
        self.add(first, first_secs.min(secs));
        self.add(rest, (secs - first_secs).max(0.0));
    }

    fn line(&self) -> String {
        let parts: Vec<String> = self.list.iter().map(|(n, s)| format!("{n} {s:.2} s")).collect();
        format!("Light phase times: {}", parts.join(", "))
    }
}

pub use bake::SkyboxShade;

pub fn skybox_warning(shade: &SkyboxShade) -> String {
    let at = shade.cameras.iter().map(|c| format!("({:.0} {:.0} {:.0})", c.x, c.y, c.z)).collect::<Vec<_>>().join(", ");
    let percent = shade.fraction() * 100.0;
    format!(
        "{} {percent:.0}% {} {at}, {} {}",
        "Warning: the 3D skybox hides the sun from",
        "of the sunlit surfaces: scaled by the sky_camera at",
        "they fall inside or under the skybox geometry, so they get no sun and less sky light (VRAD and the game do the same).",
        "Move the sky_camera so the map lies in open air in the skybox, or compile with -noskyboxrecurse."
    )
}

fn ms(t: Instant) -> u128 {
    t.elapsed().as_millis()
}

fn stage(report: &mut crate::stats::RadReport, name: &str, t: Instant) {
    report.stages.push((name.to_owned(), t.elapsed().as_secs_f64()));
}

#[allow(clippy::too_many_arguments)]
fn run_with(
    bytes: std::borrow::Cow<'_, [u8]>,
    opts: &RadOptions,
    runner: &Runner<'_>,
    models: &dyn crate::props::ModelSource,
    log: &mut dyn FnMut(&str),
    report: &mut crate::stats::RadReport,
    work: &progress::Work,
    bounce_tile_budget: usize,
) -> Result<Vec<u8>, String> {
    use progress::Stage;
    let start = Instant::now();
    let mut phases = Phases::new();
    work.begin(Stage::Scene, 8);
    let mut src = hp_bsp::Bsp::from_vec(bytes.into_owned()).map_err(|e| format!("not a BSP file: {e}"))?;
    if opts.luxel_density > 0.0 && opts.luxel_density < 1.0 {
        let scaled = output::rescale_luxels(src, opts.luxel_density)?;
        src = hp_bsp::Bsp::from_vec(scaled).map_err(|e| format!("not a BSP file: {e}"))?;
        log(&format!("luxels rescaled by {} (-luxeldensity)", opts.luxel_density));
    }
    if !(19..=21).contains(&src.version()) {
        return Err(format!("BSP version {} is not supported", src.version()));
    }
    let (src, luxel_detail) = raytrace::fit_lightmaps(src, opts, log)?;
    let map = data::MapData::read(&src)?;
    let game_models = models;
    let with_pak = props::MapPak { pak: src.pakfile().ok().filter(|p| !p.is_empty()), inner: models };
    let models: &dyn crate::props::ModelSource = &with_pak;
    work.add(1);
    let mut entities = map.entities.clone();
    let styled = lights::assign_styles(&mut entities, hp_bsp::limits::SWITCHED_LIGHTS.max_usize_in(opts.limits));
    let worldlights_version = src.lump_info(15).map_or(0, |l| l.version);
    let passes: Vec<bool> = [(opts.ldr, false), (opts.hdr, true)].iter().filter(|p| p.0).map(|p| p.1).collect();
    let mut lights = lights::parse(&entities, &passes, &map);
    if lights.sun_extent <= 0.0 && opts.soft_sun > 0.0 {
        lights.sun_extent = opts.soft_sun.to_radians().sin().max(0.0);
    }
    let t = Instant::now();
    let mut tables = passes
        .iter()
        .map(|&hdr| texlights::LightFileData::read(&opts.texlights.files, hdr, log))
        .collect::<Result<Vec<_>, _>>()?;
    let rt_materials = opts.raytracing.as_ref().map(|_| {
        let read = |p: &str| models.read_file(p);
        raytrace::bake::world_materials(&src, &read)
    });
    if let Some(m) = &rt_materials {
        let added = raytrace::add_selfillum(&mut tables, &src, m);
        if added > 0 {
            log(&format!("ray tracing: {added} self illuminated materials ($selfillum) light the map"));
        }
    }
    let mut emission = texlights::emitters(
        &src,
        &map,
        &tables,
        &opts.texlights,
        (opts.bounces > 0 || opts.raytracing.is_some()) && !opts.texlights.fast,
    );
    if !opts.texlights.files.is_empty() {
        log(&format!(
            "{} texture light faces: {} surface lights in {} ms",
            emission.faces,
            emission.lights.len(),
            ms(t)
        ));
    }
    stage(report, "texture lights", t);
    phases.mark("setup");
    report.texture_light_faces = emission.faces;
    lights.list.extend(std::mem::take(&mut emission.lights));
    work.add(1);
    let mut params = bake::Params::of(opts.quality);
    if opts.no_extra {
        params.supersample_passes = 0;
    }
    if let Some(n) = opts.extra_sky.filter(|n| n.is_finite() && *n > 0.0) {
        params.sky_dirs = ((162.0 * n).round() as usize).clamp(16, 162 * 32);
    }
    if opts.fast_ambient {
        params.leaf_samples = 1;
    }
    params.sun_samples = params.sun_samples.max(opts.min_sun_samples);
    params.style_bounce = !opts.no_style_bounce;
    if opts.no_style_bounce && opts.bounces > 0 {
        log("switchable light styles do not bounce, like VRAD (-nostylebounce)");
    }
    if opts.normal_sampling {
        params = params.at_least(&bake::Params::of(RadQuality::Normal));
    }

    let t = Instant::now();
    let all = runner.par(|| surface::lit_faces(&map, opts.smooth_angle));
    let lit_index = bake::lit_index(map.faces.len(), all.iter().flatten());
    phases.mark("faces");
    work.add(1);
    let rules_table = tables.first();
    let no_shadow = |m: &str| rules_table.is_some_and(|t| t.casts_no_shadow(m));
    let forced = |m: &str| rules_table.is_some_and(|t| t.texture_shadow_forced(m));
    let rules = props::ShadowRules { no_shadow: &no_shadow, forced: &forced };
    let shadows = opts.props.shadows;
    let what = props::ReadWhat {
        collision: shadows,
        texture_shadows: opts.props.texture_shadows,
        lighting: opts.props.lighting,
        every_model: opts.raytracing.is_some(),
    };
    let (mut static_props, mut prop_lines) = if shadows || opts.props.lighting {
        runner.par(|| props::StaticProps::read(&src, models, what, &rules))?
    } else {
        (props::StaticProps::default(), Vec::new())
    };
    work.add(1);
    let (prop_tris, occluders) = if shadows {
        runner.par(|| {
            static_props.occluders(
                opts.props.polys,
                opts.raytracing.is_none(),
                &rules,
                models,
                &props::lamp_origins(&entities),
                &mut prop_lines,
            )
        })
    } else {
        (Vec::new(), props::Occluders::default())
    };
    work.add(1);
    phases.mark("static prop models");
    for l in &prop_lines {
        log(l);
    }
    if !shadows {
        log("static props cast no shadow (-nostaticpropshadows)");
    } else if static_props.len() > 0 {
        log(&format!("{} static props: {} shadow triangles", static_props.len(), prop_tris.len()));
    }
    let no_shadow_disps = map.disps.iter().filter(|d| d.no_shadow).count();
    if opts.no_disp_shadows {
        log("displacements cast no shadow (-nodispshadows)");
    } else if no_shadow_disps > 0 {
        log(&format!("{no_shadow_disps} displacement(s) cast no shadow (their cast shadows option is off)"));
    }
    let rt_prop_tris = if opts.raytracing.is_some() { prop_tris.clone() } else { Vec::new() };
    let (shadow, _) = runner.par(|| surface::shadow_scene(&map, &all, prop_tris, !opts.no_disp_shadows));
    phases.mark("shadow tree");
    work.add(1);
    let (surf, surf_info) = runner.par(|| surface::surface_scene(&map, &all, &lit_index));
    let (water, water_reflectivity) = surface::water_scene(&map);
    phases.mark("surface tree");
    work.add(1);
    let blockers = runner.par(|| surface::blocker_scene(&map));
    phases.mark("blocker tree");
    work.add(1);
    let faces: Vec<surface::LitFace> = all.into_iter().flatten().collect();
    let sky_clusters = surface::sky_clusters(&map);
    let luxels: usize = faces.iter().map(|f| f.luxels()).sum();
    if luxels > 1 << 26 {
        return Err(format!("{luxels} luxels: the lightmap sizes of the faces are broken"));
    }
    let names: Vec<&str> = passes.iter().map(|h| if *h { "HDR" } else { "LDR" }).collect();
    log(&format!(
        "{} faces, {} with lightmaps ({luxels} luxels), {} lights, {} shadow triangles, passes: {}",
        map.faces.len(),
        faces.len(),
        lights.list.len(),
        shadow.len(),
        names.join(", ")
    ));
    if styled {
        log("named lights got switchable light styles (32 and up)");
    }
    log(&format!("scene built in {} ms", ms(t)));
    stage(report, "scene", t);
    report.passes = names.iter().map(|n| (*n).to_owned()).collect();

    let (cameras, camera_areas) =
        if opts.no_skybox_recurse { (Vec::new(), Vec::new()) } else { bake::sky_cameras(&map) };
    let detail_objects = detail::count(&src);
    let prop_lighting = opts.props.lighting && static_props.len() > 0;
    let mut plan = vec![Stage::Scene, Stage::Direct];
    if opts.raytracing.is_some() {
        plan.push(Stage::Bounces);
    } else if opts.bounces > 0 {
        plan.extend([Stage::BounceRays, Stage::Bounces]);
    }
    if opts.ao.is_some() && opts.raytracing.is_none() {
        plan.push(Stage::AmbientOcclusion);
    }
    plan.push(Stage::LeafAmbient);
    if detail_objects > 0 {
        plan.push(Stage::DetailProps);
    }
    if prop_lighting {
        plan.push(Stage::StaticProps);
    }
    plan.push(Stage::Write);
    work.plan(&plan);
    work.set_raytracing(opts.raytracing.is_some());
    log(&format!("Lighting stages: {}", plan[1..].iter().map(|s| s.name()).collect::<Vec<_>>().join(", ")));
    let ctx = bake::Ctx {
        map: &map,
        faces: &faces,
        shadow: &shadow,
        surf: &surf,
        surf_info: &surf_info,
        lights: &lights,
        passes: passes.len(),
        params,
        light_rows: bake::Ctx::rows(&map, &lights, &sky_clusters),
        sky_dirs: bake::sphere_dirs(params.sky_dirs),
        sun_dirs: bake::sphere_dirs(params.sun_samples.max(1)),
        cameras,
        camera_areas,
        props: &occluders,
        blockers: &blockers,
        work,
        bounce_budget: opts.bounce_budget,
        bounce_tile_budget,
        water: &water,
        water_reflectivity,
        dispchop: disp::chop_or_default(opts.texlights.dispchop),
        ao: match &opts.raytracing {
            None => opts.ao.as_ref().map(|o| ao::Ao::new(o, opts.quality, &map)),
            Some(rt) => raytrace::prop_ao(rt).map(|o| {
                let mut a = ao::Ao::new(&o, opts.quality, &map);
                a.soft_only = true;
                a
            }),
        },
    };
    if let Some(shade) = runner.par(|| ctx.skybox_shade()) {
        if shade.worth_a_warning() {
            log(&skybox_warning(&shade));
        } else {
            log(&format!(
                "3D skybox: it hides the sun from {:.0}% of the sunlit surfaces ({} samples)",
                shade.fraction() * 100.0,
                shade.sunlit
            ));
        }
    }
    let t = Instant::now();
    let mut fx_out = raytrace::effects::EffectOutput::default();
    let mut light: Vec<bake::FaceLight> = if let Some(rt) = &opts.raytracing {
        let (l, fx) = raytrace::bake_lightmaps(
            &ctx,
            &faces,
            &rt_prop_tris,
            &occluders,
            &src,
            rt_materials.unwrap_or_default(),
            rt,
            luxel_detail,
            opts,
            &entities,
            log,
        )?;
        fx_out = fx;
        drop(rt_prop_tris);
        phases.mark("ray tracing");
        stage(report, "ray tracing", t);
        l
    } else {
        classic_light(&ctx, &faces, opts, runner, log, report, &mut phases, luxels)?
    };
    if let Some(occlusion) = ctx.ao.as_ref().filter(|_| opts.raytracing.is_none()) {
        let t = Instant::now();
        work.begin(Stage::AmbientOcclusion, luxels as u64);
        let terms = runner.par(|| ao::face_terms(&ctx, occlusion, &faces));
        runner.par(|| ao::apply(&faces, &mut light, &terms, occlusion));
        phases.mark("ambient occlusion");
        log(&ao::summary(occlusion, ms(t)));
        stage(report, "ambient occlusion", t);
    }
    runner.par(|| bake::fill_dark(&faces, &mut light));
    runner.par(|| bake::stitch(&faces, &mut light));
    phases.mark("seams");

    if !faces.is_empty() {
        for (pass, &hdr) in passes.iter().enumerate() {
            let black = faces.iter().zip(&light).all(|(face, values)| {
                let start = values.index(pass, 0, 0, face.luxels());
                let end = start + values.styles.len() * values.normals * face.luxels();
                face.minlight <= 0.0 && values.values[start..end].iter().all(|value| value.max_element() <= 0.0)
            });
            if black {
                log(&format!(
                    "Warning: {} lightmaps are entirely black. Check the map's light entities, light_environment, sky openings and HDR brightness scales. Missing reflection cubemaps do not turn off baked lighting.",
                    if hdr { "HDR" } else { "LDR" }
                ));
            }
        }
    }

    let t = Instant::now();
    work.begin(Stage::LeafAmbient, map.leafs.len() as u64);
    let average: Vec<Vec<glam::Vec3A>> = runner.par(|| {
        faces
            .par_iter()
            .zip(&light)
            .map(|(f, l)| {
                let lux = f.luxels();
                let mut finished = Vec::with_capacity(lux);
                (0..passes.len())
                    .map(|p| {
                        finished.clear();
                        finished.extend(
                            l.values[l.index(p, 0, 0, lux)..l.index(p, 0, 0, lux) + lux]
                                .iter()
                                .map(|v| output::finish(glam::Vec3A::from(*v), f.minlight)),
                        );
                        output::median(&finished)
                    })
                    .collect()
            })
            .collect()
    });
    let colors = ambient::FaceColors { light: &light, average };
    let ambient = runner.par(|| ambient::leaf_ambient(&ctx, &colors));
    phases.mark("leaf ambient");
    let probes = opts.probes.as_ref().and_then(|po| runner.par(|| ambient::probe_volume(&ctx, &colors, po)));
    if probes.is_some() {
        phases.mark("light probes");
    }
    if let Some(v) = &probes {
        log(&format!("light probes: {} cells of {} units", v.cell_count(), v.spacing));
    }
    let samples: usize = ambient.first().map_or(0, |a| a.1.len() / 28);
    log(&format!("leaf ambient: {samples} samples in {} ms", ms(t)));
    stage(report, "leaf ambient", t);
    let t = Instant::now();
    let detail = runner.par(|| detail::light(&src, &ctx, &light, models, &passes))?;
    if let Some((_, n)) = &detail {
        phases.mark("detail props");
        log(&format!("detail props: {n} lit in {} ms", ms(t)));
        stage(report, "detail props", t);
        report.detail_lit = *n;
    }
    let mut games = detail.map(|(g, _)| g);
    if opts.props.ignore_walls {
        let mut all = match games.take() {
            Some(g) => Some(g),
            None => src.game_lumps().ok(),
        };
        if let Some(g) = all.as_mut() {
            let moved = props::walls::move_lighting_origins(g, &map, models)?;
            log(&format!("-propsinwalls: the lighting origin of {moved} static props moved out of the walls"));
        }
        games = all;
    }
    let t = Instant::now();
    let prop_files = if opts.props.lighting && static_props.len() > 0 {
        let bounced = opts.bounces > 0;
        let (files, n, vertices) =
            runner.par(|| props::light(&ctx, &light, &static_props, &opts.props, bounced, &passes, &|| false));
        log(&format!("static props: {n} with vertex lighting ({vertices} vertices) in {} ms", ms(t)));
        stage(report, "static prop vertex lighting", t);
        phases.mark("static props");
        report.props_vertex_lit = n;
        files
    } else {
        Vec::new()
    };
    let mut prop_files = prop_files;
    prop_files.extend(std::mem::take(&mut fx_out.files));
    let pak = if prop_files.is_empty() { None } else { Some(props::add_to_pak(&src, prop_files)?) };
    let map_flags = props::map_flags(
        &src.lump(lump::MAP_FLAGS).map(|c| c.into_owned()).unwrap_or_default(),
        opts.props.lighting,
        &passes,
    );

    let t = Instant::now();
    work.begin(Stage::Write, 1);
    let leaf_flags = {
        let raw = src.lump(lump::LEAFS).map(|c| c.into_owned()).unwrap_or_default();
        let size = if src.lump_info(lump::LEAFS).map_or(1, |l| l.version) == 0 { 56 } else { 32 };
        let sees_sky = |l: &data::Leaf| {
            let center = Vec3A::new(
                ((l.mins[0] + l.maxs[0]) * 0.5) as f32,
                ((l.mins[1] + l.maxs[1]) * 0.5) as f32,
                ((l.mins[2] + l.maxs[2]) * 0.5) as f32,
            );
            let mut seen = SkySeen::default();
            for n in &detail::ANORMS {
                match ctx.trace_sky_kind(center, -Vec3A::from_array(*n)) {
                    Some(false) => {
                        seen.sky3d = true;
                        break;
                    }
                    Some(true) => seen.sky2d = true,
                    None => {}
                }
            }
            seen
        };
        (
            runner.par(|| leaf_sky_flags(&raw, size, &map, &sees_sky)),
            src.lump_info(lump::LEAFS).map_or(1, |l| l.version),
        )
    };
    let sun_alpha: Option<Vec<Vec<[u8; 4]>>> = opts.lightmap_alpha.then(|| {
        use rayon::prelude::*;
        runner.par(|| faces.par_iter().map(|f| ctx.sun_alpha(f)).collect())
    });
    drop(colors);
    drop(ctx);
    drop((shadow, surf, surf_info, blockers, occluders, static_props));
    let layout = output::layout_with(&faces, &light, sun_alpha.is_some());
    lightmap_room(layout.size as u64, hp_bsp::limits::LIGHTING.max_in(opts.limits))?;
    let faces_lump = output::patch_faces(&map.faces_raw, &layout);
    let raw = |i: usize| src.lump(i).map(|c| c.into_owned()).unwrap_or_default();
    let (vert_normals, vert_indices) =
        crate::emit::vertex_normals(&raw(lump::PLANES), &raw(lump::FACES), &raw(lump::SURFEDGES), &raw(lump::EDGES));
    let texinfo_lump = (!emission.light_texinfos.is_empty()).then(|| {
        let mut texinfo = raw(lump::TEXINFO);
        for &t in &emission.light_texinfos {
            if let Some(b) = texinfo.get_mut(t * 72 + 64..t * 72 + 68) {
                let flags = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) | crate::materials::surf::LIGHT;
                b.copy_from_slice(&flags.to_le_bytes());
            }
        }
        (texinfo, src.lump_info(lump::TEXINFO).map_or(0, |l| l.version))
    });
    let dispinfo_lump = crate::disp::strip_no_shadow(&raw(lump::DISPINFO))
        .map(|d| (d, src.lump_info(lump::DISPINFO).map_or(0, |l| l.version)));
    let mut edit = src.edit();
    let fail = |e: hp_bsp::BspError| e.to_string();
    edit.replace_lump_with_version(lump::VERTNORMALS, vert_normals, 0).map_err(fail)?;
    edit.replace_lump_with_version(lump::VERTNORMALINDICES, vert_indices, 0).map_err(fail)?;
    if let Some((texinfo, version)) = texinfo_lump {
        edit.replace_lump_with_version(lump::TEXINFO, texinfo, version).map_err(fail)?;
    }
    let (leafs, leafs_version) = leaf_flags;
    edit.replace_lump_with_version(lump::LEAFS, leafs, leafs_version).map_err(fail)?;
    for (p, &hdr) in passes.iter().enumerate() {
        let data = runner.par(|| output::lighting_with(&faces, &light, &layout, p, sun_alpha.as_deref()));
        let (faces_i, light_i, wl_i, idx_i, amb_i) = if hdr {
            (lump::FACES_HDR, lump::LIGHTING_HDR, 54, lump::LEAF_AMBIENT_INDEX_HDR, lump::LEAF_AMBIENT_LIGHTING_HDR)
        } else {
            (lump::FACES, lump::LIGHTING, 15, lump::LEAF_AMBIENT_INDEX, lump::LEAF_AMBIENT_LIGHTING)
        };
        let faces_version = if map.faces_version == 0 { 1 } else { map.faces_version };
        edit.replace_lump_with_version(faces_i, faces_lump.clone(), faces_version).map_err(fail)?;
        edit.replace_lump_with_version(light_i, data, 1).map_err(fail)?;
        let records = lights::worldlights(&lights, p);
        let records = if worldlights_version >= 1 { hp_bsp::format::worldlights_v0_to_v1(&records) } else { records };
        edit.replace_lump_with_version(wl_i, records, worldlights_version).map_err(fail)?;
        let (index, samples) = ambient.get(p).cloned().unwrap_or_default();
        edit.replace_lump_with_version(idx_i, index, 0).map_err(fail)?;
        edit.replace_lump_with_version(amb_i, samples, 1).map_err(fail)?;
    }
    drop((light, faces));
    if let [only] = passes[..] {
        let (index, samples) = ambient.first().cloned().unwrap_or_default();
        let (idx_i, amb_i) = if only {
            (lump::LEAF_AMBIENT_INDEX, lump::LEAF_AMBIENT_LIGHTING)
        } else {
            (lump::LEAF_AMBIENT_INDEX_HDR, lump::LEAF_AMBIENT_LIGHTING_HDR)
        };
        edit.replace_lump_with_version(idx_i, index, 0).map_err(fail)?;
        edit.replace_lump_with_version(amb_i, samples, 1).map_err(fail)?;
    }
    if styled || !fx_out.entities.is_empty() {
        let mut all = entities.clone();
        all.extend(std::mem::take(&mut fx_out.entities));
        edit.set_entities(&all).map_err(fail)?;
    }
    if let Some(games) = games {
        edit.set_game_lumps(games);
    }
    if let Some(v) = &probes {
        edit.replace_lump_with_version(hp_light::probes::LUMP, v.encode(), 0).map_err(fail)?;
    }
    edit.replace_lump_with_version(lump::MAP_FLAGS, map_flags, 0).map_err(fail)?;
    if let Some(pak) = pak {
        edit.set_pakfile(pak).map_err(fail)?;
    }
    if let Some((d, version)) = dispinfo_lump {
        edit.replace_lump_with_version(lump::DISPINFO, d, version).map_err(fail)?;
    }
    let out = edit.to_vec().map_err(fail)?;
    let out = if opts.builds_cubemaps() {
        let (seed, fine) = opts.cubemap_quality();
        raytrace::reflections::bake(out, game_models, seed, fine, opts.cubemap_size, log)?
    } else {
        out
    };
    work.finish();
    stage(report, "write", t);
    phases.mark("write");
    log(&phases.line());
    log(&format!("lighting: {} bytes per pass, done in {} ms", layout.size, ms(start)));
    if opts.raytracing.is_some() {
        let most = hp_bsp::limits::LIGHTING.max_in(opts.limits);
        log(&format!(
            "lighting lump: {} KB per pass, {:.3}% of the engine limit ({} MB){}",
            layout.size / 1024,
            layout.size as f64 * 100.0 / most as f64,
            most >> 20,
            if opts.raytracing.as_ref().is_some_and(|r| r.quality == RtQuality::Optimal) {
                format!(
                    ", {:.0}% of the Optimal budget ({} MB)",
                    layout.size as f64 * 100.0 / raytrace::OPTIMAL_LIGHTING_BUDGET as f64,
                    raytrace::OPTIMAL_LIGHTING_BUDGET >> 20
                )
            } else {
                String::new()
            }
        ));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn classic_light(
    ctx: &bake::Ctx<'_>,
    faces: &[surface::LitFace],
    opts: &RadOptions,
    runner: &Runner<'_>,
    log: &mut dyn FnMut(&str),
    report: &mut crate::stats::RadReport,
    phases: &mut Phases,
    luxels: usize,
) -> Result<Vec<bake::FaceLight>, String> {
    let work = ctx.work;
    work.begin(progress::Stage::Direct, luxels as u64);
    let t = Instant::now();
    let mut light: Vec<bake::FaceLight> = runner.par(|| {
        faces
            .par_iter()
            .map(|f| {
                let l = ctx.direct(f);
                work.add(f.luxels() as u64);
                l
            })
            .collect()
    });
    runner.par(|| bake::fill_dark(faces, &mut light));
    phases.mark("direct light");
    runner.par(|| disp::radial(ctx, &mut light));
    phases.mark("displacement blend");
    log(&format!("direct light in {} ms", ms(t)));
    stage(report, "direct light", t);
    let t = Instant::now();
    {
        let unbounced = (opts.bounces > 0).then(|| runner.par(|| disp::before_bounce(ctx, &light))).flatten();
        phases.mark("displacement bounce blend");
        let mut lines = Vec::new();
        let (gather, _) = runner.par(|| ctx.bounce(&mut light, opts.bounces, &mut |l| lines.push(l.to_owned())))?;
        if opts.bounces > 0 {
            phases.split("bounce rays", gather, "bounce passes");
        }
        for l in &lines {
            log(l);
        }
        report.bounces = lines.iter().filter(|l| l.starts_with("Bounce #")).count() as u32;
        if let Some(saved) = unbounced {
            runner.par(|| disp::after_bounce(ctx, &mut light, saved));
            phases.mark("displacement bounce blend");
        }
    }
    if opts.bounces > 0 {
        log(&format!("bounced light in {} ms", ms(t)));
        stage(report, "bounced light", t);
    }
    Ok(light)
}

fn lightmap_room(size: u64, most: u64) -> Result<(), String> {
    if size <= most {
        return Ok(());
    }
    Err(format!(
        "{} bytes of lightmaps per pass: a face can only point {most} bytes into the lightmaps, the game cannot load \
             this map; raise the lightmap scale of large faces",
        size
    ))
}

const LEAF_FLAGS_SKY: u16 = 0x01;
const LEAF_FLAGS_RADIAL: u16 = 0x02;
const LEAF_FLAGS_SKY2D: u16 = 0x04;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SkySeen {
    sky3d: bool,
    sky2d: bool,
}

fn leaf_sky_flags(
    raw: &[u8],
    size: usize,
    map: &data::MapData,
    sees_sky: &(dyn Fn(&data::Leaf) -> SkySeen + Sync),
) -> Vec<u8> {
    let mut out = raw.to_vec();
    let n = map.leafs.len().min(raw.len() / size);
    let get = |out: &[u8], i: usize| u16::from_le_bytes([out[i * size + 6], out[i * size + 7]]);
    let flags_of = |v: u16| v >> 9;
    let set = |out: &mut [u8], i: usize, flags: u16| {
        let v = (get(out, i) & 0x1ff) | (flags << 9);
        out[i * size + 6..i * size + 8].copy_from_slice(&v.to_le_bytes());
    };
    for i in 0..n {
        let leaf = &map.leafs[i];
        let mut f = flags_of(get(&out, i)) & !(LEAF_FLAGS_SKY | LEAF_FLAGS_SKY2D);
        for k in leaf.first_face..leaf.first_face + leaf.num_faces {
            let Some(face) = map.leaffaces.get(k).and_then(|x| map.faces.get(usize::from(*x))) else { continue };
            let flags = map.face_flags(face);
            if flags & surf::SKY != 0 {
                f |= if flags & surf::SKY2D != 0 { LEAF_FLAGS_SKY2D } else { LEAF_FLAGS_SKY };
                break;
            }
        }
        set(&mut out, i, f);
    }
    let sees = |from: i32, to: i32| {
        if to < 0 {
            return true;
        }
        map.vis.row(from).is_none_or(|r| r.get(to as usize >> 3).is_none_or(|b| b & (1 << (to & 7)) != 0))
    };
    let sky_leafs: Vec<(usize, u16, i32)> = (0..n)
        .map(|k| (k, flags_of(get(&out, k)), map.leafs[k].cluster))
        .filter(|(_, f, _)| f & (LEAF_FLAGS_SKY | LEAF_FLAGS_SKY2D) != 0)
        .collect();
    let scan = |i: usize, cluster: i32| {
        let (mut sky3d, mut sky2d) = (false, false);
        for &(k, f, c) in &sky_leafs {
            if k == i || !sees(cluster, c) {
                continue;
            }
            if f & LEAF_FLAGS_SKY2D != 0 {
                sky2d = true;
            }
            if f & LEAF_FLAGS_SKY != 0 {
                sky3d = true;
                break;
            }
        }
        (sky3d, sky2d)
    };
    let mut by_cluster: std::collections::HashMap<i32, (bool, bool)> = std::collections::HashMap::new();
    let (mut bits3d, mut bits2d) = (vec![false; n], vec![false; n]);
    for i in 0..n {
        let leaf = &map.leafs[i];
        let own = flags_of(get(&out, i));
        if own & LEAF_FLAGS_SKY != 0 || leaf.contents & contents::SOLID as i32 != 0 {
            continue;
        }
        let (sky3d, sky2d) = if own & LEAF_FLAGS_SKY2D != 0 {
            scan(i, leaf.cluster)
        } else {
            *by_cluster.entry(leaf.cluster).or_insert_with(|| scan(usize::MAX, leaf.cluster))
        };
        bits3d[i] = sky3d;
        bits2d[i] = sky2d;
    }
    let traced: Vec<SkySeen> = (0..n)
        .into_par_iter()
        .map(|i| {
            let leaf = &map.leafs[i];
            let f = flags_of(get(&out, i));
            let open = f & LEAF_FLAGS_SKY == 0 && leaf.contents & contents::SOLID as i32 == 0;
            if open && !bits3d[i] && f & LEAF_FLAGS_RADIAL != 0 { sees_sky(leaf) } else { SkySeen::default() }
        })
        .collect();
    for i in 0..n {
        let leaf = &map.leafs[i];
        let mut f = flags_of(get(&out, i));
        if f & LEAF_FLAGS_SKY != 0 || leaf.contents & contents::SOLID as i32 != 0 {
            continue;
        }
        if bits2d[i] {
            f |= LEAF_FLAGS_SKY2D;
        }
        if bits3d[i] {
            f = (f | LEAF_FLAGS_SKY) & !LEAF_FLAGS_SKY2D;
        } else if f & LEAF_FLAGS_RADIAL != 0 {
            let seen = traced[i];
            if seen.sky3d {
                f = (f | LEAF_FLAGS_SKY) & !LEAF_FLAGS_SKY2D;
            } else if seen.sky2d {
                f |= LEAF_FLAGS_SKY2D;
            }
        }
        set(&mut out, i, f);
    }
    out
}
