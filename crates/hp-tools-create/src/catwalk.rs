use egui::{CursorIcon, Pos2, Stroke, Ui};
use glam::DVec3;
use hp_app::i18n::TrTable;
use hp_app::state::AppState;
use hp_app::tool::ToolOption;
use hp_app::{Severity, Tool, ToolFlow, ToolId, ViewInfo, ViewInput, t, tf};
use hp_editor::{Document, EditError, Id, ObjRef, Owner, SelectOp};
use hp_geom::hull_solid;

use crate::common::{Mouse, Snap, consume_plain_key, fmt_num, fmt_vec};

pub const CATWALK_TR: TrTable = &[
    (
        "create.catwalk.hint",
        "Click points in a 2D view, or on surfaces in the 3D view, to draw the path of the catwalk. Enter builds it, Backspace removes the last point, Esc clears.",
        "Cliquez des points dans une vue 2D, ou sur des surfaces dans la vue 3D, pour tracer le chemin de la passerelle. Entrée la construit, Retour arrière retire le dernier point, Échap efface.",
    ),
    ("create.catwalk.width", "Width", "Largeur"),
    ("create.catwalk.thickness", "Floor thickness", "Épaisseur du sol"),
    ("create.catwalk.rail_height", "Rail height", "Hauteur des rambardes"),
    ("create.catwalk.post_spacing", "Post spacing", "Espacement des poteaux"),
    ("create.catwalk.post_size", "Post size", "Taille des poteaux"),
    ("create.catwalk.rail_size", "Rail size", "Taille des rambardes"),
    ("create.catwalk.mid_rail", "Middle rail", "Rambarde du milieu"),
    ("create.catwalk.sides", "Rails", "Rambardes"),
    ("create.catwalk.side_both", "Both sides", "Des deux côtés"),
    ("create.catwalk.side_left", "Left", "Gauche"),
    ("create.catwalk.side_right", "Right", "Droite"),
    ("create.catwalk.side_none", "None", "Aucune"),
    ("create.catwalk.points", "{0} point(s), {1} units long", "{0} point(s), {1} unités de long"),
    ("create.catwalk.build", "Build", "Construire"),
    ("create.catwalk.clear", "Clear", "Effacer"),
    ("create.catwalk.built", "Catwalk built: {0} brush(es)", "Passerelle construite : {0} brush(es)"),
    ("create.catwalk.need_two", "Place at least two points", "Placez au moins deux points"),
];

pub const MAX_POINTS: usize = 64;
pub const MAX_BRUSHES: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RailSides {
    #[default]
    Both,
    Left,
    Right,
    None,
}

impl RailSides {
    pub const ALL: [RailSides; 4] = [RailSides::Both, RailSides::Left, RailSides::Right, RailSides::None];

