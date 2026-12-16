[文档](../README.md) > 参考 > 操作与快捷键 | [English](../../en/reference/actions-shortcuts.md) | [Français](../../fr/reference/actions-shortcuts.md) | [Русский](../../ru/reference/actions-shortcuts.md)

<a id="actions-and-keyboard-shortcuts"></a>
# 操作与快捷键

Hammer Pro 1.1.5 中的每条命令都是一个*操作*（action）：菜单、工具栏、键盘快捷键、命令面板（`Ctrl+P`）、`--script` 脚本文件以及 MCP 服务器（`run_action`、`list_actions`）共用同一套操作条目。本页按菜单顺序列出全部 355 个操作。

各列说明：

- **命令**：英文界面中的命令名称（包含子菜单路径，如有）。
- **Id**：稳定标识符，用于 `settings.toml` 中的 `[keybindings]`、脚本以及 MCP 工具 `run_action`。
- **默认**：默认 **Hammer Pro** 快捷键方案中的快捷键。
- **Hammer** / **Hammer++**：在 **设置 > 键盘 > 快捷键方案** 中选择对应方案时的快捷键，仅列出与 Hammer Pro 方案不同的项（“（无）”表示该方案中未绑定快捷键）。

在使用 Hammer Pro 方案时，另有两组 Hammer 快捷键也可作为额外快捷键使用，因为它们不会与任何按键冲突：`Shift+Q`（**清除选择**）和 `Shift+R`（**显示网格**）。你自行修改的快捷键始终优先于所选方案。关于改键、冲突处理以及 `F1` 快捷键参考窗口，请参阅[键盘快捷键](../features/keyboard-shortcuts.md)。

不属于操作的按键（如使用 `W A S D` 飞行移动 3D 相机、鼠标手势、工具激活时的专用按键、玩家视图按键）将在各工具页面中说明：[相机与导航](../features/camera-navigation.md)、[选择工具](../features/selection-tool.md)、[玩家视图](../features/player-view.md)。

仅在[倒角工具](../features/bevel-tool.md)中，按 `Ctrl+B`（`snap_to_grid`）会对光标所在边开始倒角。在选择工具和顶点工具中，按 `Shift+J`（`tool_bevel`）会针对 3D 视图中光标所在的笔刷边或已选中的边打开倒角工具。


<a id="file-menu"></a>
## 文件菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 新建地图 | `new_map` | `Ctrl+N` |  |  |
| 打开地图... | `open_map` | `Ctrl+O` |  |  |
| 打开上次编辑的地图 | `open_last_map` |  |  |  |
| 关闭 | `close_map` | `Ctrl+F4` |  |  |
| 关闭其他地图 | `close_other_maps` |  |  |  |
| 保存 | `save_map` | `Ctrl+S` |  |  |
| 另存为... | `save_map_as` | `Ctrl+Shift+S` |  |  |
| 另存为新版本... | `save_as_new_version` |  |  |  |
| 将地图导入当前地图... | `import_map` |  |  |  |
| 将所选内容导出为 VMF... | `export_selection` |  |  |  |
| 导出副本... | `export_copy` |  |  |  |
| 再次导出 | `export_again` | `Alt+B` |  |  |
| 导出 OBJ... | `export_obj` |  |  |  |
| 从游戏导入道具模型 | `import_from_game` |  |  |  |
| 打开归档文件... | `open_archive` |  |  |  |
| BSP 反编译器... | `open_bsp` |  |  |  |
| BSP 嗅探器... | `bsp_sniffer` |  |  |  |
| 导入模型 (FBX, OBJ, glTF)... | `import_model` |  |  |  |
| 批量导入模型... | `import_models_batch` |  |  |  |
| 编译并运行... | `run_map` | `Ctrl+F9` | `F9` | `F9` |
| 立即编译 | `compile_now` | `F9` | `Ctrl+F9` | `Ctrl+F9` |
| 取消编译 | `cancel_compile` |  |  |  |
| 批量编译... | `batch_compile` |  |  |  |
| 在游戏中运行地图 | `launch_game` |  |  |  |
| 在游戏中重新加载地图 | `reload_in_game` |  |  |  |
| 构建并保存为内容包... | `build_content` |  |  |  |
| 发布到创意工坊... | `publish_workshop` |  |  |  |
| 退出 | `exit` |  |  |  |
| 导入高度图... | `import_heightmap` |  |  |  |
| 导出高度图... | `export_heightmap` |  |  |  |
| 导入混合遮罩... | `import_blend_masks` |  |  |  |
| 导出混合遮罩... | `export_blend_masks` |  |  |  |

