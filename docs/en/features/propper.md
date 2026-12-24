[Documentation](../README.md) > Features > Propper | [Français](../../fr/features/propper.md) | [Русский](../../ru/features/propper.md) | [简体中文](../../zh/features/propper.md)

# Propper

Propper turns selected brushes and displacements into a compiled model, with optional collision, levels of detail and baked blend materials, and replaces them with a `prop_static`, `prop_dynamic` or a movable `prop_physics`. Unpropper does the reverse: it rebuilds a prop as editable brushes.

## Opening it

| Command | Where | What it needs |
|---|---|---|
| **Convert brushes to a prop...** | **Tools** menu, and a button of the tool palette | Selected brushes (world brushes or brushes of entities). Greyed out otherwise: "Select the brushes to turn into a prop". |
| **Convert prop to brushes...** | **Tools** menu, and a button of the tool palette | A selected `prop_*` entity whose `model` is a `.mdl`. Greyed out otherwise: "Select a prop to turn back into brushes". |
| **Prop options (Propper)...** | **Tools** menu | Nothing. |

None of them has a default shortcut (bind one in **Settings > Keyboard**).

## Convert brushes to a prop

### Creation window

**Convert brushes to a prop...** opens a creation window with four tabs and an integrated textured 3D preview. Adjust the settings before clicking **Create prop**. **Cancel** or Escape closes it without exporting files or replacing brushes.

| Tab | Options |
|---|---|
| **Model** | **$modelname**: model path and name relative to `models/` (the `models/` prefix and `.mdl` suffix are optional; letters, digits, `_ - .` and `/` only), export content folder, QC/SMD source folder, physics, `$staticprop`, mass and LODs. |
| **Collision** | Three accuracy levels: **No collision**, **Box** (one enclosing box), **Precise**. Precise offers **Original brush pieces** (one convex piece per brush), **Single convex hull**, **Convex decomposition** (several convex pieces following the shape, VHACD style) and **Edit convex pieces** (manual). Hull and decomposition have **Max pieces** (1 to 40) and **Max vertices per piece** (8 to 128), saved in `lab.collision_max_pieces` and `lab.collision_max_hull_vertices`; the chosen precise mode is remembered (`lab.propper_collision_mode`). Physics props require collision. |
| **Lighting and bounds** | Set a custom `$illumposition` with XYZ fields or its marker. Choose automatic bounds or a custom `$bbox`; edit its minimum/maximum coordinates or drag its eight corners and colored axes; use the center handle to move the whole box without resizing it. Coordinates are local to the model origin at the selection center. |
| **Materials** | **$modelname** again (the same field as in the Model tab) above **$cdmaterials**. Existing `VertexLitGeneric` materials keep their original material and texture paths by default. Converted/baked materials are exported under `$cdmaterials`, relative to `materials/`. Uncheck **Reuse existing VertexLitGeneric materials** to copy every material and its VTF dependencies there. Choose `$surfaceprop` from the mounted game's complete registered surface catalog, including custom surfaces, or use the dominant material automatically. |

**Editing the collision by hand.** In **Edit convex pieces** pick a piece (**Add box** and **Remove piece** add and remove pieces), then what to move: **Vertices**, **Edge** or **Face**. The handles of that kind are shown on the piece (edge and face handles sit at their middle) and the selected one is highlighted with its edges. Drag a handle, or one of its colored axes to stay on that axis: an edge moves its two vertices together, a face all of its vertices. **Snap to the grid** (on by default, `lab.propper_collision_snap`) puts dragged vertices on the editor grid and moves edges and faces by whole grid steps. The XYZ fields set a vertex position or the center of an edge or face exactly. Every piece stays convex: a move that would push a vertex inside the piece or onto another vertex is refused with a message and the piece keeps its last valid shape. Starting manual editing from the decomposition or the hull gives an editable copy of those pieces. The toolbar of the preview shows the piece count ("12 convex pieces"). Through MCP, `edit_prop_collision` chooses the mode, moves vertices, edges and faces, adds or removes pieces and sets `$modelname` and `$cdmaterials` of the open window; `preview_collision` returns the hull or decomposition of any brushes with a drawing.

Right drag orbits, middle drag pans and the wheel zooms. Toggle the collision, bounds and illumination overlays independently; **Frame** fits the object and editable points. The preview updates while editing.

