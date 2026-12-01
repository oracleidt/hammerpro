use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Stroke, Ui};
use glam::DVec3;
use hp_app::i18n::TrTable;
use hp_app::state::AppState;
use hp_app::tool::ToolOption;
use hp_app::{Tool, ToolFlow, ToolId, ViewInfo, ViewInput, t, tf};

use crate::common::{Mouse, Snap, consume_plain_key, fmt_num, fmt_vec};

pub const MEASURE_TR: TrTable = &[
    (
        "create.measure.hint",
        "Drag in a 2D view, or from surface to surface in the 3D view, to measure a distance. Alt: no grid snap. Esc: clear.",
        "Glissez dans une vue 2D, ou d'une surface à une autre dans la vue 3D, pour mesurer une distance. Alt : sans magnétisme. Échap : effacer.",
    ),
    ("create.measure.none", "Nothing measured yet.", "Rien de mesuré pour l'instant."),
    ("create.measure.length", "Length: {0} units ({1} m)", "Longueur : {0} unités ({1} m)"),
    ("create.measure.delta", "X {0}, Y {1}, Z {2}", "X {0}, Y {1}, Z {2}"),
    ("create.measure.points", "From {0} to {1}", "De {0} à {1}"),
    ("create.measure.clear", "Clear", "Effacer"),
];

const METERS_PER_UNIT: f64 = 0.0254;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub start: DVec3,
    pub end: DVec3,
}

impl Measurement {
    pub fn delta(&self) -> DVec3 {
        self.end - self.start
    }

    pub fn length(&self) -> f64 {
        self.delta().length()
    }

    fn label(&self) -> String {
        let d = self.delta().abs();
        format!(
            "{}\n{}",
            tf!("create.measure.length", fmt_len(self.length()), format!("{:.2}", self.length() * METERS_PER_UNIT)),
            tf!("create.measure.delta", fmt_len(d.x), fmt_len(d.y), fmt_len(d.z))
        )
    }
}

fn fmt_len(x: f64) -> String {
    fmt_num((x * 100.0).round() / 100.0)
}

#[derive(Default)]
pub struct MeasureTool {
    measured: Option<Measurement>,
    dragging: bool,
}

impl MeasureTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn measurement(&self) -> Option<Measurement> {
        self.measured
    }

    fn point(state: &AppState, view: &ViewInfo, pos: Pos2, m: &Mouse) -> Option<DVec3> {
        if view.is_2d() {
            let snap = Snap::new(state, view, m.modifiers);
            Some(view.kind.from_2d(snap.v2(view.screen_to_2d(pos)), 0.0))
        } else {
            state.hover_world.filter(|p| p.is_finite())
        }
    }

    pub(crate) fn handle_mouse(&mut self, state: &mut AppState, view: &ViewInfo, m: &Mouse) -> ToolFlow {
        let Some(pos) = m.pos else { return ToolFlow::Ignored };
        if m.drag_started {
            let origin = if view.is_2d() { m.origin().unwrap_or(pos) } else { pos };
            match Self::point(state, view, origin, m) {
                Some(p) => {
                    self.measured = Some(Measurement { start: p, end: p });
                    self.dragging = true;
                }
                None => return ToolFlow::Ignored,
            }
            return ToolFlow::Handled;
        }
        if self.dragging && (m.dragging || m.drag_stopped) {
            if let Some(p) = Self::point(state, view, pos, m)
                && let Some(ms) = &mut self.measured
            {
                ms.end = p;
            }
            if m.drag_stopped {
                self.dragging = false;
            }
            return ToolFlow::Handled;
        }
        if m.clicked {
            return ToolFlow::Handled;
        }
        ToolFlow::Ignored
    }
}

impl Tool for MeasureTool {
    fn id(&self) -> ToolId {
        ToolId::Measure
    }

    fn view_input(&mut self, state: &mut AppState, input: &ViewInput<'_>) -> ToolFlow {
        if input.navigating {
            return ToolFlow::Ignored;
        }
        let m = Mouse::from_input(input);
        self.handle_mouse(state, input.view, &m)
    }

    fn key_input(&mut self, state: &mut AppState, ctx: &egui::Context) -> bool {
        if self.measured.is_some() && consume_plain_key(ctx, egui::Key::Escape) {
            return self.cancel(state);
        }
        false
    }

    fn cancel(&mut self, _state: &mut AppState) -> bool {
        self.dragging = false;
        self.measured.take().is_some()
    }