<a id="edit-menu"></a>
## 编辑菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 撤销 | `undo` | `Ctrl+Z` |  |  |
| 重做 | `redo` | `Ctrl+Y` |  |  |
| 查找实体... | `find_entities` | `Ctrl+Shift+F` |  |  |
| 在实体中查找并替换... | `find_replace_text` | `Ctrl+Alt+R` | `Ctrl+Shift+R` | `Ctrl+Shift+R` |
| 剪切 | `cut` | `Ctrl+X` |  |  |
| 复制 | `copy` | `Ctrl+C` |  |  |
| 粘贴 | `paste` | `Ctrl+V` |  |  |
| 选择性粘贴... | `paste_special` | `Ctrl+Shift+V` |  |  |
| 删除 | `delete` | `Delete` |  |  |
| 复制副本 | `duplicate` | `Ctrl+D` |  |  |
| 阵列复制... | `array_duplicate` | `Ctrl+Shift+D` |  |  |
| 复制键值 | `copy_keyvalues` |  |  |  |
| 粘贴键值 | `paste_keyvalues` |  |  |  |
| 全选 | `select_all` | `Ctrl+A` | `Ctrl+Shift+A` | `Ctrl+Shift+A` |
| 清除选择 | `select_none` | `Ctrl+Shift+A` | `Shift+Q` | `Shift+Q` |
| 反选 | `invert_selection` | `Ctrl+I` | `Ctrl+Shift+I` | `Ctrl+Shift+I` |
| 上一次面选择 | `face_selection_back` | `Alt+Z` |  |  |
| 下一次面选择 | `face_selection_forward` | `Alt+Y` |  |  |
| 选择模式 > 组 | `select_mode_groups` |  |  |  |
| 选择模式 > 对象 | `select_mode_objects` |  |  |  |
| 选择模式 > 固体 | `select_mode_solids` |  |  |  |
| 选择元素 > 整个对象 | `select_element_object` | `Shift+4` |  |  |
| 选择元素 > 顶点 | `select_element_vertex` | `Shift+1` |  |  |
| 选择元素 > 边 | `select_element_edge` | `Shift+2` |  |  |
| 选择元素 > 面 | `select_element_face` | `Shift+3` |  |  |
| 选择模式 > 忽略编组 | `toggle_ignore_groups` | `Ctrl+W` |  |  |
| 边选择 > 选择循环边 | `edge_select_loop` |  |  |  |
| 边选择 > 选择环形边 | `edge_select_ring` |  |  |  |
| 边选择 > 扩大选择 | `edge_grow` |  |  |  |
| 边选择 > 缩小选择 | `edge_shrink` |  |  |  |
| 边选择 > 选择边界 | `edge_select_boundary` |  |  |  |
| 属性 | `properties` | `Alt+Enter` |  |  |
| 编辑颜色... | `edit_color` | `C` |  |  |
| 设置显示颜色... | `set_display_color` |  |  |  |
| 随机显示颜色 | `random_display_colors` |  |  |  |
| 重置显示颜色 | `reset_display_colors` |  |  |  |
| 设置最大距离... | `set_max_distance` |  |  |  |
| 重命名并更新引用... | `rename_update_references` |  |  |  |

<a id="map-menu"></a>
## 地图菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 缩小网格 | `grid_smaller` | `[` |  |  |
| 放大网格 | `grid_larger` | `]` |  |  |
| 显示网格 | `toggle_grid` | `Shift+G` | `Shift+R` | `Shift+R` |
| 对齐网格 | `toggle_snap` | `Shift+W` |  |  |
| 面上的 3D 网格 | `toggle_grid_3d` | `P` |  |  |
| 网格 > 全局网格 | `grid_mode_global` |  |  |  |
| 网格 > 每视图独立网格 | `grid_mode_per_view` |  |  |  |
| 网格 > 自定义网格 | `grid_mode_custom` |  |  |  |
| 网格 > 所选对象的网格 | `grid_mode_selection` |  |  |  |
| 网格 > 从所选对象创建网格 | `grid_from_selection` |  |  |  |
| 网格 > 从面创建网格 | `grid_from_face` |  |  |  |
| 网格 > 将网格附着到所选对象 | `attach_grid` |  |  |  |
| 网格 > 分离所选对象的网格 | `detach_grid` |  |  |  |
| 网格 > 网格管理器... | `grid_manager` |  |  |  |
| 网格 > 将网格旋转 45 度 | `rotate_grid_45` |  |  |  |
| 网格 > 将网格对齐到所选边或面 | `align_grid_to_selection` |  |  |  |
| 检查问题 | `check_problems` | `Alt+P` |  |  |
| 实体报告 | `entity_report` |  |  |  |
| 转到笔刷或实体 ID... | `go_to_brush` | `Ctrl+Shift+G` |  |  |
| 声景... | `edit_soundscapes` |  |  |  |
| 地图资源 | `show_map_assets` |  |  |  |
| 检查泄漏 | `check_leaks` |  |  |  |
| 使用区域门封闭开口 | `seal_areaportal` |  |  |  |
| func_detail 建议... | `show_detail_suggestions` |  |  |  |
| 优化地图... | `show_optimize` |  |  |  |
| 分析优化情况 | `analyze_optimization` |  |  |  |
| 显示可视叶与传送门 | `toggle_visleaves` |  |  |  |
| 与另一张地图比较... | `compare_maps` |  |  |  |
| 插入实体图库 | `entity_gallery` |  |  |  |
| 加载泄漏点文件... | `load_pointfile` |  |  |  |
| 卸载点文件 | `unload_pointfile` |  |  |  |
| 加载传送门文件... | `load_portal_file` |  |  |  |
| 卸载传送门文件 | `unload_portal_file` |  |  |  |
| 传送门与可见性... | `show_portal_viewer` |  |  |  |
| 构建传送门（仅几何体） | `build_portals` | `Ctrl+Shift+P` |  |  |
| 加载导航网格... | `load_nav_mesh` |  |  |  |
| 地图属性... | `map_properties` |  |  |  |
| 地图信息 | `map_info` |  |  |  |
| 光照 > 重新生成立方体贴图 | `rebuild_cubemaps` |  |  |  |
| 光照 > 将立方体贴图写入已编译地图 | `write_cubemaps` |  |  |  |
| 光照 > 烘焙光照 | `bake_lighting` |  |  |  |
| 光照 > 在相机周围烘焙 | `bake_around_camera` |  |  |  |
| 光照 > 停止烘焙 | `stop_bake` |  |  |  |
| 光照 > 选择光照贴图比例过小的面 | `select_tiny_lightmap_faces` |  |  |  |
<a id="view-menu"></a>
## 视图菜单