**Level of detail preview.** Above the 3D preview, the **Level of detail** row has one button per level (**LOD 0** is the full model, then LOD 1, LOD 2...). Click one to see that level in the preview with its materials: orbit, pan and zoom it like the full model, and turn on **Wireframe** to see its triangles. Hover a button for its triangle count, the part of the full model it keeps, its `$lod` switch value and about how far away the game switches to it. The line under the row repeats this for the level shown. The levels are made by the same simplifier as the export, so the preview is what gets compiled. Change **Each keeps**, **Levels** or a switch distance in the **Model** tab and the preview and the counts follow a moment later (the simplification runs in the background; a spinner shows while it works). **Auto by distance** (`lab.propper_lod_auto`) picks the level from the camera distance like the game does (a 1080p screen at the default field of view 75): zoom out with the wheel to watch the levels switch, the line tells the camera distance and the level drawn. Clicking a level button turns it off. Through MCP, `preview_prop_lods` returns the same per level counts and a drawing of every level, and chooses the level the window shows.

When adapting brush materials to model lighting, the converter also adapts static reflection tint to the model shader color space, keeps detail aligned to the original base transform, and carries shader override sections over to VertexLitGeneric. Existing model materials retain their authored parameters. Brush and model shaders have different features; custom proxies and independent reflection-mask transforms still need an in-game check.

`$staticprop` creates a `prop_static` when checked, a `prop_dynamic` when unchecked, and is disabled for a movable `prop_physics`. Collision defaults to on, mass to 10 kg and LODs to four levels at 50%. The global **Prop options (Propper)...** window stores the type/collision/mass/LOD defaults (`lab.propper_physics`, `lab.propper_static`, `lab.propper_collision`, `lab.propper_mass`, `lab.model_lod`). Paths and manual geometry are configured in the creation window. The window remembers what you used last: the model folder, the export content folder, the QC/SMD source folder, a custom `$cdmaterials` folder, `$surfaceprop` and the material reuse checkbox. The model path starts in the last folder with the last name and the next free number (`doorway01`, then `doorway02`, skipping names already used in the map or on disk). The arrow next to the model path lists the recent folders and gives a new free name in the current folder. **Combine props** remembers its model folder and destination the same way.

Created props get `angles` `0 0 0`, and the rotate tools, the gizmo and **Transform...** (Ctrl+M) also turn props that have no `angles` key (older created props, hand written entities): their origin turns around the pivot and their angles are written.

Through MCP, set defaults with `set_setting`, select the brushes and run `brushes_to_prop`. Review the creation window and click **Create prop**. Enter confirms when no text field has keyboard focus.

### Before you start

- Garry's Mod must be configured (**Settings > Game**) or detected, and a model compiler must exist: the one set in **Settings > Compile > Model compiler**, else the game's studiomdl (`bin/win64/studiomdl.exe`, else `bin/studiomdl.exe`). Messages tell you when the game folder or the compiler is missing.
- Select the brushes and displacements that make the prop. Only their visible faces count; a selection without any gives "The selection has no visible faces to make a prop from".

### What happens

1. The geometry is collected. Faces keep their material and texture mapping (flat shaded, like brushes). Displacements keep their smooth normals; like in game, only the displaced side of a displacement brush exists.
2. The surface property is the selected registered surface, or the dominant material in automatic mode.
3. Blend materials (`WorldVertexTransition`) of displacements cannot be used by a model: each such displacement gets a rectangle of a texture atlas (at most 4096 texels wide) where both textures are mixed by the painted alpha like the shader does (with `$blendmodulatetexture`, the `$detail` texture, and the bump maps mixed into a normal map). A `VertexLitGeneric` material shows the result. The rest of the model keeps its materials.
4. The levels of detail are made from the shared settings (see below).
5. Collision uses the chosen generation mode. The default original-pieces mode keeps each brush as one convex part, including its tool faces. Displacement surfaces use slabs extending 8 units beneath the surface. Hull, decomposition, box and manual modes use the geometry shown in the collision overlay instead. The QC gets `$concave` and `$maxconvexpieces` only when the collision has more than one piece.
6. QC/SMD sources are written to the chosen source folder. studiomdl compiles in a private working folder. The model, vertex/collision data and copied materials are validated and then exported under `models/` and `materials/` of the selected content folder. The console shows compiler output.
7. The export folder is mounted in the editor. Original brushes are replaced by the chosen prop type in one undo step. If the map changed during compilation, the files are exported but the original brushes are kept.

The toast and the console tell the result: levels of detail with their triangle counts, collision pieces, surface property, and the baked atlas size when there was one.

## Prop options (Propper)

