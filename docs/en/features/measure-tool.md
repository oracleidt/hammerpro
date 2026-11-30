# Measure tool

The Measure tool measures a distance without selecting or changing anything. Open it with the **Measure** button in the tool strip or **Tools > Arrange > Measure tool** (action `tool_measure`).

- **2D views**: drag from one point to another. The points snap to the grid; hold `Alt` to measure without snapping.
- **3D view**: drag from one surface to another. The points are the surfaces under the mouse.
- The views show the line with its length in units and in meters (1 unit = 2.54 cm), and the distance along X, Y and Z.
- The tool panel and the status bar repeat the measure and give both points. **Clear** or `Escape` removes it; a new drag replaces it.

The measure stays visible in every view while you look around, until you clear it or leave the tool.

## MCP and scripts

`get_tool_options` on the Measure tool answers `length`, `delta`, `start` and `end`. `set_tool_options` sets `start` and `end` (`"x y z"`) or `clear`.

## Rotating around a point

To rotate objects around a point of your choice, use the movable pivot: the **Pivot** button of the Selection tool, or **Tools > Arrange > Movable pivot**. Drag its cross in a 2D view; rotations, scales, the Transform dialog and Paste special turn around it.