| 命令 | ID | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 顶视图 | `view_top` | `F2` |  |  |
| 侧视图 | `view_side` | `F3` |  |  |
| 前视图 | `view_front` | `F4` |  |  |
| 3D 纹理视图 | `view_3d_textured` | `F5` |  |  |
| 3D 平面着色视图 | `view_3d_flat` | `Shift+F5` |  |  |
| 下一个 2D 视图 | `cycle_view_2d` | `Tab` |  |  |
| 2D 逻辑视图 | `view_logical` |  |  |  |
| 逻辑视图 | `show_logical_view` |  |  |  |
| 3D 渲染模式 > 纹理 | `render_textured` | `Alt+1` |  |  |
| 3D 渲染模式 > 平面着色 | `render_flat` | `Alt+2` |  |  |
| 3D 渲染模式 > 线框 | `render_wireframe` | `Alt+3` |  |  |
| 3D 渲染模式 > 纹理 + 网格边线 | `render_textured_wire` | `Alt+4` |  |  |
| 3D 渲染模式 > 光照预览 | `render_lit` | `Alt+5` |  |  |
| 3D 渲染模式 > 无着色纹理 | `render_unshaded` | `Alt+6` |  |  |
| 3D 渲染模式 > 平滑组 | `render_smoothing_groups` | `Alt+7` |  |  |
| 3D 渲染模式 > 光照贴图网格 | `render_lightmap_grid` | `Alt+8` |  |  |
| 3D 渲染模式 > 3D 色彩校正 | `render_color_corrected` | `Alt+9` |  |  |
| 3D 渲染模式 > 烘焙光照预览 | `render_baked` | `Ctrl+F5` |  |  |
| 3D 渲染模式 > 光线追踪光照预览 | `render_ray_traced` | `Ctrl+Shift+F5` |  |  |
| 显示模型 | `toggle_models` |  |  |  |
| 显示辅助体与精灵图 | `toggle_helpers` |  |  |  |
| 显示工具纹理 | `toggle_tool_textures` |  |  | `Ctrl+Shift+F2` |
| 背景图像... | `background_images` |  |  |  |
| 显示选项 > 3D 视图信息 | `toggle_view_info` | `O` |  |  |
| 显示选项 > 包围盒 | `toggle_bounds_overlay` |  |  |  |
| 显示选项 > 实际尺寸 | `toggle_real_dimensions` | `Alt+M` |  |  |
| 显示选项 > 显示覆盖层 | `toggle_overlays` |  |  |  |
| 显示选项 > 显示连接 | `toggle_connections` |  |  |  |
| 显示选项 > 显示编辑器对象 | `toggle_editor_objects` |  |  | `Alt+O` |
| 显示选项 > 显示实体图标 | `toggle_entity_icons` |  |  |  |
| 显示选项 > 显示点实体 | `toggle_point_entities` |  |  |  |
| 显示选项 > 在 2D 中显示实体标签 | `toggle_entity_names` |  |  |  |
| 显示选项 > 所有实体的辅助体 | `toggle_helpers_all` |  |  |  |
| 显示选项 > 显示绳索 | `toggle_ropes` |  |  |  |
| 显示选项 > 模拟绳索 | `simulate_ropes` |  |  |  |
| 显示选项 > 渲染特效 | `toggle_render_effects` |  |  |  |
| 显示选项 > 天空预览 | `toggle_sky_preview` |  |  |  |
| 显示选项 > 3D 天空盒 | `toggle_skybox_3d` | `Alt+V` |  |  |
| 显示选项 > 碰撞模型 | `toggle_collision_models` |  |  |  |
| 显示选项 > 雾效预览 | `toggle_fog_preview` |  |  |  |
| 显示选项 > 动态材质 | `toggle_animated_materials` |  |  |  |
| 显示选项 > 模型动画 | `toggle_animated_models` |  |  |  |
| 显示选项 > 模型渐隐 | `toggle_model_fade` |  |  |  |
| 显示选项 > 不透明材质 | `toggle_opaque_materials` |  |  |  |
| 显示选项 > 可行走坡面 | `toggle_walkable` |  |  |  |
| 显示选项 > 显示置换 | `toggle_displacements` |  |  |  |
| 显示选项 > 半径剔除 | `toggle_radius_culling` |  |  |  |
| 显示选项 > 高亮显示无效笔刷 | `toggle_invalid_brushes` |  |  |  |
| 显示选项 > 在游戏中使用预览的天空相机 | `use_sky_camera_in_game` |  |  |  |
| 显示选项 > 2D 视图中的置换网格 | `toggle_disp_mesh_2d` |  |  |  |
| 显示选项 > 置换可行走性 | `toggle_disp_walkable` |  |  |  |
| 显示选项 > 显示无绘制 (Nodraw) 面 | `toggle_nodraw` |  |  |  |
| 显示选项 > 显示模型碰撞体 | `toggle_collision_only` |  |  |  |
| 显示选项 > 水体预览 | `toggle_water_preview` |  |  |  |
| 显示选项 > 细节道具预览（草地） | `toggle_detail_preview` |  |  |  |
| 显示选项 > 雾效体积预览 | `toggle_fog_volumes` |  |  |  |
| 显示选项 > 雾效体积纹理 | `toggle_fog_volume_texture` |  |  |  |
| 显示选项 > 鱼群预览 | `toggle_fish_preview` |  |  |  |
| 显示选项 > 游动鱼群 | `toggle_fish_swim` |  |  |  |
| 显示选项 > 立方体贴图反射 | `toggle_cubemaps` |  |  |  |
| 显示选项 > 昼夜时段预览 | `toggle_time_of_day` |  |  |  |
| 显示选项 > 置换表面等高线 | `toggle_contour_lines` |  |  |  |
| 创建昼夜循环 | `create_day_night_cycle` |  |  |  |
| 显示选项 > 2D 中的对象颜色 | `toggle_object_colors_2d` |  |  |  |
| 显示选项 > 3D 线框与平面着色中的对象颜色 | `toggle_object_colors_3d` |  |  |  |
| 显示选项 > 着色区分 func_detail 笔刷 | `toggle_detail_tint` |  |  |  |
| 显示选项 > 显示可见簇 | `toggle_pvs` |  |  |  |
| 显示选项 > 显示导航网格 | `toggle_nav_mesh` |  |  |  |
| 显示选项 > 显示粒子 | `toggle_particles` |  |  |  |
| 显示选项 > 仅显示所选对象的粒子 | `toggle_particles_selected` |  |  |  |
| 显示选项 > 预览体积特效 | `toggle_entity_fx` |  |  |  |
| 显示选项 > 玩家视角 | `toggle_player_view` | `F6` |  |  |
| 显示选项 > 预览 color_correction 实体 | `toggle_color_correction_preview` |  |  |  |
| 环境预览 > 显示声景 | `toggle_soundscape_view` |  |  |  |
| 环境预览 > 在玩家视角中试听声景 | `toggle_soundscape_hearing` |  |  |  |
| 隐藏所选 | `hide_selected` | `H` |  |  |
| 隐藏未选 | `hide_unselected` | `Ctrl+Shift+H` |  |  |
| 取消全部隐藏 | `unhide_all` | `U` |  |  |
| 使用隔离区 | `toggle_cordon` |  |  |  |
| 移至可见组... | `move_to_visgroup` |  |  |  |
| 从所有可见组中移除 | `remove_from_all_visgroups` |  |  |  |
| 将隐藏对象创建为可见组 | `hidden_to_visgroup` |  |  |  |
| 2D 视图居中于所选内容 | `center_2d` | `Ctrl+E` |  |  |
| 3D 视图居中于所选内容 | `center_3d` | `Ctrl+Shift+E` |  |  |
| 最大化视图 | `maximize_view` | `Shift+Z` |  |  |
| 最大化窗口 | `toggle_fullscreen` | `F11` |  |  |
| 放大 2D 视图 | `zoom_2d_in` | `+` |  |  |
| 缩小 2D 视图 | `zoom_2d_out` | `-` |  |  |
| 重置视图分割 | `reset_view_splits` |  | `Ctrl+A` | `Ctrl+A` |
| 缩短绘制距离 | `far_plane_closer` |  |  |  |
| 延长绘制距离 | `far_plane_farther` |  |  |  |
| 平滑 3D 相机 | `toggle_camera_smoothing` |  |  |  |
| 面板 > 纹理浏览器 | `show_texture_browser` |  |  |  |
| 面板 > 模型浏览器 | `show_model_browser` |  |  | `Shift+F10` |
| 面板 > 实体属性 | `show_entity_properties` |  |  |  |
| 面板 > 可见组 | `show_visgroups` |  |  |  |
| 面板 > 大纲视图 | `show_outliner` |  |  |  |
| 面板 > 撤销历史 | `show_history` |  |  |  |
| 面板 > 工具栏 | `show_toolbar` |  |  |  |
| 面板 > 工具箱 | `show_tool_palette` |  |  |  |
| 面板 > 状态栏 | `show_status_bar` |  |  |  |
| 面板 > 双列显示工具箱 | `tool_palette_two_columns` |  |  |  |
| 面板 > 双行显示工具栏 | `toolbar_two_rows` |  |  |  |
| 面板 > 重置工具栏 | `reset_toolbar` |  |  |  |
| 面板 > 声音浏览器 | `show_sound_browser` |  |  | `Shift+F12` |
| 面板 > 粒子浏览器 | `show_particle_browser` |  |  | `Shift+F11` |
| 面板 > 粒子预览... | `particle_preview` |  |  |  |
| 面板 > 光照 | `show_lighting` |  |  |  |
| 面板 > 预置件 | `show_prefabs` |  |  |  |
<a id="tools-menu"></a>
## 工具菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 查找并替换纹理... | `replace_textures` | `Ctrl+Shift+R` | (无) | (无) |
| 编组 | `group` | `Ctrl+G` |  |  |
| 取消编组 | `ungroup` | `Ctrl+U` |  |  |
| 绑定为实体 | `tie_to_entity` | `Ctrl+T` |  |  |
| 移回世界 | `move_to_world` | `Ctrl+Shift+W` |  |  |
| 转为 func_detail | `convert_to_detail` | `Ctrl+Alt+D` |  |  |
| 选择 func_detail 候选对象... | `select_detail_candidates` |  |  |  |
| 挖切 (Carve) | `carve` | `Ctrl+Shift+C` |  |  |
| 抽壳 (Make Hollow) | `make_hollow` | `Ctrl+H` |  |  |
| 合并为凸固体 | `merge_convex` |  |  |  |
| 将所选内容对齐到网格 | `snap_to_grid` | `Ctrl+B` |  |  |
| 变换... | `transform_dialog` | `Ctrl+M` |  |  |
| 纹理锁定 | `toggle_texture_lock` | `Shift+L` |  |  |
| 纹理缩放锁定 | `toggle_texture_scale_lock` | `Shift+K` |  |  |
| 移动到地面 | `move_to_floor` | `Alt+N` |  |  |
| 移动到天花板 | `move_to_ceiling` | `Alt+U` |  |  |
| 将每个对象分别对齐到网格 | `snap_to_grid_individually` | `Ctrl+Shift+B` |  |  |
| 居中原点 | `center_origins` |  |  |  |
| 随机 Z 轴旋转 | `random_rotate` |  |  |  |
| 随机 Z 轴旋转选项... | `random_rotate_dialog` |  |  |  |
| 可移动枢轴 | `toggle_pivot` |  |  |  |
| 移动到地面并贴合表面 | `move_to_floor_aligned` | `Ctrl+Alt+N` |  |  |
| 移动到天花板并贴合表面 | `move_to_ceiling_aligned` | `Ctrl+Alt+U` |  |  |
| 合并笔刷 | `merge_brushes` | `Ctrl+Shift+M` |  |  |
| 笔刷求交 | `intersect_brushes` | `Ctrl+Shift+K` |  |  |
| 笔刷并集 | `union_brushes` |  |  |  |
| 内嵌面... | `inset_face` |  |  |  |
| 交互式内嵌 (I) | `inset_interactive` | `I` |  |  |
| 交互式挤出 (E) | `extrude_interactive` | `E` |  |  |
| 沿法线挤出 | `extrude_along_normal` | `Alt+Shift+E` |  |  |
| 挤出方向：下一个（各面法线、平均法线、坐标轴） | `extrude_cycle_direction` |  |  |  |
| 挤出时扩展笔刷 | `toggle_extrude_grow` |  |  |  |
| 将隐藏面设为 Nodraw... | `nodraw_hidden_faces` |  |  |  |
| 将置换下方的方块设为 Nodraw | `nodraw_under_displacements` | `Ctrl+Alt+C` |  |  |
| 用水填充 | `fill_with_water` | `Ctrl+Alt+W` |  |  |
| 从所选内容创建 3D 天空盒 | `make_3d_skybox` |  |  |  |
| 桥接两条边 | `bridge_edges` | `Ctrl+Alt+B` |  |  |
| 已编译三角形 | `toggle_compiled_triangles` |  |  |  |
| 修剪覆盖层面 | `trim_overlay_faces` |  |  |  |
| 分别绑定为独立实体 | `tie_each_to_entity` | `Ctrl+Shift+T` |  |  |
| 编辑曲线 | `curve_edit` |  |  |  |
| 编辑道路 | `road_edit` |  |  |  |
| 人行道生成器... | `road_sidewalk` |  |  |  |
| 路缘石与排水沟生成器... | `road_curb` |  |  |  |
| 将地形混合到道路... | `road_terrain` |  |  |  |
| 编辑道路细节... | `roadside_edit` |  |  |  |
| 对齐 > 左对齐 | `align_left` |  |  |  |
| 对齐 > 右对齐 | `align_right` |  |  |  |
| 对齐 > 顶对齐 | `align_top` |  |  |  |
| 对齐 > 底对齐 | `align_bottom` |  |  |  |
| 对齐 > 水平居中对齐 | `align_center_horizontal` |  |  |  |
| 对齐 > 垂直居中对齐 | `align_center_vertical` |  |  |  |
| 翻转 > 沿 X 轴翻转 | `flip_x` |  |  |  |
| 翻转 > 沿 Y 轴翻转 | `flip_y` |  |  |  |
| 翻转 > 沿 Z 轴翻转 | `flip_z` |  |  |  |
| 翻转 > 水平翻转 | `flip_horizontal` | `Ctrl+L` |  |  |
| 翻转 > 垂直翻转 | `flip_vertical` |  | `Ctrl+I` | `Ctrl+I` |
| 在所选点之后插入路径点 | `path_insert_point` |  |  |  |
| 移除路径点并重新连接 | `path_remove_point` |  |  |  |
| 放置在目标上方 | `place_on_top` | `Alt+T` |  |  |
| 靠墙放置 | `place_against_wall` | `Alt+L` |  |  |
| 靠墙放置（背向墙面） | `place_against_wall_away` | `Alt+Shift+L` |  |  |
| 放置在目标旁 | `place_next_to` | `Alt+X` |  |  |
| 沉降悬空对象 | `settle_floating` | `Alt+Shift+N` |  |  |
| 贴合地面（支撑物） | `fit_to_ground` | `Alt+G` |  |  |
| 形状预览 | `show_shape_preview` | `Alt+Shift+M` |  |  |
| 创建预置件... | `create_prefab` | `Ctrl+R` |  |  |
| 按原始尺寸插入预置件 | `insert_original_prefab` | `Alt+Shift+C` |  |  |
| 按材质散布... | `scatter_by_material` |  |  |  |
| 物理放置（下落并稳定） | `physics_placement` |  |  |  |
| 将笔刷转换为道具 | `brushes_to_prop` |  |  |  |
| 将道具转换为笔刷... | `prop_to_brushes` |  |  |  |
| 生成导航网格 | `generate_nav_mesh` |  |  |  |
| 合并道具... | `combine_props` |  |  |  |
| 道具选项 (Propper)... | `propper_options` |  |  |  |
| 着色器编辑器... | `shader_editor` |  |  |  |
| VTF 编辑器... | `vtf_editor` |  |  |  |
| 发送到 Blender | `send_to_blender` |  |  |  |
| 从 Blender 更新 | `pull_from_blender` |  |  |  |
| 停止 Blender 实时联动 | `stop_blender_link` |  |  |  |
| 安装 Blender 插件 | `install_blender_addon` |  |  |  |
| 启动与 Garry's Mod 的实时联动 | `live_link_start` |  |  |  |
| 停止实时联动 | `live_link_stop` |  |  |  |
| 实时联动状态... | `live_link_panel` |  |  |  |
| 在游戏中触发输入... | `live_link_fire_input` |  |  |  |
| 将玩家传送到 3D 相机 | `live_link_teleport` |  |  |  |
| 将玩家送回原位 | `live_link_teleport_back` |  |  |  |
| 玩家跟随 3D 相机 | `live_link_camera_to_game` |  |  |  |
| 3D 相机跟随玩家 | `live_link_camera_from_game` |  |  |  |
| 重新将所有更改发送到游戏 | `live_link_resync` |  |  |  |
| 从 Garry's Mod 移除实时联动附加组件 | `live_link_remove_addon` |  |  |  |
| 声音编辑器... | `sound_editor` |  |  |  |
| 色彩校正编辑器... | `color_correction_editor` |  |  |  |
| 实例化 > 从所选内容创建实例... | `create_instance` | `Alt+S` |  |  |
| 实例化 > 编辑实例 | `edit_instance` |  |  |  |
| 实例化 > 折叠所选实例 | `collapse_instances` |  |  |  |
| 实例化 > 折叠所有实例... | `collapse_all_instances` |  |  |  |
| 实例化 > 实例：隐藏 | `instances_hidden` |  |  |  |
| 实例化 > 实例：着色 | `instances_tinted` |  |  |  |
| 实例化 > 实例：正常 | `instances_normal` |  |  |  |
| 选择工具 | `tool_select` | `Shift+S` |  |  |
| 相机工具 | `tool_camera` | `Shift+C` |  |  |
| 实体工具 | `tool_entity` | `Shift+E` |  |  |
| 方块工具 | `tool_block` | `Shift+B` |  |  |
| 纹理应用 | `tool_texture` | `Shift+A` |  |  |
| 应用当前纹理 | `apply_current_texture` | `Shift+T` |  |  |
| 贴花工具 | `tool_decal` | `Shift+D` |  |  |
| 覆盖层工具 | `tool_overlay` | `Shift+O` |  |  |
| 裁剪工具 | `tool_clip` | `Shift+X` |  |  |
| 切片工具 | `tool_slice` | `Shift+Y` |  |  |
| 挤出工具 | `tool_extrude` | `Shift+I` |  |  |
| 倒角工具 | `tool_bevel` | `Shift+J` |  |  |
| 顶点工具 | `tool_vertex` | `Shift+V` |  |  |
| 置换工具 | `tool_displacement` | `Shift+P` |  |  |
| 多边形工具 | `tool_polygon` | `Shift+N` |  |  |
| 曲线工具 | `tool_curve` | `Shift+U` |  |  |
| 道路工具 | `tool_road` |  |  |  |
| 管道工具 | `tool_pipe` |  |  |  |
| 走道工具 | `tool_catwalk` |  |  |  |
| 样条工具 | `tool_spline` |  |  |  |
| 隔离区工具 | `tool_cordon` |  |  |  |
| 测量工具 | `tool_measure` |  |  |  |
| 路径工具 | `tool_path` |  |  |  |
| 撒布工具 | `tool_sprinkle` |  |  |  |
| 分割面 | `vertex_split_face` | `Ctrl+F` |  |  |
| 缩放顶点... | `vertex_scale` | `Alt+E` |  |  |
| 焊接所选顶点 | `vertex_weld` |  |  |  |
| 按距离焊接顶点 | `vertex_weld_distance` |  |  |  |
| 移除退化面和边 | `vertex_cleanup` |  |  |  |
| 滑动循环边... | `edge_slide` |  |  |  |
| 旋转顶点... | `vertex_rotate` |  |  |  |
| 平滑置换循环 | `disp_smooth_loop` |  |  |  |
| 设置置换循环高度 | `disp_loop_height` |  |  |  |
| 细分置换 | `disp_subdivide` |  |  |  |
| 反转置换 Alpha | `disp_invert_alpha` |  |  |  |
| 为置换添加噪点... | `disp_noise` |  |  |  |
| 对置换应用分形噪点... | `disp_fractal_noise` |  |  |  |
| 置换热侵蚀... | `disp_thermal_erosion` |  |  |  |
| 置换水力侵蚀... | `disp_hydraulic_erosion` |  |  |  |
| 混合置换高度 | `disp_blend_heights` |  |  |  |
| 限制置换坡度 | `disp_limit_slope` |  |  |  |
| 使置换坡度均匀 | `disp_uniform_slope` |  |  |  |
| 按坡度选择置换 | `disp_select_by_slope` |  |  |  |
| 置换转网格... | `disp_to_mesh` |  |  |  |
| 生成地形... | `generate_terrain` |  |  |  |
| 网格转置换... | `mesh_to_disp` |  |  |  |
| 使置换贴合网格... | `disp_conform_mesh` |  |  |  |
| 用置换平铺所选区域... | `disp_tile_selection` |  |  |  |
| UV 锁定（顶点工具） | `toggle_uv_lock` |  |  |  |
| 从磁盘重新加载内容 | `reload_content` |  |  |  |
| 重建内容索引 | `rebuild_content_index` |  |  |  |
| MCP 服务器 | `toggle_mcp_server` |  |  |  |
| 在 Claude、Codex 和 Gemini 中安装 MCP | `mcp_install` |  |  |  |
| MCP... | `mcp_panel` |  |  |  |
| 命令面板... | `command_palette` | `Ctrl+P` |  |  |
| 选项... | `settings` | `Ctrl+,` |  |  |