    pub fn name(self) -> &'static str {
        match self {
            RailSides::Both => "both",
            RailSides::Left => "left",
            RailSides::Right => "right",
            RailSides::None => "none",
        }
    }

    fn label(self) -> &'static str {
        match self {
            RailSides::Both => t!("create.catwalk.side_both"),
            RailSides::Left => t!("create.catwalk.side_left"),
            RailSides::Right => t!("create.catwalk.side_right"),
            RailSides::None => t!("create.catwalk.side_none"),
        }
    }

    fn signs(self) -> &'static [f64] {
        match self {
            RailSides::Both => &[1.0, -1.0],
            RailSides::Left => &[1.0],
            RailSides::Right => &[-1.0],
            RailSides::None => &[],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatwalkSpec {
    pub width: f64,
    pub thickness: f64,
    pub rail_height: f64,
    pub post_spacing: f64,
    pub post_size: f64,
    pub rail_size: f64,
    pub mid_rail: bool,
    pub sides: RailSides,
}

impl Default for CatwalkSpec {
    fn default() -> Self {
        Self {
            width: 64.0,
            thickness: 4.0,
            rail_height: 40.0,
            post_spacing: 64.0,
            post_size: 2.0,
            rail_size: 2.0,
            mid_rail: true,
            sides: RailSides::Both,
        }
    }
}

impl CatwalkSpec {
    fn sane(&self) -> CatwalkSpec {
        let c = |v: f64, lo: f64, hi: f64, d: f64| if v.is_finite() { v.clamp(lo, hi) } else { d };
        CatwalkSpec {
            width: c(self.width, 8.0, 1024.0, 64.0),
            thickness: c(self.thickness, 1.0, 256.0, 4.0),
            rail_height: c(self.rail_height, 4.0, 512.0, 40.0),
            post_spacing: c(self.post_spacing, 8.0, 4096.0, 64.0),
            post_size: c(self.post_size, 1.0, 64.0, 2.0),
            rail_size: c(self.rail_size, 1.0, 64.0, 2.0),
            ..self.clone()
        }
    }
}

fn oriented_box(a: DVec3, b: DVec3, side: DVec3, half_width: f64, bottom: f64, top: f64) -> Vec<DVec3> {
    let mut out = Vec::with_capacity(8);
    for p in [a, b] {
        for s in [-1.0, 1.0] {
            let q = p + side * (s * half_width);
            out.push(DVec3::new(q.x, q.y, q.z + bottom));
            out.push(DVec3::new(q.x, q.y, q.z + top));
        }
    }
    out
}

pub fn plan(points: &[DVec3], spec: &CatwalkSpec) -> Vec<Vec<DVec3>> {
    let spec = spec.sane();
    let mut boxes = Vec::new();
    let half = spec.width * 0.5;
    let n = points.len();
    for i in 0..n.saturating_sub(1) {
        let (p0, p1) = (points[i], points[i + 1]);
        let flat = DVec3::new(p1.x - p0.x, p1.y - p0.y, 0.0);
        let Some(dir) = flat.try_normalize() else { continue };
        let side = DVec3::new(-dir.y, dir.x, 0.0);
        let along = p1 - p0;
        let reach = flat.length();
        let start_ext = if i > 0 { half } else { 0.0 };
        let end_ext = if i + 2 < n { half } else { 0.0 };
        let slope = along.z / reach;
        let at = |d: f64| p0 + dir * d + DVec3::new(0.0, 0.0, slope * d);
        boxes.push(oriented_box(at(-start_ext), at(reach + end_ext), side, half, -spec.thickness, 0.0));
        for &s in spec.sides.signs() {
            let off = side * (s * (half - spec.post_size * 0.5));
            let rail_off = side * (s * (half - spec.rail_size * 0.5));
            let count = (reach / spec.post_spacing).ceil().max(1.0) as usize;
            for k in 0..=count {
                let d = reach * k as f64 / count as f64;
                let c = at(d) + off;
                let h = spec.post_size * 0.5;
                let a = c - dir * h;
                let b = c + dir * h;
                boxes.push(oriented_box(a, b, side, h, 0.0, spec.rail_height));
            }
            let mut rail = |height: f64| {
                let a = at(0.0) + rail_off;
                let b = at(reach) + rail_off;
                boxes.push(oriented_box(a, b, side, spec.rail_size * 0.5, height - spec.rail_size, height));
            };
            rail(spec.rail_height);
            if spec.mid_rail {
                rail((spec.rail_height + spec.rail_size) * 0.5);
            }
            if boxes.len() > MAX_BRUSHES {
                boxes.truncate(MAX_BRUSHES);
                return boxes;
            }
        }
    }
    boxes
}

pub fn create(doc: &mut Document, boxes: &[Vec<DVec3>], material: &str) -> Result<Vec<Id>, EditError> {
    doc.transaction("Create catwalk", |doc| {
        let mut next = doc.peek_next_side_id();
        let mut solids = Vec::with_capacity(boxes.len());
        for pts in boxes {
            let sides = hull_solid(pts, material, 0.25, 16, &mut || {
                let id = next;
                next = next.saturating_add(1);
                id
            })?;
            solids.push(sides);
        }
        let ids = doc.create_solids(solids, Owner::World)?;
        let objs: Vec<ObjRef> = ids.iter().map(|id| ObjRef::Solid(*id)).collect();
        if objs.len() > 1 {
            doc.group(&objs)?;
        }
        doc.select(&objs, SelectOp::Replace);
        Ok(ids)
    })
}

fn path_length(points: &[DVec3]) -> f64 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

#[derive(Default)]
pub struct CatwalkTool {
    points: Vec<DVec3>,
    spec: CatwalkSpec,
}

impl CatwalkTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn points(&self) -> &[DVec3] {
        &self.points
    }

    pub fn spec(&self) -> &CatwalkSpec {
        &self.spec
    }

    fn point(state: &AppState, view: &ViewInfo, pos: Pos2, m: &Mouse) -> Option<DVec3> {
        if view.is_2d() {
            let snap = Snap::new(state, view, m.modifiers);
            let depth = self_depth(state, view);
            Some(view.kind.from_2d(snap.v2(view.screen_to_2d(pos)), depth))
        } else {
            state.hover_world.filter(|p| p.is_finite())
        }
    }

    pub fn build(&mut self, state: &mut AppState) -> Option<usize> {
        if self.points.len() < 2 {
            state.notify(Severity::Info, t!("create.catwalk.need_two"));
            return None;
        }
        let boxes = plan(&self.points, &self.spec);
        let material = state.current_material.clone();
        match create(&mut state.doc, &boxes, &material) {
            Ok(ids) => {
                state.log(Severity::Success, tf!("create.catwalk.built", ids.len()));
                self.points.clear();
                Some(ids.len())
            }
            Err(e) => {
                state.notify(Severity::Warning, e.to_string());
                None
            }
        }
    }

    pub(crate) fn handle_mouse(&mut self, state: &mut AppState, view: &ViewInfo, m: &Mouse) -> ToolFlow {
        let Some(pos) = m.pos else { return ToolFlow::Ignored };
        if m.double_clicked {
            self.build(state);
            return ToolFlow::Handled;
        }
        if m.clicked {
            if self.points.len() < MAX_POINTS
                && let Some(p) = Self::point(state, view, pos, m)
                && self.points.last().is_none_or(|l| l.distance(p) > 0.5)
            {
                self.points.push(p);
            }
            return ToolFlow::Handled;
        }
        ToolFlow::Ignored
    }
}

