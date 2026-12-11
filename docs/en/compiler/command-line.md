[Documentation](../README.md) > Compiler > Command line | [Français](../../fr/compiler/command-line.md) | [Русский](../../ru/compiler/command-line.md) | [简体中文](../../zh/compiler/command-line.md)

# Compiler command line

The compiler is part of `hammerpro.exe`. `hammerpro --bspc` builds the geometry, portals, leak test and visibility of a VMF; `hammerpro --rad` lights the BSP. Both take Valve's option names (VBSP and VVIS for `--bspc`, VRAD for `--rad`), so scripts and Hammer command sequences translate directly. The other arguments of `hammerpro.exe` are in the [command line reference](../reference/command-line.md).

## Usage

```
hammerpro --bspc [options] <map>
hammerpro --rad  [options] <map>
hammerpro --cubemaps [options] <map>
```

- `<map>` is the map path, with or without extension. `--bspc` reads `<map>.vmf`; `--rad` lights `<map>.bsp` in place. The map is given last (any argument that does not start with `-` is the map).
- `hammerpro --cubemaps` only builds the cubemaps of an already lit `<map>.bsp` (what **Build cubemaps on compile** runs after Valve's `vrad.exe`); it takes the `--rad` options `-final`, `-game`, `-gmod`, `-target`, `-insert_search_path` and the mount options.
- Options are case insensitive. An option that needs a value and has none, or a value that is not a number, stops with `Error: ...` and exit code 1.
- Each line of output is printed on stdout and appended to `<map>.log` next to the map (CRLF line ends, like Valve's tools).
- Exit code 0 on success, 1 on any error (and on a leak with `-leaktest`).

## Files written

| File | By | When |
|---|---|---|
| `<map>.bsp` | `--bspc`, rewritten by `--rad` | always, except a leak with `-leaktest` |
| `<map>.prt` | `--bspc` | sealed maps only |
| `<map>.lin` | `--bspc` | leak path; or the line of sight with `-trace` |
| `<map>.log` | both | appended |
| `materials/maps/<map>/...` in the pakfile | `--bspc` | cubemap patches and placeholders (see [Cubemaps](cubemaps.md)) |

## `--bspc` options

Geometry and visibility. Defaults are those of the command line alone; the editor adds its own (see [Compile options](compile-options.md)).

| Option | Value | Effect | Default |
|---|---|---|---|
| `-game`, `-vproject` | folder | Game folder: materials, models, `lights.rad`, `detail.vbsp`, instances. | Garry's Mod's `garrysmod` |
| `-gmod` | folder | Garry's Mod install whose content is mounted. | the detected install |
| `-target` | game id | The game the map is for: its BSP format and limits (see [Target games](target-games.md)). | Garry's Mod, or the game of `-game` |
| `-insert_search_path` | folder | Another game folder mounted like `-game` (may be repeated). | none |
| `-threads` | number | Worker threads (1 or more). | every core |
| `-low` | | Idle priority. | off |
| `-v`, `-verbose` | | Prints the options. | off |
| `-leaktest` | | Stops on a leak: writes `<map>.lin`, no BSP, exit code 1. | off: a leaking map still gets its BSP |
| `-vis` | | Full visibility. | off: no visibility |
| `-fastvis` | | Fast coarse visibility. | off |
| `-fast` | | VVIS's `-fast`: with `-vis`, the fast visibility. | off |
| `-forceskyvis`, `-skyvis` | | Visibility inside the 3D skybox too. | off |
| `-onlyents` | | Updates the entities of the existing `<map>.bsp` only. | off |
| `-onlyprops` | | Updates the static and detail props of the existing BSP only. | off |
| `-nodetail` | | Leaves out the `func_detail` brushes. | off |
| `-nowater` | | Leaves out the water brushes. | off |
| `-fulldetail` | | Detail brushes cut the visibility like structural ones. | off |
| `-micro` | volume | Microbrush warning threshold. | 1 |
| `-blocksize` | units | 0 (no blocks) or 128 to 32768; other values are ignored with a note. | 1024 |
| `-luxelscale` | factor | Multiplies every lightmap scale. | 1 |
| `-minluxelscale` | scale | Smallest lightmap scale (at least 1). | 1 |
| `-defaultluxelsize` | scale | Scale of faces whose lightmap scale is 0 (1 or more). | 16 |
| `-maxlightmapdim` | luxels | Largest face lightmap, 1 to 125 (other games cap it at 32, with a warning). | 32 |
| `-bumpall` | | Bumped lightmaps on every lit surface. | off |
| `-lightifmissing` | | Lightmaps for missing or unlit materials. | off |
| `-nodrawtriggers` | | Trigger faces are not drawn. | off |
| `-AllowDynamicPropsAsStatic` | | Keeps static props whose model has `prop_data`. | off |
| `-replacematerials` | | Applies `cfg/materialsub.cfg` of the game. | off |
| `-keepstalezip` | | Keeps the files packed in the previous BSP. | off |
| `-autolightmapscale` | | Coarser lightmap scale on faces never seen up close, see [Compile options](compile-options.md#optimization). | off |
| `-cleanpak` | | Removes the unused files of the pakfile and compresses it with LZMA. | off |
| `-autocubemaps` | | Sizes the default size cubemaps from the area they reflect and removes the unused ones. | off |
| `-rtautocubemaps` | | Hammer Pro, written by the ray tracing automatic cubemaps: when the map has no `env_cubemap`, places them where reflective surfaces need them (sizes of the cubemap analysis) in the compiled map only, then turns on `-autocubemaps`. With cubemaps of its own, only `-autocubemaps`. | off |
| `-parallaxcubemaps` | | Hammer Pro: parallax corrected cubemaps. Every `env_cubemap` gets the box of its room (key `hp_pcbox`, or the brush of its `parallaxobb`), its reflective `LightmappedGeneric` world faces get a box projected reflection overlay drawn by the shader packed in the map (see [Cubemaps](cubemaps.md#parallax-corrected-cubemaps-in-garrys-mod)). | off |
| `-embed` | folder | Packs a whole folder into the BSP (full compiles only, refused with `-onlyents`/`-onlyprops`). | none |
| `-dxlevel` | level | Drops entities excluded by their `mindxlevel`/`maxdxlevel`. | none |
| `-radius_override` | units | Visibility radius. | fog `farz`, else none |
| `-nosort` | | Visibility without sorting the portals. | off |
| `-viscache` | folder | Keeps the visibility in this folder and uses it again when a later compile has the same portals and visibility options (the editor passes its build cache). | none |
| `-trace` | cluster cluster | Writes the line of sight between two clusters to `<map>.lin`. | none |
| `-nomerge`, `-nosubdiv`, `-notjunc`, `-noprune` | | Debug switches, see [Compile options](compile-options.md). | off |
| `-novirtualmesh` | | Displacement collision as triangle soups. | off |
| `-mergestaticprops` | | Combine nearby identical static props into packed static models, see [Optimization](compile-options.md#optimization). | off |
| `-autohints` | | Add the measured hint brushes that lower the visibility totals. | off |
| `-autofade` | | Fade distances from the prop size where none is set, detail props too. | off |
| `-autooccluders` | | func_occluder on big walls hiding many props. | off |
| `-modelcompiler` | file | Model compiler used by `-mergestaticprops` (the editor passes its Model compiler setting). | studiomdl of the game |
| `-modelcompilerargs` | text | Extra arguments of that model compiler. | none |
| `-propdebug` | | Report of the props whose model misbehaves. | off |
| `-cullverts`, `-culltjunc`, `-cullbrushes` | | Optimization: fewer vertices, fewer T-junction vertices, fewer brushes, same look, see [Compile options](compile-options.md). | off |
| `-noaddons` | | No folder addons. | addons mounted |
| `-wsaddons` | | Also the subscribed Workshop items. | off |
| `-nowsaddons` | | Neither folder addons nor Workshop items. | off |
| `-serveraddons` | | Also the content downloaded from servers. | off |
| `-mount_appid` | AppID[,AppID] | Also mounts installed Steam games by AppID (repeatable, `-mount_appid 240,440`), found through the Steam libraries like **Settings > Game > Steam games by AppID**. | none |

Accepted for compatibility, no effect: `-novconfig`, `-allowdebug`, `-steam`, `-verboseentities`, `-tmpout`, `-tmpin`.

Known Valve options this compiler does not do (a warning, the compile goes on): `-glview`, `-nocsg`, `-noshare`, `-noweld`, `-noopt`, `-nomergewater`, `-snapaxial`, `-dumpcollide`, `-dumpstaticprop`, `-dumpstaticprops`, `-allowdetailcracks`, `-notjuncsdetail`, `-xbox`, `-fullminidumps`, `-block` (2 values), `-blocks` (4 values), and every `-mpi...` option. Any other unknown option gets `Warning: VBSP: Unknown option "..." (ignored)`.

Without game content (no Garry's Mod found and no `-game`), materials are guessed from their names and the log says so.

## `--rad` options

Lighting. With no range option, `--rad` computes LDR only.

| Option | Value | Effect | Default |
|---|---|---|---|
| `-ldr` / `-hdr` / `-both` | | Dynamic ranges to compute. | LDR |
| `-game` | folder | Game folder: `lights.rad`, materials and models. | `garrysmod` of the install |
| `-gmod` | folder | Garry's Mod install. | the detected install |
| `-target` | game id | The game the map is for (its limits and content). | Garry's Mod |
| `-insert_search_path` | folder | More game folders for the models. | none |
| `-threads` | number | Worker threads. | every core |
| `-low` | | Idle priority. | off |
| `-fast` | | Draft quality: few rays, no static prop vertex lighting, no texture light cutting. | off |
| `-final` | | Final quality (more sky and indirect rays, static prop rays x4). | off |
| `-bounce` | number | Maximum bounces. | 100 |
| `-noextra` | | No supersampling. | off |
| `-extrasky` | factor | More sky and indirect rays (lightmaps and props). | none |
| `-smooth` | degrees | Smoothing angle. | 45 |
| `-softsun` | degrees | Sun spread for softer shadows. | 0 |
| `-luxeldensity` | factor | Coarser lightmaps, only values below 1 count (others get a warning). | 1 |
| `-noskyboxrecurse` | | No shadow or light through the 3D skybox. | off |
| `-fastambient` | | Quicker prop ambient light. | off |
| `-centersamples` | | Accepted (always done). | |
| `-lights` | file | Extra texture light file. | none |
| `-chop` / `-maxchop` / `-dispchop` | luxels | Texture light patch sizes, at least 1. `-dispchop` also sets the size of the bounce patches of displacements. | 4 / 4 / 8 |
| `-StaticPropLighting` | | Per vertex static prop lighting. | off |
| `-StaticPropPolys` | | Props shadow with their drawn triangles. | off |
| `-textureshadows` | | Alpha tested prop shadows (with `-StaticPropPolys`). | off |
| `-nossprops` | | No prop self shadowing. | off |
| `-staticpropsamplescale` | factor | More or fewer prop rays (more than 0). | 1 |
| `-StaticPropNormals` | | Debug: props show their normals. | off |
| `-nostaticpropshadows` | | Hammer Pro: no static prop shadow at all. | off |
| `-buildcubemaps` | | Hammer Pro: build the cubemaps at the end of the lighting: every `env_cubemap` and the default cubemap rendered from the lit map into the pakfile, like `buildcubemaps`. Works with the classic and the ray traced lighting. | Final with ray tracing (Final, Optimal) |
| `-nobuildcubemaps` | | Hammer Pro: do not build the cubemaps (placeholders until `buildcubemaps`). | |
| `-nodispshadows` | | Hammer Pro: no displacement shadow. | off |
| `-nostylebounce` | | Hammer Pro: named (switchable) lights do not bounce, like VRAD. | off |
| `-raytracing` | quality (optional) | Hammer Pro: bake the lighting with the path tracer (GPU, CPU fallback) instead of the radiosity. The optional word is `draft`, `normal`, `final` or `optimal`. Any `-rt` option below turns it on too. See [Ray tracing](compile-options.md#ray-tracing). | off |
| `-rtquality` | `draft`, `normal`, `final`, `optimal` | Ray tracing quality level. | `normal` |
| `-rtdevice` | `auto`, `gpu`, `cpu` | Where the path tracer runs. `auto` uses the GPU when there is one. | `auto` |
| `-rtseed` | number | Random seed: the same seed and settings give the same lightmaps. | 0 |
| `-rtsamples` | 1 to 65536 | Smallest number of samples per luxel. | 16, 64, 256 (draft, normal, final) |
| `-rtmaxsamples` | 1 to 65536 | Largest number of samples per luxel, where the noise stays high. | 64, 256, 1024 |
| `-rtbounces` | 0 to 64 | Most light bounces. | 3, 6, 12 |
| `-rtthreshold` | 0 to 1 | Adaptive sampling: noise level under which a luxel stops. | 0.08, 0.04, 0.02 |
| `-rtlightsize` | 0 to 64 | Scale of the light sizes (soft shadows; 0: sharp). | 1 |
| `-rtsunangle` | 0 to 45 degrees | Angular size of the sun. | the `light_environment` |
| `-rtluxels` | 1 to 4 | Lightmap detail of the ray traced bake (luxels per face side multiplied, within the engine limit and a 32 MB per pass budget). | 1, 1, 2 |
| `-rtlook` | `classic`, `cinematic`, `auto` | Look of the ray traced lighting: authored falloff like VRAD, or physically based light pools, ceiling fixtures, richer bounce and contact shadows. | cinematic in Final and Optimal |
| `-rtskysamples` | 1 to 64 | Sky dome samples per bounce. | 1, 1, 2 |
| `-rtdenoise` | 0 to 4 | Edge aware denoiser strength, 0 is off. | 1 |
| `-rtsupersample` | 1 to 8 | Sample points per luxel side. | 2, 3, 4 |
| `-rtnobump` | | No bumped lightmaps on normal mapped surfaces. | bumped |
| `-rtpropsamples` | 1 to 4096 | Rays per vertex for the static prop vertex lighting. | from the quality |
| `-rtchunk` | luxels | Luxels per GPU batch; 0 is automatic. | automatic |
| `-rtlang` | `en`, `fr`, `ru` | Language of the ray tracing messages in the log. The editor passes its own language. | `en` |
| `-rtgpushare` | `auto`, 0.1 to 1 | Share of the graphics card the ray traced editor preview keeps; a compile ignores it and uses the whole graphics card. | `auto` (0.6) |
| `-rtnoao` / `-rtao` | | Ray tracing: baked ambient occlusion off / on (contact shadows in corners, under and at the base of static props, also in the prop vertex lighting). | on |
| `-rtaostrength` | 0 to 1 | Ambient occlusion strength. | 0.5 |
| `-rtaoradius` | 4 to 1024 units | Ambient occlusion radius. | 48 |
| `-rtnoshafts` / `-rtshafts` | | Light shafts off / on: additive volumetric looking beams where the sun and strong spot cones pass through windows, doors and holes (no collision, no shadow, they fade with distance and view angle). Off by default since 2.3.0: the shells of the beams could show straight strips through round openings. | Light shafts off / on: baked volumetric light beams through framed openings and under strong spot cones, cut by the geometry (no collision, no shadow).
| `-rtshaftintensity` | 0 to 8 | Light shaft brightness. | 1 |
| `-rtshaftlength` | 0.1 to 8 | Light shaft length multiplier. | 1 |
| `-rtshaftsoftness` | 0 to 4 | Light shaft edge softness. | 1 |
| `-rtshaftwhite` | | White shafts instead of the color of their light. | light color |
| `-rtshaftsource` | `sun`, `sun_and_spots` | Lights that make shafts. | `sun_and_spots` |
| `-rtshaftdust` | | Dust motes in the shafts. | Dust in the light beams (a grainier density).
| `-rtglow` | | Glow halos around strong lights. | off |
| `-rtglowintensity` | 0 to 8 | Glow halo brightness. | 1 |
| `-rtnocubemaps` | | No automatic cubemap placement (only done when the map has no `env_cubemap`). | placed |
| `-rtreflections` | | Same as `-buildcubemaps` (kept for older scripts). | Final and Optimal |
| `-rtnoreflections` | | Same as `-nobuildcubemaps`. | |
| `-rtnotonemap` | | No automatic `env_tonemap_controller` (only added when the map has none). | added |
| `-rtcolorcorrection` | | Subtle automatic color correction. | off |
| `-ao` / `-ambientocclusion` | | Baked ambient occlusion, like VRAD++ (`-ao 0`, `-noao`: off). See [Ambient occlusion](compile-options.md#ambient-occlusion). | off |
| `-aoradius` | units | Ambient occlusion radius (divided by the `sky_camera` scale in the 3D skybox). | 32 |
| `-aoscale` | 0 to 1 | Ambient occlusion strength (`-aostrength` is read the same). | 0.5 |
| `-aofacesamples` | rays | Ambient occlusion rays per luxel (`-aosamples` is read the same). | 32, 16 with `-fast`, 64 with `-final` |
| `-aopropsamples` | rays | Ambient occlusion rays per static prop vertex (with `-StaticPropLighting`). | 32, 16 with `-fast`, 64 with `-final` |
| `-aodebug` | | Lightmaps show only the ambient occlusion term. Turns `-ao` on. | off |
| `-noaddons`, `-wsaddons`, `-nowsaddons`, `-serveraddons`, `-mount_appid` | | Content mounted for the models, like `--bspc`. | addons and Workshop items mounted |
| `-radius_override` | units | Accepted and skipped (a VVIS option often passed to every tool). | |

Every other option gets `Warning: option ... is not supported by this lighting compiler: ignored`; the known VRAD options that take a value (`-vproject`, `-sunsamplesarealight`, `-leafambientsamplereduction`, `-maxdispsamplesize`, `-disppatchradius`, `-mpi_workercount`, `-dumptrace`) skip their value too.

Texture light files are read in this order: `lights.rad` of the game (the game folder, then the folders of the Garry's Mod install, its `bin` folders last), the `-lights` file, the file named by the worldspawn key `_lightsrad`, then `<map>.rad` next to the map.

While it lights, `--rad` lists its stages (`Lighting stages: direct lighting, bounce rays, bounced light, leaf ambient, static props, writing`), then reports each stage that runs longer than a second:

```
Lighting 41%: direct lighting 60% (stage 2 of 7), 27 s elapsed, about 17 s left
```

The first percentage is the whole lighting, the second the stage. A line comes every 5%, every 1% when a stage is slow (at most one such line each 10 seconds) and at least every 30 seconds, and the percentages never go back: a ray traced stage that takes more samples where the light is noisy spreads its extra rounds over the rest of the bar. A stage that has not advanced for a minute prints `Warning: the lighting stage "..." has not advanced for ...` with what makes that stage slow, and one that runs past ten minutes prints `Warning: the lighting stage "..." has run for ...`. The editor reads these lines for its progress bar. At the end `--rad` prints where the time went, in wall clock seconds (a phase that did not run shows 0.00 s):

```
Light phase times: setup 0.15 s, faces 0.63 s, static prop models 0.41 s, shadow tree 1.56 s, surface tree 0.19 s, blocker tree 0.04 s, direct light 13.50 s, displacement blend 1.24 s, displacement bounce blend 1.00 s, bounce rays 3.23 s, bounce passes 3.02 s, seams 0.31 s, leaf ambient 0.45 s, write 0.77 s
```

`direct light` holds the lights, the sun and the sky, `ambient occlusion` the baked ambient occlusion (with `-ao`), `static prop models` the reading of the prop models (only the models of props that cast shadows or get vertex lighting are read), `seams` the matching of the luxels shared by neighbor faces; `light probes` and `detail props` appear when they run. Problems found by the final check that were already in the BSP before the lighting (a map compiled by other tools) are warnings; only new ones stop the write.

## Examples

A quick test of a Garry's Mod map:

```
hammerpro --bspc -fastvis -leaktest -game "D:\Steam\steamapps\common\GarrysMod\garrysmod" C:\maps\gm_test
hammerpro --rad -ldr -fast -bounce 1 C:\maps\gm_test
```

A release build:

```
hammerpro --bspc -vis -leaktest C:\maps\gm_test.vmf
hammerpro --rad -both -final -StaticPropLighting C:\maps\gm_test
```

The same map for Team Fortress 2:

```
hammerpro --bspc -target tf -vis C:\maps\ctf_test
hammerpro --rad -target tf -both C:\maps\ctf_test
```

Only the entities changed:

```
hammerpro --bspc -onlyents C:\maps\gm_test
```

## FAQ

**My map has no visibility after `hammerpro --bspc`.** The command line computes the visibility only with `-vis` or `-fastvis` (there is no separate VVIS step).

**Can I keep my old VBSP/VVIS/VRAD batch file?** Replace `vbsp.exe` by `hammerpro --bspc`, drop the `vvis.exe` line and add `-vis` (or `-fastvis`) to the `--bspc` line, replace `vrad.exe` by `hammerpro --rad`.

**Where is the compile log?** `<map>.log` next to the map, appended at each run.

## Related pages
- [Compile options](compile-options.md)
- [Command line reference](../reference/command-line.md)
- [Target games](target-games.md)
- [Compiler overview](overview.md)

---
[Back to the documentation index](../README.md)