<a id="window-menu"></a>
## 窗口菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 布局 > 保存布局... | `save_layout` |  |  |  |
| 布局 > 重置布局 | `reset_layout` |  |  |  |
| 控制台 | `show_console` | `` ` `` |  |  |
| 下一张地图 | `next_map` | `Ctrl+Tab` |  |  |
| 上一张地图 | `previous_map` | `Ctrl+Shift+Tab` |  |  |

<a id="help-menu"></a>
## 帮助菜单

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 快捷键 | `keyboard_shortcuts` | `F1` |  |  |
| 文档 | `open_docs` |  |  |  |
| 报告问题 | `report_issue` |  |  |  |
| 检查更新... | `check_for_updates` |  |  |  |
| 复制性能报告 | `copy_performance_report` |  |  |  |
| 实体帮助 | `entity_help` |  |  |  |
| 关于 Hammer Pro | `about` |  |  |  |

<a id="particle-editor-tools--content-and-editors"></a>
## 粒子编辑器（工具 > 内容与编辑器）

| 操作 | 快捷键 | 功能说明 |
|---|---|---|
| `particle_editor` | 无 | 打开集成的 PCF 编辑器；当所选实体的粒子文件可以在不丢弃未保存编辑的情况下加载时，自动选中该实体的粒子效果。 |

参见[粒子](../features/particles.md)。

<a id="command-palette-only"></a>
## 仅限命令面板

| 命令 | Id | 默认 | Hammer | Hammer++ |
|---|---|---|---|---|
| 局部空间操纵器 | `toggle_gizmo_local` | `Ctrl+J` |  |  |
| 循环切换操纵器模式（移动、旋转、缩放） | `cycle_gizmo_mode` |  |  |  |
| 循环切换 3D 编辑模式（操纵器、包围盒、无） | `cycle_edit_mode` |  |  | `X` |
| 安装可用更新 | `install_update` |  |  |  |
| 创建提示笔刷 | `make_hint_brush` |  |  |  |
| 相机模式：将纹理应用到目标面 | `fly_apply_texture` | `T` |  |  |
| 相机模式：将纹理应用到整个目标笔刷 | `fly_apply_texture_brush` | `F` |  |  |
| 相机模式：吸取目标面的纹理 | `fly_pick_texture` | `V` |  |  |
| 相机模式：将目标面纹理对齐到视图 | `fly_align_texture` | `N` |  |  |

<a id="keys-inside-the-clipping-tool"></a>
## 裁剪工具内的按键

当裁剪工具处于激活状态时，这些按键会优先由该工具响应（优先级高于同键位的地图快捷键）：

| 按键 | 功能说明 |
|---|---|
| `Shift+X`（再次按下）、`Tab`、`Shift+Tab` | 循环切换保留的部分：双侧、前侧、后侧。 |
| `Enter` | 执行裁剪。 |
| `Escape` | 清除裁剪点。 |
| `C` | 在 2D 视图中使用三点模式。 |
| `X` | 循环切换 3D 视图中 `Shift` + 单击切割的坐标轴：自动、X、Y、Z。 |
| `O` | 显示或隐藏测量尺寸。 |
| `Shift` + 单击 (3D) | 经过所单击点的坐标轴平面。 |
| `Ctrl` + 单击 (3D) | 所单击面的平面。 |
| `Alt`（按住） | 禁用对齐。 |

参见[裁剪工具](../features/clip-tool.md)。

<a id="keys-inside-the-slice-tool"></a>
## 切片工具内的按键

当切片工具处于激活状态时，这些输入会优先由该工具响应：

| 按键 | 功能说明 |
|---|---|
| `Shift+Y`（再次按下）、`Tab`、`O` | 在“从左到右”和“从上到下”之间切换。 |
| 滚轮 (3D)、`Shift` + 滚轮 (2D) | 增减分段数（1 到 64）。 |
| 左键单击、`Enter` | 应用切割。 |
| 右键单击、`Escape` | 将位置重置回对象中心。 |
| `Alt`（按住） | 禁用对齐。 |

参见[切片工具](../features/slice-tool.md)。

<a id="keys-inside-the-block-tool"></a>
## 方块工具内的按键

在创建形状期间（拖动、待定方框，或在 3D 视图中调整底面和高度的步骤）：

| 按键 | 功能说明 |
|---|---|
| 滚轮 | 增减 1 条边（圆柱体、尖刺、球体、拱形、圆环、柱子）、1 级台阶（楼梯、旋转楼梯）或 1 个拱段（带拱门洞）。在此期间视图不会缩放。 |
| `Shift` + 滚轮 | 将上述数量按 4 增减。 |
| `Ctrl` + 滚轮 | 保持不变：调整网格大小或缩放所有 2D 视图。 |
| `Enter` | 创建待定形状。 |
| `Escape` | 取消创建（滚轮恢复缩放功能）。 |
| `Alt`（按住） | 禁用对齐。 |

参见[方块工具](../features/block-tool.md#changing-the-count-with-the-mouse-wheel)。

<a id="keys-inside-the-pipe-tool"></a>
## 管道工具内的按键

在放置管道路径期间：

| 按键 | 功能说明 |
|---|---|
| `Shift` + 滚轮 | 在圆形管道上增减 1 条边（5 到 48），在方形管道上为每个弯头增减 1 个分段（1 到 32）。单独滚动滚轮仍用于缩放视图。 |
| `Enter`、双击 | 创建管道。 |
| `Backspace` | 移除最后一个点。 |
| `Escape` | 取消路径。 |

参见[管道工具](../features/pipe-tool.md)。
<a id="keys-inside-the-spline-tool"></a>
## 样条工具内的按键

| 按键 | 功能 |
|---|---|
| 单击 | 在所选点之后添加一个点（位于 3D 视图的表面上）。 |
| 拖动点 | 移动该点（沿着 3D 视图中的表面移动）。 |
| `Ctrl` + 单击曲线 | 在该位置插入一个点。 |
| `Shift` + 滚轮、`Alt` + 滚轮 | 调整所选点的翻滚角（每格 5 度）和宽度（每格 0.1）。 |
| `Enter`、双击 | 生成样条，或应用对已编辑样条的更改。 |
| `Delete` | 删除所选点。 |
| `Backspace` | 移除新建样条的最后一个点。 |
| `Escape` | 取消选择该点，然后取消操作。 |

操作 `spline_edit`（编辑样条）和 `spline_bake`（将样条烘焙为普通对象）位于“工具 > 曲线与道路”中。请参阅[样条工具](../features/spline-tool.md)。

<a id="keys-inside-the-curve-tool"></a>
## 曲线工具内的按键

| 按键 | 功能 |
|---|---|
| `Shift` + 滚轮 | 在绘制或调整曲线时增加或减少细分数（2 到 4096）。单独滚动滚轮仍保持缩放视图。 |
| `Enter` | 验证并创建。 |
| `Backspace` | 移除最后一个点。 |
| `Escape` | 取消曲线。 |

请参阅[曲线工具](../features/curve-tool.md)。

<a id="related-pages"></a>
## 相关页面

- [快捷键](../features/keyboard-shortcuts.md)
- [命令面板](../features/command-palette.md)
- [设置参考](settings.md)
- [脚本命令](script-commands.md)
- [MCP 服务器](mcp-server.md)

---
[返回文档索引](../README.md)
