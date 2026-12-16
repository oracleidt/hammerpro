[Documentation](../README.md) > Features > Brush operations | [Français](../../fr/features/brush-operations.md) | [Русский](../../ru/features/brush-operations.md) | [简体中文](../../zh/features/brush-operations.md)

# Brush operations

Commands that change brushes as a whole: carve, make hollow, merge, tie brushes to an entity and back to the world, convert to `func_detail`, nodraw on hidden faces, hint brushes, and the texture locks that decide how textures follow transforms.

All of them are in the **Tools** menu (except **Make hint brush**, only in the [command palette](command-palette.md)) and work on the current selection. Each one is a single undo step.

## Command summary

| Command | Default shortcut | Needs |
|---|---|---|
| **Carve** | `Ctrl+Shift+C` | one or more brushes |
| **Make hollow** | `Ctrl+H` | one or more brushes |
| **Merge brushes** | `Ctrl+Shift+M` | at least two brushes |
| **Merge into convex solid** | none | at least two brushes |
| **Intersect brushes** | `Ctrl+Shift+K` | at least two brushes |
| **Union of brushes** | none | at least two brushes |
| **Tie to entity** | `Ctrl+T` | a selection |
| **Tie each to its own entity** | `Ctrl+Shift+T` | a selection with world brushes |
| **Move to world** | `Ctrl+Shift+W` | brushes of brush entities |
| **Make func_detail** | `Ctrl+Alt+D` | a selection with world brushes |
| **Nodraw on hidden faces...** | none | nothing (scans the whole map) |
| **Make hint brush** | none (command palette) | faces selected with the texture tool |
| **Texture lock** | `Shift+L` | |
| **Texture scale lock** | `Shift+K` | |

When a command needs brushes and none are selected, the notice **Select one or more brushes first** (or **Select at least two brushes**) shows. Shortcuts can be changed in **Settings > Keyboard** (see [Keyboard shortcuts](keyboard-shortcuts.md)).

## Carve

**Tools > Carve** (`Ctrl+Shift+C`) subtracts the selected brushes from the world brushes they intersect, like Hammer's Carve.

- The selected (carving) brushes are not changed. Keep them or delete them afterwards.
- Only visible world brushes are cut: brushes of entities and hidden brushes are left alone.
- The cut brushes are split into several convex pieces with new face ids. Overlays and `env_cubemap` face lists follow: a face cut into pieces is replaced by all of them, a face carved away entirely is removed from the list.
- The brushes are cut in parallel on every processor core, so carving through hundreds of brushes at once stays quick.

Carve makes many small brushes. For simple openings, the [extrude / carve tool](extrude-tool.md) (an outline clicked on one face, carved into that brush only, with as few pieces as possible), the [clipping tool](clip-tool.md) or several block brushes often give cleaner geometry.
- Displacements on the carved brushes are kept on every piece, like with the clip tool (see [Clip tool](clip-tool.md)); **Intersect** keeps them too.

## Make hollow

**Tools > Make hollow** (`Ctrl+H`) turns each selected brush into walls. A small window asks for the **Wall thickness**:

| Field | What it does | Default |
|---|---|---|
| **Wall thickness** | Thickness of the walls in units, from -4096 to 4096. A negative value hollows outward: the walls are built outside the brush, so the original volume becomes the inside room. | 32 |
| **OK** / `Enter` | Hollows the selection. | |
| **Cancel** / `Esc` | Closes without change. | |

The thickness field has the keyboard focus when the window opens, so you can type the value and press `Enter`. The walls of each world brush are grouped (like Hammer) and selected. If a brush is too small for the thickness, nothing changes and an error is shown. Overlay and cubemap face lists move to the outer faces of the walls.

## Merge brushes

