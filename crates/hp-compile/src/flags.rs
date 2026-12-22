use crate::plan::{BspMode, Lighting, RadMode, StepKind, VisMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagInfo {
    pub step: StepKind,
    pub flag: &'static str,
    pub value: bool,
    pub english: &'static str,
}

impl FlagInfo {
    pub fn value_count(&self) -> usize {
        if self.flag.eq_ignore_ascii_case("-trace") { 2 } else { usize::from(self.value) }
    }

    pub fn group(&self) -> FlagGroup {
        flag_group(self.step, self.flag)
    }

    pub fn managed_by(&self) -> Option<ManagedBy> {
        managed_by(self.step, self.flag)
    }

    pub fn key(&self) -> String {
        self.flag.trim_start_matches('-').to_ascii_lowercase()
    }
}

const fn info(step: StepKind, flag: &'static str, value: bool, english: &'static str) -> FlagInfo {
    FlagInfo { step, flag, value, english }
}

pub const FLAGS: &[FlagInfo] = &[
    info(
        StepKind::Bsp,
        "-rtautocubemaps",
        false,
        "Hammer Pro option written by the ray tracing automatic cubemaps: when the map has no env_cubemap, env_cubemap entities are placed and sized in the compiled map (never in the VMF), and the automatic cubemap sizing is on.",
    ),
    info(StepKind::Bsp, "-vis", false, "Compute the full visibility: the map renders fast in game."),
    info(StepKind::Bsp, "-fastvis", false, "Quick coarse visibility: much faster to compile, slower to render."),
    info(
        StepKind::Bsp,
        "-leaktest",
        false,
        "Stop when the map leaks: no BSP is written and no time is wasted on the lighting.",
    ),
    info(
        StepKind::Bsp,
        "-onlyents",
        false,
        "Only update the entities of the previous BSP (seconds): geometry, visibility and lighting are kept.",
    ),
    info(
        StepKind::Bsp,
        "-onlyprops",
        false,
        "Only update the static props and detail props of the previous BSP: geometry, visibility and lighting are kept.",
    ),
    info(
        StepKind::Bsp,
        "-game",
        true,
        "Game folder whose materials, models and lights.rad (texture lights) the compiler reads.",
    ),
    info(StepKind::Bsp, "-gmod", true, "Garry's Mod folder whose content the compiler mounts."),
    info(StepKind::Bsp, "-threads", true, "Number of processor threads to use."),
    info(
        StepKind::Bsp,
        "-nodetail",
        false,
        "Leave out every detail brush (func_detail): what is left is what cuts the visibility.",
    ),
    info(StepKind::Bsp, "-nowater", false, "Leave out the water brushes."),
    info(
        StepKind::Bsp,
        "-fulldetail",
        false,
        "Detail brushes become normal brushes: they cut the visibility too (slower vis).",
    ),
    info(
        StepKind::Bsp,
        "-forceskyvis",
        false,
        "Compute the visibility inside the 3D skybox too (it is one cluster by default).",
    ),
    info(StepKind::Bsp, "-micro", true, "Brushes smaller than this volume get a microbrush warning (default 1)."),
    info(
        StepKind::Bsp,
        "-luxelscale",
        true,
        "Scale every lightmap scale by this factor (2 halves the lightmap resolution).",
    ),
    info(StepKind::Bsp, "-minluxelscale", true, "No lightmap scale below this value (default 1)."),
    info(
        StepKind::Bsp,
        "-defaultluxelsize",
        true,
        "Lightmap scale of the faces whose lightmap scale is 0 (default 16).",
    ),
    info(
        StepKind::Bsp,
        "-maxlightmapdim",
        true,
        "Largest lightmap of a face in luxels (default 32, at most 125): bigger faces are cut less.",
    ),
    info(StepKind::Bsp, "-bumpall", false, "Every lit surface gets bumped lightmaps (bigger lighting data)."),
    info(StepKind::Bsp, "-lightifmissing", false, "Surfaces with missing or unlit materials get a lightmap anyway."),
    info(StepKind::Bsp, "-nodrawtriggers", false, "Trigger textures are not drawn at all (smaller map)."),
    info(
        StepKind::Bsp,
        "-AllowDynamicPropsAsStatic",
        false,
        "Keep prop_static props whose model has physics properties (prop_data) instead of deleting them.",
    ),
    info(StepKind::Bsp, "-replacematerials", false, "Replace materials as listed in cfg/materialsub.cfg of the game."),
    info(StepKind::Bsp, "-keepstalezip", false, "Keep the files packed in the previous BSP (the rest is rebuilt)."),
    info(StepKind::Bsp, "-embed", true, "Folder added to the content and packed whole into the BSP."),
    info(StepKind::Bsp, "-low", false, "Run at idle priority: the computer stays responsive."),
    info(StepKind::Bsp, "-nomerge", false, "Debug: do not merge the faces cut by the BSP back together."),
    info(StepKind::Bsp, "-nosubdiv", false, "Debug: do not cut the faces for their lightmaps (large faces fail)."),
    info(StepKind::Bsp, "-notjunc", false, "Debug: do not fix the T-junctions (small cracks may show)."),
    info(StepKind::Bsp, "-noprune", false, "Debug: do not merge the solid nodes of the BSP tree."),
    info(
        StepKind::Bsp,
        "-novirtualmesh",
        false,
        "Displacement collision as triangle soups instead of the virtual terrain mesh.",
    ),
    info(
        StepKind::Bsp,
        "-blocksize",
        true,
        "Size of the blocks the world is cut in before its brushes split it (default 1024; 0 = no blocks, else 128 to 32768): bigger blocks or 0 cut fewer faces and leaves (fewer planes and vertices).",
    ),
    info(
        StepKind::Bsp,
        "-propdebug",
        false,
        "List in the compile log every prop whose model misbehaves (missing or broken model, no collision model, bad skin or body group, outside the world, not a static prop, too many vertices for the prop lighting), with its entity, model and position.",
    ),
    info(
        StepKind::Bsp,
        "-cullverts",
        false,
        "Optimization: fewer vertices (often 30 to 50 percent less) with the same look: faces are cut for their lightmaps only at the game's real lightmap limit, vertices on straight edges no face needs are dropped, the original faces reuse the vertices of the drawn faces, unused vertices go and brush entities share vertices with the world.",
    ),
    info(
        StepKind::Bsp,
        "-culltjunc",
        false,
        "Optimization: T-junction vertices are only added where another drawn face really continues along the same edge (none from nodraw, skip or hint faces, no fixing of faces that are never drawn): fewer edges, still no cracks.",
    ),
    info(
        StepKind::Bsp,
        "-cullbrushes",
        false,
        "Optimization: leaves out the brushes that change nothing: exact duplicates, brushes inside another brush, flat brushes, solid brushes no playable space can see (buried or in the void), and merges side by side nodraw boxes. Collision, sealing, lighting and the look stay the same.",
    ),
    info(StepKind::Bsp, "-noaddons", false, "Do not mount the folder addons of garrysmod/addons."),
    info(StepKind::Bsp, "-wsaddons", false, "Also mount the subscribed workshop items (Valve's VBSP does not)."),
    info(StepKind::Bsp, "-nowsaddons", false, "Mount neither the folder addons nor the workshop items."),
    info(
        StepKind::Bsp,
        "-serveraddons",
        false,
        "Also mount the content downloaded from servers (garrysmod/download and garrysmod/cache/workshop; Valve's VBSP does not).",
    ),
    info(StepKind::Bsp, "-dxlevel", true, "Drop the entities whose mindxlevel/maxdxlevel exclude this DirectX level."),
    info(
        StepKind::Bsp,
        "-radius_override",
        true,
        "Visibility radius: clusters farther apart never see each other, whatever the fog.",
    ),
    info(StepKind::Bsp, "-nosort", false, "Visibility without sorting the portals first (same result)."),
    info(StepKind::Bsp, "-trace", true, "Write the line of sight between two clusters (cluster numbers) to <map>.lin."),
    info(StepKind::Bsp, "-verbose", false, "Print the options of the compile."),
    info(
        StepKind::Bsp,
        "-autolightmapscale",
        false,
        "Automatic lightmap scale: coarser on faces never seen up close (high ceilings, roof undersides, the 3D skybox), finer only near walkable areas and lights; scales set by the mapper are kept.",
    ),
    info(
        StepKind::Bsp,
        "-cleanpak",
        false,
        "Remove the files of the pakfile the map does not use (not referenced by the map, its materials, models, sounds or particles) and compress the pakfile with LZMA.",
    ),
    info(
        StepKind::Bsp,
        "-parallaxcubemaps",
        false,
        "Parallax corrected cubemaps: reflective world faces get a box projected reflection drawn by a shader packed in the map (the reflection lines up with the room like in CS:GO), each env_cubemap gets the box of its room.",
    ),
    info(
        StepKind::Bsp,
        "-parallaxdepth",
        false,
        "Depth corrected parallax cubemaps (turns on -parallaxcubemaps): each env_cubemap also gets a distance map rendered when the cubemaps are built, and the shader follows it, so furniture, pillars, static and dynamic props in the room reflect at their real place instead of being flattened on the walls of the box.",
    ),
    info(
        StepKind::Bsp,
        "-autocubemaps",
        false,
        "Pick the size of each env_cubemap left at the default size from the area it reflects, and remove the cubemaps no face or prop uses.",
    ),
    info(
        StepKind::Bsp,
        "-mergestaticprops",
        false,
        "Hammer Pro option: nearby prop_static props with the same model or materials, skin and lighting keys are combined at compile time into one static model per room area (fewer draw calls, culling kept). The VMF is not changed; the models are built with the model compiler (studiomdl) and packed into the BSP. Off by default, even in the Final preset.",
    ),
    info(
        StepKind::Bsp,
        "-autohints",
        false,
        "Hammer Pro option: the compile measures the hint brushes the optimizer suggests and adds only the ones that lower the visibility totals (the VMF is not changed). Slower: one extra compile with fast visibility per candidate, at most 3 minutes. Needs the visibility.",
    ),
    info(
        StepKind::Bsp,
        "-autofade",
        false,
        "Hammer Pro option: static props without fade distances get them from their size (small props fade earlier, at most 4000 units; big props and the 3D skybox are left alone), and detail props get a fade from their size when the map has no env_detail_controller.",
    ),
    info(
        StepKind::Bsp,
        "-autooccluders",
        false,
        "Hammer Pro option: big solid walls that hide many props get a func_occluder in the compile (conservative: straight box walls only, at most 16 unless -occludermax; the VMF is not changed).",
    ),
    info(
        StepKind::Bsp,
        "-autofadeskip",
        true,
        "Hammer Pro option: models -autofade never gives fade distances to, separated by ; (a path like models/props_c17/fence01a.mdl, a pattern like models/props_c17/* or a model file name like fence01a). A prop with the key hp_nofade 1 is skipped too.",
    ),
    info(
        StepKind::Bsp,
        "-occludermax",
        true,
        "Hammer Pro option: most func_occluder the automatic occluders may add (16 by default, 1 to 128). Each occluder costs the game a little time every frame, so more is not always faster.",
    ),
    info(
        StepKind::Bsp,
        "-mergemax",
        true,
        "Hammer Pro option: most merged models -mergestaticprops may build (96 by default, 1 to 1024). Very large maps with many static props can raise it; each group takes one more model compiler run.",
    ),
    info(
        StepKind::Bsp,
        "-mergenolod",
        false,
        "Hammer Pro option: the models -mergestaticprops builds keep their full detail at every distance, without automatic LOD levels. Use it when merged props look too simple from afar; the game draws more triangles.",
    ),
    info(
        StepKind::Bsp,
        "-terrainoccluders",
        false,
        "Hammer Pro option: with -autooccluders, also put func_occluder walls inside displacement mountains and hills, under their ridge, so props and buildings behind them are not drawn. Slower compile.",
    ),
    info(StepKind::Rad, "-ldr", false, "Standard dynamic range lighting only (fastest, what most players see)."),
    info(StepKind::Rad, "-hdr", false, "High dynamic range lighting only."),
    info(StepKind::Rad, "-both", false, "Standard and high dynamic range lighting (two passes, needed for release)."),
    info(StepKind::Rad, "-bounce", true, "Maximum number of light bounces: 1 is much faster, the default is 100."),
    info(StepKind::Rad, "-noextra", false, "No supersampling: harder, blockier shadow edges, faster."),
    info(
        StepKind::Rad,
        "-fast",
        false,
        "Quick preview: few rays, no supersampling, one ambient sample per leaf, much faster.",
    ),
    info(StepKind::Rad, "-final", false, "High quality sky and indirect lighting (more rays): slow."),
    info(
        StepKind::Rad,
        "-StaticPropLighting",
        false,
        "Bake the lighting of every static prop vertex (shadows and bounced light) instead of letting the game light props at run time.",
    ),
    info(
        StepKind::Rad,
        "-StaticPropPolys",
        false,
        "Static props cast shadows with the triangles they draw instead of their collision model (finer shadows, slower).",
    ),
    info(
        StepKind::Rad,
        "-textureshadows",
        false,
        "With -StaticPropPolys: alpha tested prop textures (leaves, fences) of models compiled with $casttextureshadows let light through.",
    ),
    info(StepKind::Rad, "-nossprops", false, "Static props never shadow themselves."),
    info(
        StepKind::Rad,
        "-nostaticpropshadows",
        false,
        "Hammer Pro option: static props cast no shadow at all (lightmaps, bounced light, detail props, ambient light, prop lighting); their shadow models are not even loaded, much faster on maps with many props.",
    ),
    info(
        StepKind::Rad,
        "-nodispshadows",
        false,
        "Hammer Pro option: displacements cast no shadow at all (they are still lit). One displacement can also be kept from casting shadows with the Cast shadows option of the displacement tool.",
    ),
    info(
        StepKind::Rad,
        "-nostylebounce",
        false,
        "Hammer Pro option: named (switchable) lights light only what they see directly, like Valve's VRAD. Without it their light also bounces, in their own light style, and switches with them.",
    ),
    info(
        StepKind::Rad,
        "-raytracing",
        false,
        "Hammer Pro option: bake the lighting with the physically based path tracer (GPU with a CPU fallback) instead of the classic radiosity. Optional value: draft, normal (default), final or optimal.",
    ),
    info(
        StepKind::Rad,
        "-rtquality",
        true,
        "Ray tracing quality: draft, normal (default), final or optimal (the compiler picks the best balance for the map and this computer).",
    ),
    info(
        StepKind::Rad,
        "-rtdevice",
        true,
        "Ray tracing device: auto (default, the GPU when there is one), gpu or cpu.",
    ),
    info(StepKind::Rad, "-rtseed", true, "Ray tracing random seed (default 0): the same seed gives the same result."),
    info(
        StepKind::Rad,
        "-rtsamples",
        true,
        "Ray tracing: smallest number of samples per luxel (default from the quality: 16, 64, 256).",
    ),
    info(
        StepKind::Rad,
        "-rtmaxsamples",
        true,
        "Ray tracing: largest number of samples per luxel where the noise stays high (default from the quality: 64, 256, 1024).",
    ),
    info(
        StepKind::Rad,
        "-rtbounces",
        true,
        "Ray tracing: number of light bounces (default from the quality: 3, 6, 12).",
    ),
    info(
        StepKind::Rad,
        "-rtthreshold",
        true,
        "Ray tracing: noise level under which a luxel stops taking samples (default from the quality: 0.08, 0.04, 0.02).",
    ),
    info(
        StepKind::Rad,
        "-rtlightsize",
        true,
        "Ray tracing: scale of the light sizes, bigger gives softer shadows (default 1).",
    ),
    info(
        StepKind::Rad,
        "-rtsunangle",
        true,
        "Ray tracing: angular size of the sun in degrees for soft sun shadows (default: the light_environment value).",
    ),
    info(
        StepKind::Rad,
        "-rtskysamples",
        true,
        "Ray tracing: sky dome samples per bounce (default from the quality: 1, 1, 2).",
    ),
    info(
        StepKind::Rad,
        "-rtdenoise",
        true,
        "Ray tracing: strength of the edge aware denoiser, 0 (off) to 4 (default 1).",
    ),
    info(
        StepKind::Rad,
        "-rtsupersample",
        true,
        "Ray tracing: sample points per luxel side, 1 to 8 (default from the quality: 2, 3, 4).",
    ),
    info(
        StepKind::Rad,
        "-rtnobump",
        false,
        "Ray tracing: no bumped lightmaps on normal mapped surfaces (smaller, flatter).",
    ),
    info(
        StepKind::Rad,
        "-rtpropsamples",
        true,
        "Ray tracing: rays per vertex for the static prop vertex lighting (default from the quality).",
    ),
    info(
        StepKind::Rad,
        "-rtchunk",
        true,
        "Ray tracing: luxels per GPU batch (default 0: automatic, sized so the driver never times out).",
    ),
    info(
        StepKind::Rad,
        "-rtluxels",
        true,
        "Ray tracing: lightmap detail, 1 to 4: luxels per face side multiplied, within the engine lightmap limit and 32 MB per pass (default from the quality: 1, 1, 2).",
    ),
    info(
        StepKind::Rad,
        "-rtlook",
        true,
        "Ray tracing: look, classic (authored falloff like VRAD) or cinematic (inverse square light pools, ceiling lamps shining down, richer bounce, contact shadows; default in final and optimal).",
    ),
    info(
        StepKind::Rad,
        "-rtlang",
        true,
        "Ray tracing: language of the messages in the log (en, fr, ru). Hammer Pro passes the language of the editor.",
    ),
    info(
        StepKind::Rad,
        "-rtao",
        false,
        "Ray tracing: bake ambient occlusion (default on): contact shadows in corners, under and at the base of static props, also in the prop vertex lighting.",
    ),
    info(StepKind::Rad, "-rtnoao", false, "Ray tracing: no baked ambient occlusion."),
    info(StepKind::Rad, "-rtaostrength", true, "Ray tracing: ambient occlusion strength, 0 to 1 (default 0.5)."),
    info(StepKind::Rad, "-rtaoradius", true, "Ray tracing: ambient occlusion radius in units, 4 to 1024 (default 48)."),
    info(
        StepKind::Rad,
        "-rtshafts",
        false,
        "Ray tracing: bake light shafts (default on): additive volumetric looking beams where the sun and strong spot cones pass through windows, doors and holes. No collision, no shadow, they fade with distance and view angle.",
    ),
    info(StepKind::Rad, "-rtnoshafts", false, "Ray tracing: no light shafts."),
    info(StepKind::Rad, "-rtshaftintensity", true, "Ray tracing: light shaft brightness, 0 to 8 (default 1)."),
    info(StepKind::Rad, "-rtshaftlength", true, "Ray tracing: light shaft length multiplier, 0.1 to 8 (default 1)."),
    info(StepKind::Rad, "-rtshaftsoftness", true, "Ray tracing: light shaft edge softness, 0 to 4 (default 1)."),
    info(StepKind::Rad, "-rtshaftwhite", false, "Ray tracing: white light shafts instead of the color of their light."),
    info(
        StepKind::Rad,
        "-rtshaftsource",
        true,
        "Ray tracing: lights that make shafts: sun or sun_and_spots (default, the sun and strong spot lights).",
    ),
    info(StepKind::Rad, "-rtshaftdust", false, "Ray tracing: dust motes drifting in the light shafts."),
    info(StepKind::Rad, "-rtglow", false, "Ray tracing: glow halos around strong lights (default off)."),
    info(StepKind::Rad, "-rtglowintensity", true, "Ray tracing: glow halo brightness, 0 to 8 (default 1)."),
    info(
        StepKind::Rad,
        "-rtnocubemaps",
        false,
        "Ray tracing: no automatic cubemap placement (by default env_cubemap entities are placed and sized for the new lighting when the map has none).",
    ),
    info(
        StepKind::Rad,
        "-rtgpushare",
        true,
        "Ray tracing: share of the graphics card the ray traced editor preview keeps, auto or 0.1 to 1 (auto: 0.6). A compile ignores it and uses the whole graphics card.",
    ),
    info(
        StepKind::Rad,
        "-rtreflections",
        false,
        "Ray tracing: build the cubemaps on compile (same as -buildcubemaps), at every quality (by default on with Final and Optimal).",
    ),
    info(
        StepKind::Rad,
        "-rtnoreflections",
        false,
        "Ray tracing: do not build the cubemaps on compile (same as -nobuildcubemaps; the cubemaps stay placeholders until buildcubemaps runs in game).",
    ),
    info(
        StepKind::Rad,
        "-buildcubemaps",
        false,
        "Build cubemaps on compile: render every env_cubemap and the default cubemap from the lit map and write them into the BSP like buildcubemaps, so reflections are right the first time the map loads.",
    ),
    info(
        StepKind::Rad,
        "-lightmapformat",
        true,
        "Like VRAD++: layout of the lighting lump. rgbe (default) writes the colours only; rgbeastyle3 adds after the colours of every light style a block of 4 bytes per luxel, how much of the sun reaches it (0 to 255) for the flat lightmap and for each of the three bump directions, for cascaded shadow map (CSM) addons that replace the baked sun with real time shadows.",
    ),
    info(
        StepKind::Rad,
        "-propalpha",
        false,
        "Like VRAD++: write in the alpha channel of the static prop vertex lighting how much of each vertex's light comes from the sun (0 to 255), for cascaded shadow map (CSM) addons that replace the baked sun with real time shadows. Needs -StaticPropLighting.",
    ),
    info(
        StepKind::Rad,
        "-propsinwalls",
        false,
        "Static props partly inside a wall, a func_detail or another prop keep their light: the hidden vertices take the light of the nearest visible part of the prop, and a prop whose lighting origin sits in a wall gets one in the open. Props that already use info_lighting are left alone.",
    ),
    info(
        StepKind::Rad,
        "-cubemapsize",
        true,
        "Size in pixels of every built cubemap (16 to 1024, rounded up to a power of two), for example 256. Without it each env_cubemap keeps its own size, 128 when left at the default.",
    ),
    info(
        StepKind::Rad,
        "-nobuildcubemaps",
        false,
        "Do not build the cubemaps on compile (they stay placeholders until buildcubemaps runs in game).",
    ),
    info(
        StepKind::Rad,
        "-rtnotonemap",
        false,
        "Ray tracing: no automatic tonemap hints (by default an env_tonemap_controller with sensible bloom and exposure for HDR is added when the map has none).",
    ),
    info(StepKind::Rad, "-rtcolorcorrection", false, "Ray tracing: subtle automatic color correction (default off)."),
    info(StepKind::Rad, "-threads", true, "Number of processor threads to use."),
    info(
        StepKind::Rad,
        "-game",
        true,
        "Game folder whose materials, models and lights.rad (texture lights) the compiler reads.",
    ),
    info(StepKind::Rad, "-gmod", true, "Garry's Mod folder whose content the compiler mounts."),
    info(
        StepKind::Rad,
        "-lights",
        true,
        "Extra texture light file, read after lights.rad and before the map's own .rad.",
    ),
    info(StepKind::Rad, "-chop", true, "Smallest texture light patch in luxels (default 4)."),
    info(StepKind::Rad, "-maxchop", true, "Largest texture light patch in luxels (default 4)."),
    info(
        StepKind::Rad,
        "-dispchop",
        true,
        "Patch size on displacements for texture lights and bounced light, in luxels (default 8).",
    ),
    info(StepKind::Rad, "-low", false, "Run at idle priority: the computer stays responsive."),
    info(
        StepKind::Rad,
        "-smooth",
        true,
        "Faces meeting at less than this angle in degrees get smooth shading across their edge (default 45).",
    ),
    info(
        StepKind::Rad,
        "-softsun",
        true,
        "Treat the sun as an area light this many degrees wide: softer shadow edges (0 to 5 is usual, default 0).",
    ),
    info(
        StepKind::Rad,
        "-extrasky",
        true,
        "Trace this many times more sky and indirect light rays (smoother ambient light, slower).",
    ),
    info(
        StepKind::Rad,
        "-luxeldensity",
        true,
        "Scale every lightmap resolution by this factor below 1 (coarser and faster lighting).",
    ),
    info(
        StepKind::Rad,
        "-staticpropsamplescale",
        true,
        "Scale the number of rays that light static prop vertices (with -StaticPropLighting).",
    ),
    info(
        StepKind::Rad,
        "-noskyboxrecurse",
        false,
        "The 3D skybox casts no shadow on the map and gets no light from it.",
    ),
    info(StepKind::Rad, "-fastambient", false, "Quicker, coarser ambient light of the props and dynamic objects."),
    info(
        StepKind::Rad,
        "-centersamples",
        false,
        "Accepted like VRAD: luxels are always sampled at their middle when it is open.",
    ),
    info(
        StepKind::Rad,
        "-StaticPropNormals",
        false,
        "Debug: static props show their vertex normals instead of their lighting.",
    ),
    info(
        StepKind::Rad,
        "-ao",
        false,
        "Hammer Pro option: bake ambient occlusion like VRAD++ (-ambientocclusion works too): corners, crevices and the ground under objects get darker. The lightmaps are multiplied by 1 - scale x (1 - AO). Off by default, even in the Final preset.",
    ),
    info(
        StepKind::Rad,
        "-aoradius",
        true,
        "With -ao: how far in units geometry darkens a surface (default 32). Scaled down in the 3D skybox by the sky_camera scale.",
    ),
    info(
        StepKind::Rad,
        "-aoscale",
        true,
        "With -ao: strength of the ambient occlusion, 0 (none) to 1 (full), default 0.5.",
    ),
    info(
        StepKind::Rad,
        "-aofacesamples",
        true,
        "With -ao: rays per luxel. Default 32, 16 with -fast, 64 with -final; a number given here is used as is.",
    ),
    info(
        StepKind::Rad,
        "-aopropsamples",
        true,
        "With -ao and -StaticPropLighting: rays per static prop vertex. Default 32, 16 with -fast, 64 with -final.",
    ),
    info(
        StepKind::Rad,
        "-aodebug",
        false,
        "Debug: the lightmaps (and baked prop vertex colors) show only the ambient occlusion term, white where open, dark in corners. Turns -ao on.",
    ),
];

pub fn flag_info(step: StepKind, flag: &str) -> Option<&'static FlagInfo> {
    FLAGS.iter().find(|f| f.step == step && f.flag.eq_ignore_ascii_case(flag))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FlagGroup {
    Managed,
    Quality,
    Speed,
    Geometry,
    Visibility,
    Lightmaps,
    Props,
    Lights,
    Content,
    Debug,
    Occlusion,
    Optimization,
    RayTracing,
}

pub const OPTIMIZATION_FLAGS: &[(StepKind, &str)] = &[
    (StepKind::Bsp, "-cullverts"),
    (StepKind::Bsp, "-culltjunc"),
    (StepKind::Bsp, "-cullbrushes"),
    (StepKind::Bsp, "-autolightmapscale"),
    (StepKind::Bsp, "-cleanpak"),
    (StepKind::Bsp, "-autocubemaps"),
    (StepKind::Bsp, "-mergestaticprops"),
    (StepKind::Bsp, "-autohints"),
    (StepKind::Bsp, "-autofade"),
    (StepKind::Bsp, "-autooccluders"),
    (StepKind::Bsp, "-terrainoccluders"),
];

impl FlagGroup {
    pub const ALL: [FlagGroup; 13] = [
        FlagGroup::Quality,
        FlagGroup::RayTracing,
        FlagGroup::Occlusion,
        FlagGroup::Speed,
        FlagGroup::Geometry,
        FlagGroup::Optimization,
        FlagGroup::Visibility,
        FlagGroup::Lightmaps,
        FlagGroup::Props,
        FlagGroup::Lights,
        FlagGroup::Content,
        FlagGroup::Debug,
        FlagGroup::Managed,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FlagGroup::Managed => "managed",
            FlagGroup::Quality => "quality",
            FlagGroup::Speed => "speed",
            FlagGroup::Geometry => "geometry",
            FlagGroup::Visibility => "visibility",
            FlagGroup::Lightmaps => "lightmaps",
            FlagGroup::Props => "props",
            FlagGroup::Lights => "lights",
            FlagGroup::Content => "content",
            FlagGroup::Debug => "debug",
            FlagGroup::Occlusion => "occlusion",
            FlagGroup::Optimization => "optimization",
            FlagGroup::RayTracing => "raytracing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ManagedBy {
    VisMode,
    BspMode,
    StopOnLeak,
    Threads,
    Lighting,
    Game,
    StaticPropShadows,
    RayTracing,
    Cubemaps,
}

impl ManagedBy {
    pub fn option(self) -> &'static str {
        match self {
            ManagedBy::VisMode => "vis_mode",
            ManagedBy::BspMode => "bsp_mode",
            ManagedBy::StopOnLeak => "stop_on_leak",
            ManagedBy::Threads => "threads",
            ManagedBy::Lighting => "lighting",
            ManagedBy::Game => "the game configuration (Settings > Game)",
            ManagedBy::StaticPropShadows => "static_prop_shadows",
            ManagedBy::RayTracing => "raytracing and the rt_ options",
            ManagedBy::Cubemaps => "build_cubemaps and parallax_cubemaps",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ManagedBy::VisMode => "vis_mode",
            ManagedBy::BspMode => "bsp_mode",
            ManagedBy::StopOnLeak => "stop_on_leak",
            ManagedBy::Threads => "threads",
            ManagedBy::Lighting => "lighting",
            ManagedBy::Game => "game",
            ManagedBy::StaticPropShadows => "static_prop_shadows",
            ManagedBy::RayTracing => "raytracing",
            ManagedBy::Cubemaps => "cubemaps",
        }
    }
}

pub fn managed_by(step: StepKind, flag: &str) -> Option<ManagedBy> {
    let f = flag.to_ascii_lowercase();
    let both = match f.as_str() {
        "-threads" => Some(ManagedBy::Threads),
        "-game" | "-gmod" => Some(ManagedBy::Game),
        _ => None,
    };
    both.or(match (step, f.as_str()) {
        (StepKind::Bsp, "-vis" | "-fastvis") => Some(ManagedBy::VisMode),
        (StepKind::Bsp, "-onlyents" | "-onlyprops") => Some(ManagedBy::BspMode),
        (StepKind::Bsp, "-leaktest") => Some(ManagedBy::StopOnLeak),
        (StepKind::Rad, "-ldr" | "-hdr" | "-both") => Some(ManagedBy::Lighting),
        (StepKind::Rad, "-nostaticpropshadows") => Some(ManagedBy::StaticPropShadows),
        (StepKind::Rad, f) if crate::raytracing::is_raytracing_flag(f) => Some(ManagedBy::RayTracing),
        (StepKind::Bsp, "-rtautocubemaps") => Some(ManagedBy::RayTracing),
        (StepKind::Bsp, "-parallaxcubemaps" | "-parallaxdepth")
        | (StepKind::Rad, "-buildcubemaps" | "-nobuildcubemaps" | "-cubemapsize") => Some(ManagedBy::Cubemaps),
        _ => None,
    })
}

pub fn flag_group(step: StepKind, flag: &str) -> FlagGroup {
    if (step == StepKind::Rad && crate::raytracing::is_raytracing_flag(flag))
        || (step == StepKind::Bsp && flag.eq_ignore_ascii_case(crate::raytracing::BSP_AUTO_CUBEMAPS))
    {
        return FlagGroup::RayTracing;
    }
    if managed_by(step, flag).is_some() {
        return FlagGroup::Managed;
    }
    if OPTIMIZATION_FLAGS.iter().any(|(s, f)| *s == step && f.eq_ignore_ascii_case(flag)) {
        return FlagGroup::Optimization;
    }
    match (step, flag.to_ascii_lowercase().as_str()) {
        (_, "-low") => FlagGroup::Speed,
        (
            StepKind::Bsp,
            "-nodetail" | "-nowater" | "-micro" | "-nodrawtriggers" | "-novirtualmesh" | "-replacematerials",
        )
        | (StepKind::Bsp, "-allowdynamicpropsasstatic" | "-dxlevel" | "-blocksize") => FlagGroup::Geometry,
        (
            StepKind::Bsp,
            "-fulldetail" | "-forceskyvis" | "-radius_override" | "-nosort" | "-occludermax" | "-mergemax"
            | "-mergenolod" | "-autofadeskip",
        ) => FlagGroup::Visibility,
        (StepKind::Bsp, "-luxelscale" | "-minluxelscale" | "-defaultluxelsize" | "-maxlightmapdim" | "-bumpall")
        | (StepKind::Bsp, "-lightifmissing") => FlagGroup::Lightmaps,
        (StepKind::Bsp, "-keepstalezip" | "-embed" | "-noaddons" | "-wsaddons" | "-nowsaddons" | "-serveraddons") => {
            FlagGroup::Content
        }
        (
            StepKind::Rad,
            "-final" | "-bounce" | "-noextra" | "-extrasky" | "-smooth" | "-softsun" | "-centersamples",
        )
        | (StepKind::Rad, "-nodispshadows" | "-nostylebounce") => FlagGroup::Quality,
        (StepKind::Rad, "-ao" | "-ambientocclusion" | "-noao" | "-aoradius" | "-aoscale" | "-aostrength")
        | (StepKind::Rad, "-aofacesamples" | "-aopropsamples" | "-aosamples" | "-aodebug") => FlagGroup::Occlusion,
        (StepKind::Rad, "-fast" | "-fastambient" | "-luxeldensity") => FlagGroup::Speed,
        (
            StepKind::Rad,
            "-staticproplighting"
            | "-staticproppolys"
            | "-textureshadows"
            | "-nossprops"
            | "-propalpha"
            | "-propsinwalls"
            | "-lightmapformat",
        )
        | (StepKind::Rad, "-staticpropsamplescale") => FlagGroup::Props,
        (StepKind::Rad, "-lights" | "-chop" | "-maxchop" | "-dispchop" | "-noskyboxrecurse") => FlagGroup::Lights,
        _ => FlagGroup::Debug,
    }
}

pub fn menu_flags(step: StepKind) -> Vec<(FlagGroup, Vec<&'static FlagInfo>)> {
    FlagGroup::ALL
        .iter()
        .map(|g| (*g, FLAGS.iter().filter(|f| f.step == step && f.group() == *g).collect::<Vec<_>>()))
        .filter(|(_, list)| !list.is_empty())
        .collect()
}

pub fn arg_groups(tokens: &[String], step: StepKind) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let n = flag_info(step, &tokens[i]).map_or(0, FlagInfo::value_count);
        let end = (i + 1 + n).min(tokens.len());
        out.push(tokens[i..end].to_vec());
        i = end;
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FlagChoice {
    pub flag: String,
    pub on: bool,
    pub value: String,
}

impl FlagChoice {
    pub fn args(&self, step: StepKind) -> Option<Vec<String>> {
        let info = flag_info(step, self.flag.trim())?;
        if !self.on || info.managed_by().is_some() {
            return None;
        }
        let mut out = vec![info.flag.to_owned()];
        match info.value_count() {
            0 => {}
            1 => {
                let v = self.value.trim();
                if v.is_empty() {
                    return None;
                }
                out.push(v.to_owned());
            }
            n => {
                let words: Vec<&str> = self.value.split_whitespace().collect();
                if words.len() != n {
                    return None;
                }
                out.extend(words.iter().map(|w| (*w).to_owned()));
            }
        }
        Some(out)
    }
}

pub fn merge_flags(
    step: StepKind,
    preset: &[&str],
    choices: &[FlagChoice],
    extra: &[String],
) -> (Vec<String>, Vec<String>) {
    let preset: Vec<String> = preset.iter().map(|s| (*s).to_owned()).collect();
    let mut flags = arg_groups(&preset, step);
    let mut extra = arg_groups(extra, step);
    let same = |g: &[String], flag: &str| g.first().is_some_and(|a| a.eq_ignore_ascii_case(flag));
    for g in &extra {
        if let Some(info) = g.first().and_then(|a| flag_info(step, a)) {
            flags.retain(|p| !same(p, info.flag));
        }
    }
    for c in choices {
        let Some(info) = flag_info(step, c.flag.trim()) else { continue };
        if info.managed_by().is_some() {
            continue;
        }
        if c.on {
            let Some(args) = c.args(step) else { continue };
            flags.retain(|p| !same(p, info.flag));
            extra.retain(|p| !same(p, info.flag));
            flags.push(args);
        } else {
            flags.retain(|p| !same(p, info.flag));
            extra.retain(|p| !same(p, info.flag));
        }
    }
    (flags.into_iter().flatten().collect(), extra.into_iter().flatten().collect())
}

pub fn logical_cores() -> u32 {
    let n = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    u32::try_from(n).unwrap_or(u32::MAX).max(1)
}

pub fn auto_threads(spare_a_core: bool) -> Option<u32> {
    spare_a_core.then(|| logical_cores().saturating_sub(1).max(1))
}

pub fn bsp_flags(mode: BspMode, vis: VisMode, stop_on_leak: bool) -> Vec<&'static str> {
    let mut flags = match mode {
        BspMode::Off => Vec::new(),
        BspMode::OnlyEnts => vec!["-onlyents"],
        BspMode::OnlyProps => vec!["-onlyprops"],
        BspMode::EntsAndProps => vec!["-onlyents", "-onlyprops"],
        BspMode::Full => {
            let mut out = Vec::new();
            match vis {
                VisMode::Full => out.push("-vis"),
                VisMode::Fast => out.push("-fastvis"),
                VisMode::Off => {}
            }
            if stop_on_leak {
                out.push("-leaktest");
            }
            out
        }
    };
    if mode != BspMode::Off {
        flags.push("-AllowDynamicPropsAsStatic");
    }
    flags
}

