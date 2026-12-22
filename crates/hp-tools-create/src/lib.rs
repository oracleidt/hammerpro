#![forbid(unsafe_code)]

pub mod bevel;
mod block;
mod block_limits;
mod block_preview;
mod block_structures;
mod catwalk;
mod clip;
mod clip3d;
mod common;
mod cordon;
pub mod curve;
mod decal;
mod entity;
mod extrude;
pub mod foliage;
mod inset_modal;
mod measure;
mod overlay_tool;
pub mod path;
mod picker;
pub mod pipe;
mod polygon;
pub mod road;
mod tr;

pub mod model_bvh;
pub mod prefab_place;
pub mod roadside;
mod slice;
pub mod spline;
mod sprinkle;
pub mod sprinkle_def;
mod sprinkle_editor;

#[cfg(test)]
mod fuzz3d;
#[cfg(test)]
mod fuzz_tools;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_autopan;
#[cfg(test)]
mod tests_support;
#[cfg(test)]
mod tests_wheel;

pub use bevel::{BEVEL_TR, BevelOptions, BevelTool};
pub use block::{
    BlockOptions, BlockTool, CreateAs, DEFAULT_DEPTH, FLIP_KEY, Limit, Primitive, ShapeCount, WHEEL_FAST_STEP,
    axis_label, new_depth_range, sync_block_options,
};
pub use catwalk::{CATWALK_TR, CatwalkSpec, CatwalkTool, RailSides};
pub use clip::{ClipTool, clip_plane_2d, next_keep};
pub use clip3d::{CutAxis, SnapKind, auto_axis, axis_plane, face_cut_plane};
pub use cordon::{CORDON_TR, CordonTool, target_cordon};
pub use curve::{CURVE_TR, CurveTool};
pub use decal::{DECAL_SURFACE_OFFSET, DecalTool, decal_basis, decal_origin};
pub use entity::{EntityTool, align_to_normal, is_prop_class, rest_on_surface};
pub use extrude::{ExtrudeOptions, ExtrudeTool, MAX_EXTRUDE_DEPTH};
pub use foliage::{FOLIAGE_TR, FoliageTool};
pub use inset_modal::{
    INSET_MODAL_TR, InsetModal, InsetTarget, ModalKind, WithInset, error_text as inset_error_text, hovered_face,
    issue_key as inset_issue_key,
};
pub use measure::{MEASURE_TR, MeasureTool, Measurement};
pub use overlay_tool::{OverlayTool, overlay_basis, overlay_keyvalues};
pub use path::{PATH_TR, PathTool};
pub use pipe::{PIPE_TR, PipeTool};
pub use polygon::{MAX_POLYGON_POINTS, PointCheck, PolygonOptions, PolygonTool, check_point, is_convex_outline};
pub use prefab_place::{PREFAB_TR, insert_prefab};
pub use road::{ROAD_TR, RoadTool};
pub use slice::{
    MAX_SEGMENTS, Orientation, SLICE_TR, SliceLayout, SliceTool, orientation_axis, snap_position, view_basis,
};
pub use spline::{SPLINE_TR, SplineTool};
pub use sprinkle::{SPRINKLE_TR, SprinkleTool, sprinkle_sources, user_sprinkle_dir};
pub use sprinkle_editor::SprinkleEditor;
pub use tr::TR;

pub fn register_translations() {
    hp_app::i18n::register(TR);
    hp_app::i18n::register(CORDON_TR);
    hp_app::i18n::register(SPRINKLE_TR);
    hp_app::i18n::register(FOLIAGE_TR);
    hp_app::i18n::register(PREFAB_TR);
    hp_app::i18n::register(PATH_TR);
    hp_app::i18n::register(CURVE_TR);
    hp_app::i18n::register(ROAD_TR);
    hp_app::i18n::register(PIPE_TR);
    hp_app::i18n::register(BEVEL_TR);
    hp_app::i18n::register(SLICE_TR);
    hp_app::i18n::register(INSET_MODAL_TR);
    hp_app::i18n::register(SPLINE_TR);
    hp_app::i18n::register(MEASURE_TR);
    hp_app::i18n::register(CATWALK_TR);
}

pub fn tools() -> Vec<Box<dyn hp_app::Tool>> {
    vec![
        Box::new(BlockTool::new()),
        Box::new(PolygonTool::new()),
        Box::new(CurveTool::new()),
        Box::new(EntityTool::new()),
        Box::new(ClipTool::new()),
        Box::new(SliceTool::new()),
        Box::new(ExtrudeTool::new()),
        Box::new(BevelTool::new()),
        Box::new(DecalTool::new()),
        Box::new(OverlayTool::new()),
        Box::new(PathTool::new()),
        Box::new(RoadTool::new()),
        Box::new(PipeTool::new()),
        Box::new(SplineTool::new()),
        Box::new(MeasureTool::new()),
        Box::new(CatwalkTool::new()),
    ]
}