**Tools > Brush operations > Merge brushes** (`Ctrl+Shift+M`) joins the selected brushes into one brush, only when their union is already convex (Hammer++'s "Merge brushes"). Every face keeps the texture of the face it comes from.

- If the union is not convex, nothing changes and a warning suggests **Merge into convex solid**. The check is exact up to 0.02 units: a step or a notch, even one unit deep, is never filled in.
- The brushes must all be world brushes or all belong to the same entity, else the warning **The brushes must all be world brushes or belong to the same entity** shows.

## Merge into convex solid

**Tools > Brush operations > Merge into convex solid** wraps the selected brushes in their convex hull, even when that adds volume. The result replaces the first brush (same id, owner and editor data) and the others are deleted.

## Intersect brushes

**Tools > Brush operations > Intersect brushes** (`Ctrl+Shift+K`) keeps only the volume shared by all the selected brushes. The result is one convex brush that replaces the first selected brush (same id, owner and editor data); the others are deleted.

- Faces that survive keep their texture. The new cut faces take the texture of the face that cut them, like Carve.
- If the brushes do not overlap (touching is not enough), nothing changes and the warning **The brushes do not overlap: there is no shared volume to keep** shows.
- The brushes must all be world brushes or all belong to the same entity, else the warning **The brushes must all be world brushes or belong to the same entity** shows.

## Union of brushes

**Tools > Brush operations > Union of brushes** joins the selected brushes into the fewest convex brushes that cover exactly their union, without adding any volume (unlike **Merge into convex solid**).

1. Overlapping brushes are cut so that they no longer overlap, and the parts hidden inside another brush are removed.
2. Touching neighbors are merged back into one brush whenever their union is convex (exactly, as for **Merge brushes**: a one unit step is kept).

So two overlapping boxes in line become one box, while an L shape stays two brushes that touch without overlapping. Each brush keeps its id when it still has a piece; brushes entirely inside others are deleted. The new pieces keep the owner and editor data of the brush they come from and are selected when it was. When nothing can be joined, the warning **Nothing to join** shows. The same owner rule as **Merge brushes** applies. One undo step. The cutting runs on every processor core and pairs that can never form a convex brush are skipped at once, so a union of several hundred brushes takes a fraction of a second.

## Tie to entity

**Tools > Tie to entity** (`Ctrl+T`) behaves like Hammer:

- With exactly one brush entity among the selection plus other brushes, those brushes are added to that entity, which keeps its class and keys.
- With a single brush entity selected alone, its properties open.
- Otherwise the selection is tied to a new brush entity of the **Default brush entity** class (setting `default_brush_entity`, default `func_detail`, in **Settings > Editing > New objects**), with the default keyvalues of that class from the FGD.
- When the FGD class has an `origin` key (`func_tracktrain`, `func_tanktrain`, `func_rotating`, `func_door_rotating`...), the new entity gets it at the center of its brushes, like Hammer. The game moves and turns the entity around that point: a train puts it on its `path_track` nodes (raised by its `height` key). **Tools > Arrange > Center origins** moves it back to the center later.

Brushes taken from other brush entities move to the entity, and brush entities left without brushes are deleted. The entity is selected and the **Entity properties** panel opens (see [Entity properties](entity-properties.md)).

## Tie each to its own entity

**Tools > Brush operations > Tie each to its own entity** (`Ctrl+Shift+T`, Hammer++) puts every selected world brush into its own new entity of the default brush entity class. Brushes that already belong to an entity are left alone. The new entities are selected and the entity panel opens.

## Move to world

**Tools > Move to world** (`Ctrl+Shift+W`) moves the brushes of the selected brush entities back to the world. Brush entities left without brushes are deleted. The moved brushes are selected.

## Make func_detail

**Tools > Brush operations > Make func_detail** (`Ctrl+Alt+D`, also the **To func_detail** toolbar button and the right click menu of the views) turns the selected world brushes into `func_detail` in one undo step, whatever the default brush entity class is: one entity per selection (or per cluster of touching brushes), groups, visgroups and textures kept, brushes already in a `func_detail` left alone. It first checks with the leak flood that none of the brushes seals the map and asks before converting those that do. If the selection is already a `func_detail`, the notice **The selection is already a func_detail** shows. **Tools > Brush operations > Select func_detail candidates...** finds the brushes worth converting. Everything is described in [func_detail](func-detail.md).

## Nodraw on hidden faces

**Tools > Brush operations > Nodraw on hidden faces...** searches the whole map for brush faces entirely covered by other brushes, which can never be seen.

1. The search runs in the background (**Searching for hidden faces...** in the console).
2. The faces found are selected and the [texture application tool](texture-tool.md) becomes active so you can check them in the views.
3. A window says how many faces were found. **Apply nodraw** gives them `tools/toolsnodraw`, **Cancel** closes it.

Rules used by the search:

- Candidates are faces of visible world and `func_detail` brushes that are not displacements and do not already have a tool texture.
- Covering brushes are visible world brushes without displacements and without see-through materials. Tool textures other than nodraw, black and skybox count as see-through, as do material names containing glass, water, window, fence, grate, chainlink, translucent or alpha.
- A `func_detail` never hides anything, so faces between two `func_detail` brushes are left alone.

If a brush involved changed between the search and **Apply nodraw**, nothing is applied and **The map changed since the search: run it again** shows.

## Make hint brush

**Make hint brush** (command palette only) turns brushes into hint brushes: select the faces that must become hint faces with the [texture application tool](texture-tool.md), then run the command. Those faces get `TOOLS/TOOLSHINT` and every other face of their brushes `TOOLS/TOOLSSKIP`. Without selected faces, the notice **Select the faces that become hint faces with the texture tool first** shows. The console reports how many hint brushes were made.

## Texture lock and texture scale lock

| Option | What it does | Default |
|---|---|---|
| **Texture lock** (`Shift+L`, `texture_lock`) | Textures follow brushes when they are moved, rotated, scaled or flipped. Off, textures stay fixed in the world (and are reset to world alignment when a rotated face can no longer use them). | on |
| **Texture scale lock** (`Shift+K`, `texture_scale_lock`) | Scaling a brush also scales its texture. Only used with texture lock on. Without it, the texture keeps its scale and stays anchored at the brush center. | off |

Both are in the **Tools** menu, in **Settings > Editing > Behavior**, and the Transform dialog shows texture lock with a **Toggle** button (see [Transform and align](transform-align.md)). They are saved in the `[edit]` table of `settings.toml`.

## MCP

For AI assistants: `carve`, `hollow`, `merge_brushes` (`convex_hull` true for Merge into convex solid), `intersect_brushes`, `union_brushes`, `tie_to_entity`, `move_to_world`, `make_func_detail`, `select_detail_candidates`, `make_hint_brushes`, `find_hidden_faces`, `apply_nodraw` and `run_action` for the other commands. See the [MCP tool reference](../../MCP.md).

## Fill with water

**Tools > Fill with water** (`Ctrl+Alt+W`, `fill_with_water`) turns the selected brushes into water: their top faces get a water material and the other faces nodraw. With displacements in the selection, it adds one water brush over the selection, from its lowest point up to the lowest point of its rim, so the water does not overflow. The material is the first water material the game has (`nature/water_canals_water2` in GMod); setting `mesh.water_material` chooses another.

## Tips

- Use a negative thickness in **Make hollow** to turn a block drawn at the size of a room into that room with its walls outside.
- Run **Nodraw on hidden faces...** before a final compile: hidden faces cost rendering and lightmap space for nothing.
- `Ctrl+T` with an existing brush entity and new brushes selected adds them to that entity: handy to extend a door or a `func_detail`.
- Set **Default brush entity** to the class you use most (for example `func_brush`) so `Ctrl+T` and `Ctrl+Shift+T` create it directly.

## FAQ

**Carve did nothing on my func_detail.** Carve only cuts world brushes. Use **Move to world** first, carve, then tie the pieces again.

**Merge brushes says the shape is not convex.** Merged brushes must form a convex brush. Use **Merge into convex solid** if adding volume is fine, or keep them as separate brushes.

**Union of brushes leaves several brushes.** The result is made of convex brushes only, so a non convex union (an L, a T) needs at least two. They no longer overlap or share internal faces.

**Make hollow fails.** The brush is too thin for the wall thickness. Lower the thickness or make the brush bigger.

**Why are the nodraw faces selected in the texture tool?** So you can check them before applying. Nothing changes until you click **Apply nodraw**.

## Related pages

- [Clipping tool](clip-tool.md)
- [Vertex tool](vertex-tool.md)
- [Transform and align](transform-align.md)
- [Groups](groups.md)
- [Entity properties](entity-properties.md)
- [Texture application](texture-tool.md)
- [Check for problems](check-problems.md)
- [func_detail](func-detail.md)
- [Actions and shortcuts](../reference/actions-shortcuts.md)

---
[Back to the documentation index](../README.md)

## Make a 3D skybox from the selection

**Tools > Make a 3D skybox from the selection** (`make_3d_skybox`) copies the selected part of the map at 1/16 scale, textures included, under the map, closes it with `tools/toolsskybox` walls and adds the `sky_camera` (scale 16) at the point that matches the world origin, so the copy shows around the map in game. Props in the copy get `modelscale` 0.0625. One undo step.

## Bridge two edges

**Tools > Bridge two edges** (`Ctrl+Alt+B`, `bridge_edges`) connects two brushes: pick one edge on each with the Select tool (**Pick: Edge**, Ctrl+click for the second), then bridge them. The new brush spans from the first edge to the second, 16 units thick, below the faces the edges belong to, with the material of the first brush. It works between edges at different heights (a ramp) and edges that are not parallel.

## Add trims

**Tools > Add trims...** (`add_trims`) puts boards of the current texture along the edges of walls, for example the corner boards of a wooden house. Select the outside wall faces (**Pick: Face**) or whole wall brushes (their textured side faces are used, nodraw sides are skipped), then set in the window:

- **Width**: how wide the boards are on the wall (8 units by default).
- **Thickness**: how far they stand out of the wall (2 units by default).
- **Edges**: **Corners and sides** (the vertical edges: house corners and wall ends), **Top**, **Bottom**.

The boards show in every view while the window is open, with their count. Where two selected faces make an outside corner, a corner post fills the gap between their boards; at inside corners the boards butt against each other without overlapping, and top and bottom boards stop at the corner boards. **Apply** creates them as brushes, grouped and selected, in one undo step. The window remembers its values (`brush.trim`). MCP: `add_trims` (faces or solids, `width`, `thickness`, `vertical`, `top`, `bottom`, `material`, `dry_run`).