This window holds the options of "Convert brushes to a prop". The [model import](model-import.md) shares the LOD settings in `[lab.model_lod]`. Physics and collision options apply to brush conversion.

| Option | What it does | Default |
|---|---|---|
| **Levels of detail (LOD)** | Make simplified versions of the model that the game draws far away (fewer triangles, same look). | On |
| **Levels** | Levels below the full model, 3 to 6. Big models get one or two more. | 4 |
| **Each keeps** | Part of the triangles of the level above each level keeps, 20 to 90 %. Small models are reduced more gently. | 50 % |

Each LOD from 1 to 6 has an **Automatic distance** checkbox. Disable it to enter its own switch value, including decimals, or enable it to restore automatic sizing. The last levels can be used when a complex model generates extra LODs. Values are saved in `lab.model_lod.distances` (`0` means automatic), shared with model import, and exported in increasing order. A lower or equal threshold is raised above the previous one. These are Source `$lod` thresholds; the actual camera distance also depends on FOV and screen resolution.

Automatic thresholds double at each level. The simplification keeps material borders, holes and the silhouette: flat areas are reduced first. The faces hidden between touching brushes of the prop are left out of the levels of detail. The sharp edges between the flat faces of brushes are simplified too, at a cost that grows with the change of shape, and the texture mapping of each face follows its plane, so a prop made of brushes reaches the asked part like a smooth model. A level stops early only where going further would break the shape (a box stays a box); the preview line then gives the part it was asked to keep. The window also recalls how collision and blend materials are handled. **Close** or `Escape` closes it.

