# Catwalk tool

The Catwalk tool builds catwalks with rails out of brushes along a path you draw, like the Pipe and Road tools. Open it with the **Catwalk** button in the tool strip or **Tools > Curves and roads > Catwalk tool** (action `tool_catwalk`).

- Click points in a 2D view (they snap to the grid, `Alt` without snapping) or on surfaces in the 3D view. Each point is a corner of the path; the floor follows the height of the points, so a path can climb.
- `Enter` (or a double click, or **Build**) builds the catwalk, `Backspace` removes the last point, `Escape` clears the path.
- The views show the path and a wireframe of the brushes that will be built.

## Options

| Option | Default | What it does |
|---|---|---|
| **Width** | 64 | Width of the floor. |
| **Floor thickness** | 4 | Thickness of the floor under the path. |
| **Rail height** | 40 | Height of the handrail above the floor. |
| **Post spacing** | 64 | Largest distance between two posts; posts are spread evenly on each straight part. |
| **Post size** and **Rail size** | 2 | Thickness of the posts and of the rails. |
| **Middle rail** | On | Adds a second rail halfway up. |
| **Rails** | Both sides | Both sides, Left, Right or None. |

The catwalk uses the current material and is created as one group of world brushes, selected after the build. Turn it into `func_detail` (Tools > Brush operations > Convert to func_detail) to keep it out of the visibility calculation. Corners overlap the floors so there is no gap; very steep or vertical parts of the path are skipped.

## MCP and scripts

`set_tool_options` on the Catwalk tool takes `width`, `thickness`, `rail_height`, `post_spacing`, `post_size`, `rail_size`, `mid_rail` (on or off), `sides` (both, left, right, none), `points` (`"x y z; x y z; ..."`), and the actions `build` and `clear`. `get_tool_options` reads them back.
