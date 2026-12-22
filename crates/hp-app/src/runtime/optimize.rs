use std::sync::Arc;

use hp_editor::limits::cost::RenderCosts;
use hp_editor::limits::portals::{BspVis, PortalFile};
use hp_editor::optimize::OptimizeReport;

pub const ANALYSIS_PORTALS: &str = "visibility analysis.prt";

#[derive(Debug, Default)]
pub struct OptimizeRuntime {
    pub show: bool,
    pub request: bool,
    pub running: bool,
    pub report: Option<Arc<OptimizeReport>>,
    pub portals: Option<Arc<PortalFile>>,
    pub vis: Option<Arc<BspVis>>,
    pub costs: Option<Arc<RenderCosts>>,
    pub view: bool,
    pub selected: Option<usize>,
    pub error: Option<String>,
    pub version: u64,
    pub auto: Option<Arc<AutoPreview>>,
    pub auto_request: bool,
    pub auto_running: bool,
    pub auto_show: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AutoKind {
    MergedProps,
    Occluder,
    TerrainOccluder,
    Fade,
}

impl AutoKind {
    pub const ALL: [AutoKind; 4] =
        [AutoKind::MergedProps, AutoKind::Occluder, AutoKind::TerrainOccluder, AutoKind::Fade];

    pub fn id(self) -> &'static str {
        match self {
            AutoKind::MergedProps => "merged_props",
            AutoKind::Occluder => "occluder",
            AutoKind::TerrainOccluder => "terrain_occluder",
            AutoKind::Fade => "fade",
        }
    }

    pub fn flag(self) -> &'static str {
        match self {
            AutoKind::MergedProps => "-mergestaticprops",
            AutoKind::Occluder => "-autooccluders",
            AutoKind::TerrainOccluder => "-terrainoccluders",
            AutoKind::Fade => "-autofade",
        }
    }

    pub fn color(self) -> [f32; 4] {
        match self {
            AutoKind::MergedProps => [1.0, 0.62, 0.2, 1.0],
            AutoKind::Occluder => [0.75, 0.45, 1.0, 1.0],
            AutoKind::TerrainOccluder => [0.45, 0.85, 0.45, 1.0],
            AutoKind::Fade => [0.35, 0.75, 1.0, 1.0],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AutoItem {
    pub kind: AutoKind,
    pub bounds: hp_geom::Aabb,
    pub count: usize,
    pub ids: Vec<u32>,
    pub fade: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutoPreview {
    pub revision: u64,
    pub items: Vec<AutoItem>,
}

impl AutoPreview {
    pub fn count(&self, kind: AutoKind) -> usize {
        self.items.iter().filter(|i| i.kind == kind).count()
    }
}

impl OptimizeRuntime {
    pub fn stale(&self, revision: u64) -> bool {
        self.report.as_ref().is_some_and(|r| r.revision != revision)
    }
}