pub fn rad_lighting(mode: RadMode, chosen: Lighting) -> Lighting {
    match (mode, chosen) {
        (RadMode::Final, _) => Lighting::Both,
        (RadMode::Draft, Lighting::Both) => Lighting::Ldr,
        (_, l) => l,
    }
}

pub const STATIC_PROP_LIGHTING: &str = "-StaticPropLighting";
pub const NO_STATIC_PROP_SHADOWS: &str = "-nostaticpropshadows";
pub const LIGHTS: &str = "-lights";

pub fn rad_flags(mode: RadMode) -> Vec<&'static str> {
    match mode {
        RadMode::Off => Vec::new(),
        RadMode::Normal => vec![STATIC_PROP_LIGHTING],
        RadMode::Draft => vec!["-bounce", "1", "-fast"],
        RadMode::Final => vec!["-final", STATIC_PROP_LIGHTING],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_added_flag_is_explained() {
        for mode in [BspMode::Full, BspMode::OnlyEnts, BspMode::OnlyProps, BspMode::EntsAndProps] {
            for vis in [VisMode::Off, VisMode::Fast, VisMode::Full] {
                for leak in [true, false] {
                    for f in bsp_flags(mode, vis, leak) {
                        assert!(flag_info(StepKind::Bsp, f).is_some(), "{f}");
                    }
                }
            }
        }
        for mode in [RadMode::Draft, RadMode::Normal, RadMode::Final] {
            for f in rad_flags(mode) {
                if f.starts_with('-') {
                    assert!(flag_info(StepKind::Rad, f).is_some(), "{f}");
                }
            }
        }
        assert!(flag_info(StepKind::Bsp, "-FASTVIS").is_some());
        assert!(flag_info(StepKind::Rad, "-vis").is_none());
        assert_eq!(flag_info(StepKind::Rad, "-noextra").map(FlagInfo::key).as_deref(), Some("noextra"));
        let mut keys: Vec<String> = FLAGS.iter().map(|f| format!("{:?}{}", f.step, f.key())).collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n, "one entry per step and flag");
        for f in FLAGS {
            assert!(!f.english.contains('\u{2014}'), "{}", f.flag);
        }
    }

    #[test]
    fn mode_flags() {
        assert_eq!(bsp_flags(BspMode::Full, VisMode::Full, true), ["-vis", "-leaktest", "-AllowDynamicPropsAsStatic"]);
        assert_eq!(bsp_flags(BspMode::Full, VisMode::Fast, false), ["-fastvis", "-AllowDynamicPropsAsStatic"]);
        assert_eq!(bsp_flags(BspMode::Full, VisMode::Off, false), ["-AllowDynamicPropsAsStatic"]);
        assert_eq!(bsp_flags(BspMode::OnlyEnts, VisMode::Full, true), ["-onlyents", "-AllowDynamicPropsAsStatic"]);
        assert_eq!(
            bsp_flags(BspMode::EntsAndProps, VisMode::Off, false),
            ["-onlyents", "-onlyprops", "-AllowDynamicPropsAsStatic"]
        );
        assert_eq!(rad_flags(RadMode::Draft), ["-bounce", "1", "-fast"]);
        assert_eq!(rad_flags(RadMode::Final), ["-final", "-StaticPropLighting"]);
        assert_eq!(rad_flags(RadMode::Normal), ["-StaticPropLighting"]);
        assert_eq!(rad_lighting(RadMode::Final, Lighting::Ldr), Lighting::Both);
        assert_eq!(rad_lighting(RadMode::Draft, Lighting::Both), Lighting::Ldr);
        assert_eq!(rad_lighting(RadMode::Draft, Lighting::Hdr), Lighting::Hdr);
        assert_eq!(rad_lighting(RadMode::Normal, Lighting::Both), Lighting::Both);
    }

    #[test]
    fn menu_lists_every_flag_once() {
        for step in [StepKind::Bsp, StepKind::Rad] {
            let listed: Vec<&str> = menu_flags(step).iter().flat_map(|(_, l)| l.iter().map(|f| f.flag)).collect();
            let all: Vec<&str> = FLAGS.iter().filter(|f| f.step == step).map(|f| f.flag).collect();
            assert_eq!(listed.len(), all.len(), "{step:?}");
            for f in all {
                assert!(listed.contains(&f), "{f}");
            }
        }
        assert_eq!(flag_group(StepKind::Rad, "-bounce"), FlagGroup::Quality);
        assert_eq!(flag_group(StepKind::Rad, "-StaticPropLighting"), FlagGroup::Props);
        for f in ["-ao", "-AORadius", "-aoscale", "-aofacesamples", "-aopropsamples", "-aodebug"] {
            assert_eq!(flag_group(StepKind::Rad, f), FlagGroup::Occlusion, "{f}");
            assert!(flag_info(StepKind::Rad, f).is_some(), "{f}");
        }
        for mode in [RadMode::Draft, RadMode::Normal, RadMode::Final] {
            assert!(!rad_flags(mode).iter().any(|f| f.to_ascii_lowercase().starts_with("-ao")), "{mode:?}");
        }
        assert_eq!(flag_group(StepKind::Bsp, "-radius_override"), FlagGroup::Visibility);
        assert_eq!(flag_group(StepKind::Bsp, "-nomerge"), FlagGroup::Debug);
        for (step, f) in OPTIMIZATION_FLAGS {
            assert_eq!(flag_group(*step, f), FlagGroup::Optimization, "{f}");
            assert!(FLAGS.iter().any(|i| i.step == *step && i.flag == *f), "{f} is in the flag list");
        }
        assert_eq!(managed_by(StepKind::Rad, "-NoStaticPropShadows"), Some(ManagedBy::StaticPropShadows));
        assert_eq!(managed_by(StepKind::Bsp, "-vis"), Some(ManagedBy::VisMode));
        assert_eq!(managed_by(StepKind::Rad, "-threads"), Some(ManagedBy::Threads));
        assert_eq!(managed_by(StepKind::Rad, "-final"), None);
        let info = flag_info(StepKind::Rad, NO_STATIC_PROP_SHADOWS).expect("explained");
        assert_eq!(info.group(), FlagGroup::Managed);
        assert_eq!(flag_info(StepKind::Bsp, "-trace").map(FlagInfo::value_count), Some(2));
        for (f, value) in crate::raytracing::RT_FLAGS {
            let info = flag_info(StepKind::Rad, f).expect("ray tracing flag explained");
            assert_eq!((info.value, info.group()), (*value, FlagGroup::RayTracing), "{f}");
            assert_eq!(info.managed_by(), Some(ManagedBy::RayTracing), "{f}");
            assert!(flag_info(StepKind::Bsp, f).is_none(), "{f}");
        }
        assert_eq!(managed_by(StepKind::Bsp, "-raytracing"), None);
        let cube = flag_info(StepKind::Bsp, "-rtautocubemaps").expect("explained");
        assert_eq!((cube.managed_by(), cube.group()), (Some(ManagedBy::RayTracing), FlagGroup::RayTracing));
    }

    fn choice(flag: &str, on: bool, value: &str) -> FlagChoice {
        FlagChoice { flag: flag.to_owned(), on, value: value.to_owned() }
    }

    fn words(s: &str) -> Vec<String> {
        crate::split_args(s)
    }

    #[test]
    fn merged_flags() {
        let draft = rad_flags(RadMode::Draft);
        let (f, e) = merge_flags(StepKind::Rad, &draft, &[], &words("-softsun 2"));
        assert_eq!((f, e), (words("-bounce 1 -fast"), words("-softsun 2")));
        let (f, e) = merge_flags(StepKind::Rad, &draft, &[], &words("-bounce 4 -x"));
        assert_eq!((f, e), (words("-fast"), words("-bounce 4 -x")));
        let choices = [choice("-bounce", true, "8"), choice("-FAST", false, ""), choice("-softsun", false, "")];
        let (f, e) = merge_flags(StepKind::Rad, &draft, &choices, &words("-bounce 4 -softsun 2 -noextra"));
        assert_eq!((f, e), (words("-bounce 8"), words("-noextra")));
        let ignored = [choice("-bounce", true, " "), choice("-threads", true, "3"), choice("-nope", true, "")];
        let (f, e) = merge_flags(StepKind::Rad, &draft, &ignored, &[]);
        assert_eq!((f, e), (words("-bounce 1 -fast"), Vec::<String>::new()));
        let bsp = [choice("-trace", true, "3 7"), choice("-embed", true, r"C:\my maps\extra")];
        let (f, _) = merge_flags(StepKind::Bsp, &bsp_flags(BspMode::Full, VisMode::Full, true), &bsp, &[]);
        assert_eq!(
            f,
            ["-vis", "-leaktest", "-AllowDynamicPropsAsStatic", "-trace", "3", "7", "-embed", r"C:\my maps\extra"]
        );
        assert!(choice("-trace", true, "3").args(StepKind::Bsp).is_none());
        assert!(choice("-final", false, "").args(StepKind::Rad).is_none());
        assert_eq!(choice("-FINAL", true, "x").args(StepKind::Rad), Some(vec!["-final".to_owned()]));
    }

    #[test]
    fn dynamic_models_are_kept_by_default_and_strict_validation_can_be_restored() {
        let default = bsp_flags(BspMode::Full, VisMode::Full, true);
        assert!(default.contains(&"-AllowDynamicPropsAsStatic"));
        let strict = [choice("-AllowDynamicPropsAsStatic", false, "")];
        let (args, _) = merge_flags(StepKind::Bsp, &default, &strict, &[]);
        assert!(!args.iter().any(|arg| arg.eq_ignore_ascii_case("-AllowDynamicPropsAsStatic")));
        assert!(args.iter().any(|arg| arg == "-vis"));
    }

    #[test]
    fn optimization_flags_are_grouped_and_off_in_every_preset() {
        for (_, f) in OPTIMIZATION_FLAGS {
            assert_eq!(flag_group(StepKind::Bsp, f), FlagGroup::Optimization, "{f}");
            assert!(flag_info(StepKind::Bsp, f).is_some_and(|i| !i.value), "{f}");
        }
        for mode in [BspMode::Full, BspMode::OnlyEnts, BspMode::OnlyProps, BspMode::EntsAndProps] {
            for vis in [VisMode::Off, VisMode::Fast, VisMode::Full] {
                let flags = bsp_flags(mode, vis, true);
                assert!(!flags.iter().any(|f| OPTIMIZATION_FLAGS.iter().any(|(_, o)| o.eq_ignore_ascii_case(f))));
            }
        }
        let on = [choice("-autofade", true, ""), choice("-mergestaticprops", true, "")];
        let (args, _) = merge_flags(StepKind::Bsp, &bsp_flags(BspMode::Full, VisMode::Full, false), &on, &[]);
        assert!(args.iter().any(|a| a == "-autofade") && args.iter().any(|a| a == "-mergestaticprops"));
    }

    #[test]
    fn thread_policy() {
        assert_eq!(auto_threads(false), None);
        let n = auto_threads(true).unwrap_or(0);
        assert!(n >= 1 && n <= logical_cores());
    }
}