fn self_depth(state: &AppState, view: &ViewInfo) -> f64 {
    let axis = view.kind.axes_2d().map_or(2, |(_, _, d)| d);
    state.hover_world.map_or(0.0, |p| p[axis]).max(f64::MIN)
}

impl Tool for CatwalkTool {
    fn id(&self) -> ToolId {
        ToolId::Catwalk
    }

    fn view_input(&mut self, state: &mut AppState, input: &ViewInput<'_>) -> ToolFlow {
        if input.navigating {
            return ToolFlow::Ignored;
        }
        let m = Mouse::from_input(input);
        self.handle_mouse(state, input.view, &m)
    }

    fn key_input(&mut self, state: &mut AppState, ctx: &egui::Context) -> bool {
        if ctx.memory(|m| m.focused()).is_some() || self.points.is_empty() {
            return false;
        }
        if consume_plain_key(ctx, egui::Key::Enter) {
            self.build(state);
            return true;
        }
        if consume_plain_key(ctx, egui::Key::Backspace) {
            self.points.pop();
            return true;
        }
        if consume_plain_key(ctx, egui::Key::Escape) {
            return self.cancel(state);
        }
        false
    }

    fn cancel(&mut self, _state: &mut AppState) -> bool {
        let had = !self.points.is_empty();
        self.points.clear();
        had
    }

