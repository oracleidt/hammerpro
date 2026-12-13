use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoadPreset {
    pub road: String,
    pub entity_class: Option<String>,
    pub keep_active: bool,
}

impl Default for RoadPreset {
    fn default() -> Self {
        Self { road: String::new(), entity_class: None, keep_active: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrushSettings {
    pub reorient_primitives: bool,
    pub clip_measurements: bool,
    pub clip_current_material: bool,
    pub road_presets: BTreeMap<String, RoadPreset>,
    pub detail: FuncDetailSettings,
    pub extrude_mode: ExtrudeDirectionSetting,
    pub extrude_axis: ExtrudeAxisSetting,
    pub extrude_grow: bool,
    pub block_draw: BlockDrawSettings,
    pub trim: TrimSettings,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrimSettings {
    pub width: f64,
    pub thickness: f64,
    pub vertical: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Default for TrimSettings {
    fn default() -> Self {
        Self {
            width: hp_editor::DEFAULT_TRIM_WIDTH,
            thickness: hp_editor::DEFAULT_TRIM_THICKNESS,
            vertical: true,
            top: false,
            bottom: false,
        }
    }
}

impl TrimSettings {
    pub fn options(&self) -> hp_editor::TrimOptions {
        let clean = |v: f64, lo: f64, hi: f64, d: f64| if v.is_finite() { v.clamp(lo, hi) } else { d };
        hp_editor::TrimOptions {
            width: clean(self.width, 1.0, 512.0, hp_editor::DEFAULT_TRIM_WIDTH),
            thickness: clean(self.thickness, 0.25, 128.0, hp_editor::DEFAULT_TRIM_THICKNESS),
            vertical: self.vertical,
            top: self.top,
            bottom: self.bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockDrawSettings {
    pub snap_contact: bool,
    pub limit_to_face: bool,
    pub no_overlap: bool,
    pub direction_preview: bool,
    pub hover_ignores_depth: bool,
    pub hover_opacity: f32,
}

impl Default for BlockDrawSettings {
    fn default() -> Self {
        Self {
            snap_contact: true,
            limit_to_face: false,
            no_overlap: false,
            direction_preview: true,
            hover_ignores_depth: true,
            hover_opacity: 0.16,
        }
    }
}

impl BlockDrawSettings {
    pub fn hover_alpha(&self) -> f32 {
        if self.hover_opacity.is_finite() { self.hover_opacity.clamp(0.0, 1.0) } else { 0.16 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtrudeDirectionSetting {
    #[default]
    Normal,
    Average,
    Axis,
}

impl ExtrudeDirectionSetting {
    pub const ALL: [ExtrudeDirectionSetting; 3] =
        [ExtrudeDirectionSetting::Normal, ExtrudeDirectionSetting::Average, ExtrudeDirectionSetting::Axis];

    pub fn id(self) -> &'static str {
        match self {
            ExtrudeDirectionSetting::Normal => "normal",
            ExtrudeDirectionSetting::Average => "average",
            ExtrudeDirectionSetting::Axis => "axis",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|d| d.id() == s)
    }

    pub fn next(self) -> Self {
        match self {
            ExtrudeDirectionSetting::Normal => ExtrudeDirectionSetting::Average,
            ExtrudeDirectionSetting::Average => ExtrudeDirectionSetting::Axis,
            ExtrudeDirectionSetting::Axis => ExtrudeDirectionSetting::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtrudeAxisSetting {
    #[default]
    Auto,
    X,
    Y,
    Z,
}

impl ExtrudeAxisSetting {
    pub const ALL: [ExtrudeAxisSetting; 4] =
        [ExtrudeAxisSetting::Auto, ExtrudeAxisSetting::X, ExtrudeAxisSetting::Y, ExtrudeAxisSetting::Z];

    pub fn axis(self) -> hp_geom::ExtrudeAxis {
        match self {
            ExtrudeAxisSetting::Auto => hp_geom::ExtrudeAxis::Auto,
            ExtrudeAxisSetting::X => hp_geom::ExtrudeAxis::X,
            ExtrudeAxisSetting::Y => hp_geom::ExtrudeAxis::Y,
            ExtrudeAxisSetting::Z => hp_geom::ExtrudeAxis::Z,
        }
    }

    pub fn id(self) -> &'static str {
        self.axis().id()
    }

    pub fn from_id(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|a| a.id() == s)
    }
}

impl BrushSettings {
    pub fn extrude_mode(&self) -> hp_geom::ExtrudeDirection {
        match self.extrude_mode {
            ExtrudeDirectionSetting::Normal => hp_geom::ExtrudeDirection::EachNormal,
            ExtrudeDirectionSetting::Average => hp_geom::ExtrudeDirection::Average,
            ExtrudeDirectionSetting::Axis => hp_geom::ExtrudeDirection::Axis(self.extrude_axis.axis()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetailSplitSetting {
    #[default]
    Selection,
    Cluster,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FuncDetailSettings {
    pub split: DetailSplitSetting,
    pub check_sealing: bool,
    pub tint: bool,
    pub max_size: f64,
    pub steps: bool,
    pub trims: bool,
    pub pillars: bool,
    pub small: bool,
    pub complex: bool,
    pub in_selection: bool,
}

impl Default for FuncDetailSettings {
    fn default() -> Self {
        Self {
            split: DetailSplitSetting::Selection,
            check_sealing: true,
            tint: false,
            max_size: 1024.0,
            steps: true,
            trims: true,
            pillars: true,
            small: true,
            complex: true,
            in_selection: false,
        }
    }
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self {
            reorient_primitives: true,
            clip_measurements: true,
            clip_current_material: false,
            road_presets: BTreeMap::new(),
            detail: FuncDetailSettings::default(),
            extrude_mode: ExtrudeDirectionSetting::Normal,
            extrude_axis: ExtrudeAxisSetting::Auto,
            extrude_grow: false,
            block_draw: BlockDrawSettings::default(),
            trim: TrimSettings::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_load_with_their_defaults() {
        let s: BrushSettings = toml::from_str("clip_measurements = false").expect("parse");
        assert_eq!(s, BrushSettings { clip_measurements: false, ..BrushSettings::default() });
        assert!(s.reorient_primitives);
        assert!(s.block_draw.snap_contact && s.block_draw.direction_preview);
        assert!(!s.block_draw.limit_to_face && !s.block_draw.no_overlap);
        let back: BrushSettings = toml::from_str(&toml::to_string(&s).expect("write")).expect("read");
        assert_eq!(back, s);
    }

    #[test]
    fn extrude_settings_default_to_each_normal_and_new_brushes() {
        let s = BrushSettings::default();
        assert_eq!(s.extrude_mode(), hp_geom::ExtrudeDirection::EachNormal);
        assert!(!s.extrude_grow);
        let s: BrushSettings = toml::from_str(
            "extrude_mode = \"axis\"
extrude_axis = \"z\"
extrude_grow = true",
        )
        .expect("parse");
        assert_eq!(s.extrude_mode(), hp_geom::ExtrudeDirection::Axis(hp_geom::ExtrudeAxis::Z));
        assert!(s.extrude_grow);
        for d in ExtrudeDirectionSetting::ALL {
            assert_eq!(ExtrudeDirectionSetting::from_id(d.id()), Some(d));
            assert_ne!(d.next(), d);
        }
        for a in ExtrudeAxisSetting::ALL {
            assert_eq!(ExtrudeAxisSetting::from_id(a.id()), Some(a));
        }
    }

    #[test]
    fn func_detail_settings_load_from_a_partial_table() {
        let s: BrushSettings = toml::from_str(
            "[detail]
split = \"cluster\"
tint = true",
        )
        .expect("parse");
        assert_eq!(s.detail.split, DetailSplitSetting::Cluster);
        assert!(s.detail.tint && s.detail.check_sealing && s.detail.steps);
        assert_eq!(s.detail.max_size, 1024.0);
        let back: BrushSettings = toml::from_str(&toml::to_string(&s).expect("write")).expect("read");
        assert_eq!(back, s);
    }

    #[test]
    fn named_road_presets_persist_with_unicode_names_and_creation_settings() {
        let mut settings = BrushSettings::default();
        let preset = RoadPreset {
            road: "r1;lanes=1;lw=1024;pts=0,0,0 64,0,0".into(),
            entity_class: Some("func_detail".into()),
            keep_active: false,
        };
        settings.road_presets.insert("Широкая дорога".into(), preset.clone());
        let back: BrushSettings = toml::from_str(&toml::to_string(&settings).expect("write")).expect("read");
        assert_eq!(back.road_presets.get("Широкая дорога"), Some(&preset));
        assert_eq!(back, settings);
        let old: RoadPreset = toml::from_str("road = 'r1;pts=0,0,0 64,0,0'").expect("old preset");
        assert!(old.keep_active && old.entity_class.is_none());
    }
}