**Model compiler.** Propper, Combine props and **Compile a QC...** of the model browser use the program set in **Settings > Compile > Model compiler** (`compile.model_compiler`, absent: the game's studiomdl) with `-game <folder> -nop4 -verbose`, the extra arguments of `compile.model_compiler_args`, then the QC file. NekoMDL is a drop in studiomdl replacement and works as is (its extras, such as `-maxbones 128`, go in the arguments). The exit code decides success, and the console shows the compiler output. When the program set there no longer exists, the message names it. The [model import](model-import.md) has its own built in compiler and never calls it. Through MCP, `set_model_compiler` reads it and changes it with `confirm: true` (`set_setting` refuses program paths). Automated runs (`--script`) never compile models.

## Combine props

**Tools > Placement and props > Combine props...** (also in the right click menu of the views, enabled when two or more `prop_static` are selected) merges the selected `prop_static` into one new static model, like Propper++: fewer draw calls, because the engine draws one mesh per material of the new model instead of one per prop and material.

The window shows the number of props, the triangles, the draw calls before and after, and the collision pieces, and lets you set:

| Option | What it does |
|---|---|
| **Model** | Path under `models/`, default `hammerpro/combined/<map>_<hash>`. |
| **Destination** | Content folder the model is exported to, default the game folder (same as Propper). |
| **Origin** | **Center** of the selection or **Bottom** (bottom center, handy for drop to floor). |
| **Collision** | Merge the collision of the props: the convex pieces of each `.phy`, or a convex hull of the mesh when a model has none. Props with `solid 0` add no collision. |
| **Collision pieces (max)** | Above this count (default 32, at most 128), the pieces of each prop, then of nearby props, are merged into convex hulls. |
| **Levels of detail (LOD)** | Turn it off to keep the full detail of the merged model at every distance. The compile option `-mergenolod` does the same for `-mergestaticprops`. |
| **Keep the originals (hidden)** | The original props go to the hidden visgroup `Combined props (originals)` instead of being deleted. With **Compile hidden objects** on they would be compiled too: the window warns. |

What happens:

1. Each prop's mesh is read from its `mdl`, `vvd` and `vtx` with its body group, placed with its origin, angles and scale, and the material of its **skin** is baked in (different skins of one model become different materials).
2. Triangles are grouped by material, levels of detail are rebuilt with the [model LOD settings](#prop-options-propper), the model is written as SMD and QC (`$staticprop`) and compiled with the **model compiler** of **Settings > Compile** (the game's studiomdl by default, NekoMDL or another drop in replacement if you set one).
3. The props are replaced by one `prop_static` in one undo step. Their shared lighting keys (`disableshadows`, `disablevertexlighting`, `disableselfshadowing`, `ignorenormals`, `disableflashlight`...) are copied; fade distances are copied when all props agree, otherwise dropped with a warning; `solid` is 6 when one prop was solid.

Refusals, with a clear message: an entity that is not a `prop_static`, a model with bones or animations (more than one bone), props whose lighting flags differ (combine them in separate groups), a missing model, or more than 150000 triangles.

The whole combined model is lit from one lighting origin like any static prop: combine props that stand close together and get the same light. MCP: `combine_props` (with `dry_run` to plan only).

## Convert prop to brushes (Unpropper)

The **Convert prop to brushes** window works on the first selected prop (`prop_static`, `prop_dynamic`, `prop_physics` or any `prop_*` with a `.mdl` model). It reads the model through the game content, with the body groups of its `body` key, the materials of its `skin`, and its origin, angles and model scale. The window shows the model path, its render triangle count, and whether it has a collision model ("Collision model: N convex pieces (one brush each)" or "No collision model: the brushes are built from the render mesh").

| Option | What it does | Default |
|---|---|---|
| **Shape from** - **Automatic** | The collision model when the model has one (the exact brushes of a prop made with Hammer Pro), else the render mesh. | Selected |
| **Shape from** - **Collision model** | One brush per convex piece of the collision model. Refused for a model without one. | |
| **Shape from** - **Render mesh (convex pieces)** | Brushes grown from the convex parts of the visible mesh: close to the model, approximate on curved or hollow shapes. | |
| **Put the brushes in** | **func_detail** (a new one), or **The world** (grouped when there are several brushes). | func_detail |
| **Keep the prop** | Leaves the prop in the map next to the brushes. | Off |

These choices are saved (`unprop_shape`, `unprop_detail`, `unprop_keep_prop` in `[lab]`). **Convert** (`Enter`) runs it, **Cancel** (`Escape`) closes the window.

Each brush face takes the material and texture alignment of the model triangles lying on it; faces the model does not draw (hidden faces, the nodraw and tool faces of the original brushes) get `tools/toolsnodraw`. The new brushes are selected, the prop is removed unless you keep it, all in one undo step. A toast tells how many brushes, textured faces and nodraw faces were made, how many brushes only approximate the model, and how many parts were too small or too flat to become a brush.

Limits: at most 20000 render triangles to rebuild from, and at most 4096 brushes per model. A whole Source map compiles at most 8192 brushes (and 65536 brush sides), so one model may use half of that budget and no more: a model over the limit is refused with its real brush count, and the way out is to simplify the model, convert it in parts, or keep it as a prop. When a conversion takes the map over 8192 brushes, a warning says so.

## Tips

- A prop made by Propper with collision enabled converts back to its exact original brushes with **Automatic** or **Collision model**: Propper's collision model is made of them.
- Put the props you make in a content pack with **Build and save as content**: the models are in `models/hammerpro/` of the game (see [Build and save as content](build-content-release.md)).
- Through MCP, `run_action brushes_to_prop` and the `prop_to_brushes` tool do the same, and the LOD options are the settings `lab.model_lod.enabled`, `lab.model_lod.levels` and `lab.model_lod.reduction`; `preview_prop_lods` previews the levels of the selected brushes (see the [MCP tool reference](../../MCP.md)).

## FAQ

**Are the source materials overwritten?** No. Existing `VertexLitGeneric` materials are reused at their original paths by default; their files are not overwritten or duplicated in the export folder. Keep their game/addon content available when installing the prop. Converted/baked materials use separate VMTs and VTFs under the chosen `$cdmaterials` folder. Uncheck the reuse option for a complete copied material set. Existing Source VTF bytes are preserved, including mipmaps, alpha and animation frames. Brush-lighting shaders are adapted for model lighting; displacement blend materials are baked.

**"studiomdl was not found in the game's bin folder".** Propper compiles with the studiomdl of Garry's Mod unless another model compiler is set in **Settings > Compile**: check the game folder in **Settings > Game**. The [model import](model-import.md) does not need it.

**The prop compiled but the brushes are still there.** The console shows the studiomdl output; "The model compiled but the brushes could not be replaced" gives the reason.

**Unpropper says "No part of the model is large enough to make a brush".** The model is made of thin or tiny parts; try another **Shape from** choice.

**Does it work in automated runs (`--script`)?** No: studiomdl writes into the game, so automated runs do not compile models.

## Related pages

- [Make a prop with Propper](../guides/make-a-prop-with-propper.md)
- [Model import](model-import.md)
- [Model browser](model-browser.md)
- [Displacement tool](displacement-tool.md)
- [Brush operations](brush-operations.md)
- [Settings reference](../reference/settings.md)

---
[Back to the documentation index](../README.md)