    fn paint(&self, _state: &AppState, view: &ViewInfo, painter: &egui::Painter) {
        if self.points.is_empty() {
            return;
        }
        let painter = painter.with_clip_rect(view.rect.intersect(painter.clip_rect()));
        let color = hp_app::theme::accent();
        let screen: Vec<Option<Pos2>> = self.points.iter().map(|p| view.world_to_screen(*p)).collect();
        for w in screen.windows(2) {
            if let [Some(a), Some(b)] = w {
                painter.line_segment([*a, *b], Stroke::new(2.0, color));
            }
        }
        for p in screen.iter().flatten() {
            painter.circle_filled(*p, 4.0, color);
        }
        let ghost = Stroke::new(1.0, hp_app::theme::accent().gamma_multiply(0.6));
        for b in plan(&self.points, &self.spec).iter().take(400) {
            let s: Vec<Option<Pos2>> = b.iter().map(|p| view.world_to_screen(*p)).collect();
            for (i, j) in
                [(0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (2, 6), (1, 5), (3, 7), (0, 1), (2, 3), (4, 5), (6, 7)]
            {
                if let (Some(Some(a)), Some(Some(c))) = (s.get(i), s.get(j)) {
                    painter.line_segment([*a, *c], ghost);
                }
            }
        }
    }

    fn options_ui(&mut self, ui: &mut Ui, state: &mut AppState) {
        ui.label(egui::RichText::new(t!("create.catwalk.hint")).weak());
        ui.add_space(4.0);
        let s = &mut self.spec;
        let row = |ui: &mut Ui, label: &str, v: &mut f64, lo: f64, hi: f64| {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.add(egui::DragValue::new(v).range(lo..=hi).speed(1.0));
            });
        };
        row(ui, t!("create.catwalk.width"), &mut s.width, 8.0, 1024.0);
        row(ui, t!("create.catwalk.thickness"), &mut s.thickness, 1.0, 256.0);
        row(ui, t!("create.catwalk.rail_height"), &mut s.rail_height, 4.0, 512.0);
        row(ui, t!("create.catwalk.post_spacing"), &mut s.post_spacing, 8.0, 4096.0);
        row(ui, t!("create.catwalk.post_size"), &mut s.post_size, 1.0, 64.0);
        row(ui, t!("create.catwalk.rail_size"), &mut s.rail_size, 1.0, 64.0);
        ui.checkbox(&mut s.mid_rail, t!("create.catwalk.mid_rail"));
        ui.horizontal_wrapped(|ui| {
            ui.label(t!("create.catwalk.sides"));
            for side in RailSides::ALL {
                ui.selectable_value(&mut s.sides, side, side.label());
            }
        });
        ui.add_space(4.0);
        ui.label(tf!("create.catwalk.points", self.points.len(), fmt_num(path_length(&self.points).round())));
        ui.horizontal(|ui| {
            if ui.add_enabled(self.points.len() >= 2, egui::Button::new(t!("create.catwalk.build"))).clicked() {
                self.build(state);
            }
            if ui.add_enabled(!self.points.is_empty(), egui::Button::new(t!("create.catwalk.clear"))).clicked() {
                self.points.clear();
            }
        });
    }

    fn wants_side_panel(&self) -> bool {
        true
    }

    fn cursor(&self, _state: &AppState, _view: &ViewInfo, _pos: Pos2) -> Option<CursorIcon> {
        Some(CursorIcon::Crosshair)
    }

    fn status_hint(&self, _state: &AppState) -> Option<String> {
        Some(t!("create.catwalk.hint").to_owned())
    }

    fn option_values(&self) -> Vec<ToolOption> {
        let s = &self.spec;
        vec![
            ToolOption::new("width", fmt_num(s.width), "units, 8 to 1024"),
            ToolOption::new("thickness", fmt_num(s.thickness), "floor thickness in units"),
            ToolOption::new("rail_height", fmt_num(s.rail_height), "units"),
            ToolOption::new("post_spacing", fmt_num(s.post_spacing), "units between posts"),
            ToolOption::new("post_size", fmt_num(s.post_size), "units"),
            ToolOption::new("rail_size", fmt_num(s.rail_size), "units"),
            ToolOption::new("mid_rail", if s.mid_rail { "on" } else { "off" }, "on or off"),
            ToolOption::new("sides", s.sides.name(), "both, left, right or none"),
            ToolOption::new(
                "points",
                self.points.iter().map(|p| fmt_vec(*p)).collect::<Vec<_>>().join("; "),
                "path points \"x y z; x y z; ...\"; set build (builds the catwalk) or clear (removes the points) to act",
            ),
        ]
    }

    fn set_option(&mut self, state: &mut AppState, key: &str, value: &str) -> bool {
        let num = || value.trim().parse::<f64>().ok().filter(|v| v.is_finite());
        let s = &mut self.spec;
        match key {
            "width" => num().map(|v| s.width = v.clamp(8.0, 1024.0)).is_some(),
            "thickness" => num().map(|v| s.thickness = v.clamp(1.0, 256.0)).is_some(),
            "rail_height" => num().map(|v| s.rail_height = v.clamp(4.0, 512.0)).is_some(),
            "post_spacing" => num().map(|v| s.post_spacing = v.clamp(8.0, 4096.0)).is_some(),
            "post_size" => num().map(|v| s.post_size = v.clamp(1.0, 64.0)).is_some(),
            "rail_size" => num().map(|v| s.rail_size = v.clamp(1.0, 64.0)).is_some(),
            "mid_rail" => match value.trim().to_ascii_lowercase().as_str() {
                "on" | "true" | "1" => {
                    s.mid_rail = true;
                    true
                }
                "off" | "false" | "0" => {
                    s.mid_rail = false;
                    true
                }
                _ => false,
            },
            "sides" => match RailSides::ALL.into_iter().find(|r| r.name().eq_ignore_ascii_case(value.trim())) {
                Some(r) => {
                    s.sides = r;
                    true
                }
                None => false,
            },
            "points" => {
                let mut pts = Vec::new();
                for chunk in value.split(';').map(str::trim).filter(|c| !c.is_empty()) {
                    let v: Vec<f64> = chunk.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if v.len() != 3 || v.iter().any(|x| !x.is_finite()) {
                        return false;
                    }
                    pts.push(DVec3::new(v[0], v[1], v[2]));
                }
                if pts.len() > MAX_POINTS {
                    return false;
                }
                self.points = pts;
                true
            }
            "build" => self.build(state).is_some(),
            "clear" => {
                self.points.clear();
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use hp_app::Tool;
    use hp_app::testing::test_state;

    use super::*;

    #[test]
    fn a_straight_catwalk_has_a_floor_posts_and_rails_on_both_sides() {
        let spec = CatwalkSpec::default();
        let boxes = plan(&[DVec3::ZERO, DVec3::new(256.0, 0.0, 0.0)], &spec);
        let posts_per_side = 256 / 64 + 1;
        assert_eq!(boxes.len(), 1 + 2 * (posts_per_side + 2));
        let floor = &boxes[0];
        let zs: Vec<f64> = floor.iter().map(|p| p.z).collect();
        assert!(zs.iter().all(|z| *z == 0.0 || *z == -4.0));
        assert!(floor.iter().all(|p| p.y.abs() <= 32.0 + 1e-9));
        let none = plan(&[DVec3::ZERO, DVec3::new(256.0, 0.0, 0.0)], &CatwalkSpec { sides: RailSides::None, ..spec });
        assert_eq!(none.len(), 1);
    }

    #[test]
    fn corners_overlap_and_vertical_segments_are_skipped() {
        let spec = CatwalkSpec { sides: RailSides::None, ..CatwalkSpec::default() };
        let pts = [DVec3::ZERO, DVec3::new(128.0, 0.0, 0.0), DVec3::new(128.0, 128.0, 0.0)];
        let boxes = plan(&pts, &spec);
        assert_eq!(boxes.len(), 2);
        assert!(boxes[0].iter().any(|p| (p.x - 160.0).abs() < 1e-9), "the first floor reaches into the corner");
        assert!(plan(&[DVec3::ZERO, DVec3::new(0.0, 0.0, 64.0)], &spec).is_empty());
    }

    #[test]
    fn building_through_options_creates_grouped_brushes() {
        let mut state = test_state();
        let mut tool = CatwalkTool::new();
        assert!(tool.set_option(&mut state, "sides", "left"));
        assert!(tool.set_option(&mut state, "mid_rail", "off"));
        assert!(tool.set_option(&mut state, "points", "0 0 64; 128 0 64"));
        let before = state.doc.scene().solids().len();
        assert!(tool.set_option(&mut state, "build", ""));
        let made = state.doc.scene().solids().len() - before;
        assert_eq!(made, 1 + (128 / 64 + 1) + 1);
        assert!(tool.points().is_empty());
        assert!(!tool.set_option(&mut state, "points", "1 2"));
        assert!(!tool.set_option(&mut state, "build", ""), "no points");
    }
}