    fn paint(&self, _state: &AppState, view: &ViewInfo, painter: &egui::Painter) {
        let Some(ms) = self.measured else { return };
        let (Some(a), Some(b)) = (view.world_to_screen(ms.start), view.world_to_screen(ms.end)) else { return };
        let painter = painter.with_clip_rect(view.rect.intersect(painter.clip_rect()));
        let color = hp_app::theme::accent();
        painter.line_segment([a, b], Stroke::new(2.0, color));
        for p in [a, b] {
            painter.circle_filled(p, 3.5, color);
        }
        let mid = Pos2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5 - 10.0);
        let galley = painter.layout_no_wrap(ms.label(), FontId::proportional(12.0), Color32::WHITE);
        let rect = Align2::CENTER_BOTTOM.anchor_size(mid, galley.size()).expand(4.0);
        painter.rect_filled(rect, 3.0, Color32::from_black_alpha(190));
        painter.galley(rect.min + egui::vec2(4.0, 4.0), galley, Color32::WHITE);
    }

    fn options_ui(&mut self, ui: &mut Ui, _state: &mut AppState) {
        ui.label(egui::RichText::new(t!("create.measure.hint")).weak());
        ui.add_space(4.0);
        match self.measured {
            Some(ms) => {
                ui.label(ms.label());
                ui.label(egui::RichText::new(tf!("create.measure.points", fmt_vec(ms.start), fmt_vec(ms.end))).weak());
                if ui.button(t!("create.measure.clear")).clicked() {
                    self.measured = None;
                }
            }
            None => {
                ui.label(egui::RichText::new(t!("create.measure.none")).weak());
            }
        }
    }

    fn wants_side_panel(&self) -> bool {
        true
    }

    fn cursor(&self, _state: &AppState, _view: &ViewInfo, _pos: Pos2) -> Option<CursorIcon> {
        Some(CursorIcon::Crosshair)
    }

    fn status_hint(&self, _state: &AppState) -> Option<String> {
        Some(match self.measured {
            Some(ms) => ms.label().replace('\n', ", "),
            None => t!("create.measure.hint").to_owned(),
        })
    }

    fn option_values(&self) -> Vec<ToolOption> {
        let Some(ms) = self.measured else { return vec![ToolOption::new("length", "", "read only")] };
        vec![
            ToolOption::new("length", fmt_len(ms.length()), "read only, units"),
            ToolOption::new("delta", fmt_vec(ms.delta()), "read only, x y z"),
            ToolOption::new("start", fmt_vec(ms.start), "x y z"),
            ToolOption::new("end", fmt_vec(ms.end), "x y z"),
        ]
    }

    fn set_option(&mut self, _state: &mut AppState, key: &str, value: &str) -> bool {
        let parsed = || {
            let v: Vec<f64> = value.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            (v.len() == 3 && v.iter().all(|x| x.is_finite())).then(|| DVec3::new(v[0], v[1], v[2]))
        };
        match key {
            "start" | "end" => {
                let Some(p) = parsed() else { return false };
                let ms = self.measured.get_or_insert(Measurement { start: p, end: p });
                if key == "start" {
                    ms.start = p;
                } else {
                    ms.end = p;
                }
                true
            }
            "clear" => {
                self.measured = None;
                true
            }
            "length" | "delta" => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::Pos2;
    use glam::DVec3;
    use hp_app::Tool;
    use hp_app::testing::test_state;

    use super::*;
    use crate::common::Mouse;
    use crate::tests_support::{info_2d, info_3d};

    #[test]
    fn a_drag_in_a_2d_view_measures_on_the_grid_without_selecting() {
        let mut state = test_state();
        let mut tool = MeasureTool::new();
        let view = info_2d(hp_app::ViewKind::Top, 1.0);
        let a = view.screen_of_2d(glam::DVec2::new(3.0, 5.0));
        let b = view.screen_of_2d(glam::DVec2::new(61.0, 45.0));
        tool.handle_mouse(&mut state, &view, &Mouse::drag_start(a, a));
        tool.handle_mouse(&mut state, &view, &Mouse::drag(a, b));
        tool.handle_mouse(&mut state, &view, &Mouse::drag_end(a, b));
        let ms = tool.measurement().expect("measured");
        let d = ms.delta();
        assert!((d.x.abs() - 64.0).abs() < 1e-6 && (d.y.abs() - 48.0).abs() < 1e-6, "{d:?}");
        assert!((ms.length() - 80.0).abs() < 1e-6);
        assert!(state.doc.selection().objects.is_empty(), "nothing selected");
        assert_eq!(tool.option_values()[0].value, "80");
        assert!(tool.cancel(&mut state) && tool.measurement().is_none());
    }

    #[test]
    fn the_3d_view_measures_between_hovered_surfaces() {
        let mut state = test_state();
        let mut tool = MeasureTool::new();
        let view = info_3d(DVec3::new(0.0, -200.0, 50.0), 90.0, 0.0);
        let p = Pos2::new(50.0, 50.0);
        state.hover_world = None;
        assert_eq!(tool.handle_mouse(&mut state, &view, &Mouse::drag_start(p, p)), ToolFlow::Ignored, "sky: nothing");
        state.hover_world = Some(DVec3::new(0.0, 0.0, 0.0));
        tool.handle_mouse(&mut state, &view, &Mouse::drag_start(p, p));
        state.hover_world = Some(DVec3::new(0.0, 30.0, 40.0));
        tool.handle_mouse(&mut state, &view, &Mouse::drag_end(p, p));
        assert!((tool.measurement().expect("measured").length() - 50.0).abs() < 1e-9);
        assert!(tool.set_option(&mut state, "end", "0 0 10"));
        assert!((tool.measurement().unwrap().length() - 10.0).abs() < 1e-9);
        assert!(!tool.set_option(&mut state, "end", "nope"));
    }
}
