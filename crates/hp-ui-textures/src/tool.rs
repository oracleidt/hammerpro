use std::sync::Arc;

use egui::RichText;
use hp_app::actions::{Action, shortcut_label};
use hp_app::state::RightTab;
use hp_app::{AppState, Severity, ToolFlow, ToolId, ViewInfo, ViewInput, t, tf, theme};
use hp_editor::{FaceEdit, FaceRef, ObjRef, PickOptions, SelectOp};
use hp_geom::{Justify, Ray, TextureAlign};
use hp_render::Overlay;

use crate::faces::{self, FaceSummary, Multi};
use crate::mask::{MaskCache, MaskStyle};
use crate::util::{material_sizes, normalize_material, size_lookup};

const SELECT_FILL_SCALE: f32 = 0.7;

fn select_style(state: &AppState) -> MaskStyle {
    let fill = (state.settings.view.selection_fill() * SELECT_FILL_SCALE).clamp(0.0, 1.0);
    MaskStyle { fill: [1.0, 0.22, 0.18, fill], line: [1.0, 0.35, 0.3, 1.0] }
}
const HOVER_LINE: [f32; 4] = [1.0, 0.85, 0.25, 1.0];
const SOURCE_LINE: [f32; 4] = [0.2, 0.85, 1.0, 1.0];

pub fn pick_face(state: &AppState, view: &ViewInfo, pos: egui::Pos2) -> Option<FaceRef> {
    if view.is_2d() {
        return None;
    }
    let (origin, dir) = view.ray(pos);
    let ray = Ray::new(origin, dir);
    let opts = PickOptions { include_entities: false, ..PickOptions::default() };
    let hit = state.view_pick(&ray, &opts)?;
    match (hit.obj, hit.face) {
        (ObjRef::Solid(id), Some(side)) => Some(FaceRef::new(id, side)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickKind {
    Select,
    Toggle,
    SelectSolid { add: bool },
    Eyedropper,
    Apply,
    Nodraw,
    Wrap,
    ApplyAlignment,
}

pub fn click_kind(secondary: bool, m: egui::Modifiers) -> ClickKind {
    let ctrl = m.command || m.ctrl;
    match (secondary, m.alt, m.shift, ctrl) {
        (true, true, true, _) => ClickKind::ApplyAlignment,
        (true, true, false, _) => ClickKind::Wrap,
        (true, false, _, true) => ClickKind::Nodraw,
        (true, false, _, false) => ClickKind::Apply,
        (false, true, _, _) => ClickKind::Eyedropper,
        (false, false, true, add) => ClickKind::SelectSolid { add },
        (false, false, false, true) => ClickKind::Toggle,
        (false, false, false, false) => ClickKind::Select,
    }
}

pub fn fly_click(state: &mut AppState, view: &ViewInfo, pos: egui::Pos2, kind: ClickKind) -> ToolFlow {
    if view.is_2d() {
        return ToolFlow::Ignored;
    }
    match pick_face(state, view, pos) {
        Some(face) => click_face(state, face, kind),
        None if kind == ClickKind::Select => state.doc.clear_face_selection(),
        None => {}
    }
    ToolFlow::Handled
}

pub fn click_face(state: &mut AppState, face: FaceRef, kind: ClickKind) {
    match kind {
        ClickKind::Select => {
            state.doc.select_faces(&[face], SelectOp::Replace);
            pick_material(state, face);
            state.lift_face(face);
        }
        ClickKind::Toggle => {
            state.doc.select_faces(&[face], SelectOp::Toggle);
            if state.doc.selection().faces.contains(&face) {
                state.lift_face(face);
            } else if state.lifted_face() == Some(face) {
                match state.doc.selection().faces.last().copied() {
                    Some(last) => state.lift_face(last),
                    None => state.clear_lifted_face(),
                }
            }
        }
        ClickKind::SelectSolid { add } => {
            let all = state.doc.all_faces_of(&[ObjRef::Solid(face.solid)]);
            state.doc.select_faces(&all, if add { SelectOp::Add } else { SelectOp::Replace });
            state.lift_face(face);
        }
        ClickKind::Eyedropper => {
            pick_material(state, face);
            state.lift_face(face);
        }
        ClickKind::Apply | ClickKind::Nodraw => {
            let material =
                if kind == ClickKind::Nodraw { "tools/toolsnodraw".to_owned() } else { state.current_material.clone() };
            if let Err(e) = state.doc.apply_material(&[face], &material) {
                state.notify(Severity::Error, tf!("tex.tool.apply_failed", e));
            }
        }
        ClickKind::Wrap | ClickKind::ApplyAlignment if state.lifted_face() == Some(face) => {}
        ClickKind::Wrap | ClickKind::ApplyAlignment => match alignment_source(state, face) {
            Some(src) => {
                let material = state.current_material.clone();
                let wrap = kind == ClickKind::Wrap;
                if let Err(e) = state.doc.apply_texture_and_alignment(src, &[face], Some(&material), wrap) {
                    state.notify(Severity::Error, tf!("tex.tool.wrap_failed", e));
                }
            }
            None => state.notify(Severity::Warning, t!("tex.tool.wrap_needs_source")),
        },
    }
}

pub fn start_select_drag(state: &mut AppState, face: FaceRef, add: bool) {
    state.doc.select_faces(&[face], if add { SelectOp::Add } else { SelectOp::Replace });
    if !add {
        pick_material(state, face);
    }
    state.lift_face(face);
}

pub fn alignment_source(state: &AppState, face: FaceRef) -> Option<FaceRef> {
    if let Some(lifted) = state.lifted_face() {
        return (lifted != face).then_some(lifted);
    }
    state.doc.selection().faces.iter().rev().copied().find(|f| *f != face && state.doc.face_side(*f).is_some())
}

pub fn current_source(state: &AppState) -> Option<FaceRef> {
    state
        .lifted_face()
        .or_else(|| state.doc.selection().faces.iter().rev().copied().find(|f| state.doc.face_side(*f).is_some()))
}

pub fn source_text(state: &AppState) -> Option<String> {
    let face = current_source(state)?;
    let side = state.doc.face_side(face)?;
    Some(tf!("tex.tool.source", normalize_material(&side.material), face.solid))
}

fn pick_material(state: &mut AppState, face: FaceRef) {
    if let Some(side) = state.doc.face_side(face) {
        let name = normalize_material(&side.material);
        state.use_material(&name);
    }
}

struct RightPaint {
    kind: ClickKind,
    tag: String,
    done: Vec<FaceRef>,
}

static PAINT_STROKES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn paint_face(state: &mut AppState, stroke: &mut RightPaint, face: FaceRef) {
    if stroke.done.contains(&face) {
        return;
    }
    stroke.done.push(face);
    if matches!(stroke.kind, ClickKind::Wrap | ClickKind::ApplyAlignment) {
        if current_source(state) == Some(face) {
            return;
        }
        if alignment_source(state, face).is_none() {
            if stroke.done.len() == 1 {
                state.notify(Severity::Warning, t!("tex.tool.wrap_needs_source"));
            }
            return;
        }
        if state.doc.selection().faces.contains(&face) {
            return;
        }
    }
    state.doc.begin_merge(t!("tex.tool.paint_undo"), stroke.tag.clone());
    click_face(state, face, stroke.kind);
    state.doc.commit();
}

#[derive(Default)]
struct SummaryCache {
    revision: u64,
    valid: bool,
    faces: Arc<[FaceRef]>,
    summary: Arc<FaceSummary>,
}

pub struct TextureTool {
    hover: Option<FaceRef>,
    hover_key: Option<(egui::Pos2, u64, usize)>,
    hover_view: Option<usize>,
    hover_frame: u64,
    hide_mask: bool,
    treat_as_one: bool,
    fit_u: f64,
    fit_v: f64,
    cache: SummaryCache,
    mask: MaskCache,
    drag_serial: u64,
    saved_objects: Vec<ObjRef>,
    uv: crate::uv_editor::UvEditor,
    painting: bool,
    right_paint: Option<RightPaint>,
    uv_place: UvPlace,
    uv_native: hp_app::native_window::NativeWindow,
    uv_builder: Option<egui::ViewportBuilder>,
}

pub const UV_WINDOW: &str = "uv_editor";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum UvPlace {
    #[default]
    Panel,
    Window,
}

impl Default for TextureTool {
    fn default() -> Self {
        Self {
            hover: None,
            hover_key: None,
            hover_view: None,
            hover_frame: 0,
            hide_mask: false,
            treat_as_one: false,
            fit_u: 1.0,
            fit_v: 1.0,
            cache: SummaryCache::default(),
            mask: MaskCache::default(),
            drag_serial: 0,
            saved_objects: Vec::new(),
            uv: crate::uv_editor::UvEditor::default(),
            painting: false,
            right_paint: None,
            uv_place: UvPlace::Panel,
            uv_native: hp_app::native_window::NativeWindow::default(),
            uv_builder: None,
        }
    }
}

impl TextureTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hovered_face(&self) -> Option<FaceRef> {
        self.hover
    }

    fn shows_highlight(&self, state: &AppState) -> bool {
        !self.hide_mask && !state.doc.selection().faces.is_empty()
    }

    fn highlight_version(&self, state: &AppState, kind: hp_app::ViewKind) -> u64 {
        const TAG: u64 = 0x7E70_0000_0000_0000;
        let generation = if self.shows_highlight(state) { self.mask.generation(state, select_style(state)) } else { 0 };
        TAG ^ ((generation << 2) | crate::mask::slot(kind) as u64)
    }

    fn refresh(&mut self, state: &AppState) {
        let rev = state.doc.revision();
        if !self.cache.valid || self.cache.revision != rev {
            self.cache.faces = state.doc.selection().faces.iter().copied().collect();
            self.cache.summary = Arc::new(faces::summarize(&state.doc, &self.cache.faces));
            self.cache.revision = rev;
            self.cache.valid = true;
        }
    }

    fn report<T>(state: &mut AppState, r: hp_editor::EditResult<T>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                state.notify(Severity::Error, tf!("tex.tool.edit_failed", e));
                None
            }
        }
    }

    fn merge_tag(&mut self, field: &str, r: &egui::Response) -> String {
        if r.drag_started() || r.gained_focus() {
            self.drag_serial += 1;
        }
        format!("hp_face_edit:{field}:{}", self.drag_serial)
    }

    fn edit(&mut self, state: &mut AppState, field: &str, r: &egui::Response, edit: FaceEdit) {
        let tag = self.merge_tag(field, r);
        let faces = Arc::clone(&self.cache.faces);
        let res = faces::apply_edit(&mut state.doc, &faces, &edit, Some(&tag));
        Self::report(state, res);
    }

    fn material_row(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        let summary = Arc::clone(&self.cache.summary);
        let name = summary.material.value().unwrap_or_default();
        let mixed = summary.material.is_mixed();
        let materials = &summary.materials;
        let faces = Arc::clone(&self.cache.faces);
        let frame = egui::Frame::group(ui.style()).inner_margin(4.0);
        let (inner, dropped) = ui.dnd_drop_zone::<hp_app::dnd::DragPayload, _>(frame, |ui| {
            ui.horizontal(|ui| {
                let size = 48.0;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
                ui.painter().rect_filled(rect, 3.0, ui.visuals().extreme_bg_color);
                if !mixed && !name.is_empty() {
                    let thumb = state.assets.thumbnail(ui.ctx(), &name);
                    crate::browser::paint_thumbnail(ui.painter(), rect, thumb, false);
                } else {
                    let half = size * 0.5;
                    for (i, m) in materials.iter().take(4).enumerate() {
                        let offset = egui::vec2((i % 2) as f32 * half, (i / 2) as f32 * half);
                        let cell = egui::Rect::from_min_size(rect.min + offset, egui::Vec2::splat(half)).shrink(1.0);
                        let thumb = state.assets.thumbnail(ui.ctx(), m);
                        crate::browser::paint_thumbnail(ui.painter(), cell, thumb, false);
                    }
                }
                ui.vertical(|ui| {
                    if mixed {
                        let list: Vec<&str> = materials.iter().take(20).map(String::as_str).collect();
                        ui.label(RichText::new(t!("common.multiple_values")).italics()).on_hover_text(list.join("\n"));
                        ui.weak(tf!("tex.face.materials_count", materials.len()));
                    } else {
                        let leaf = RichText::new(crate::util::leaf_name(&name)).strong();
                        ui.add(egui::Label::new(leaf).truncate()).on_hover_text(&name);
                        ui.add(egui::Label::new(RichText::new(crate::util::folder_of(&name)).weak()).truncate());
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t!("tex.face.browse")).on_hover_text(t!("tex.face.browse_tip")).clicked() {
                            crate::shared::set_browse_for_faces(ui.ctx(), true);
                            state.ui.right_tab = RightTab::Textures;
                            state.ui.focus_texture_search = true;
                        }
                        let editable: Vec<String> = if mixed {
                            materials.iter().filter(|m| !m.is_empty()).cloned().collect()
                        } else if name.is_empty() {
                            Vec::new()
                        } else {
                            vec![name.clone()]
                        };
                        if ui
                            .add_enabled(!editable.is_empty(), egui::Button::new(t!("tex.face.edit_material")))
                            .on_hover_text(t!("tex.face.edit_material_tip"))
                            .clicked()
                        {
                            crate::shared::post_editor(ui.ctx(), editable);
                            state.ui.show_material_editor = true;
                        }
                        let current = state.current_material.clone();
                        let side = egui::TextStyle::Button.resolve(ui.style()).size + 2.0;
                        let apply = match hp_app::widgets::current_texture_thumb(&ui.ctx().clone(), state) {
                            Some(thumb) => egui::Button::new((thumb.atom(side), t!("tex.face.apply_current"))),
                            None => egui::Button::new(t!("tex.face.apply_current")),
                        };
                        if ui.add(apply).on_hover_text(tf!("tex.face.apply_current_tip", current)).clicked() {
                            let r = state.doc.apply_material(&faces, &current);
                            Self::report(state, r);
                        }
                        if !mixed
                            && !name.is_empty()
                            && crate::icons::icon_button(ui, crate::icons::Icon::Image, t!("tex.face.make_current"))
                                .clicked()
                        {
                            state.use_material(&name);
                        }
                    });
                });
            });
        });
        let _ = inner;
        if let Some(payload) = dropped
            && let hp_app::dnd::DragPayload::Material(m) = payload.as_ref()
        {
            let r = state.doc.apply_material(&faces, m);
            if Self::report(state, r).is_some() {
                state.use_material(m);
            }
        }
    }

    fn values_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        let s = Arc::clone(&self.cache.summary);
        let prefs = &state.settings.entities;
        let (decimals, shift_step, scale_step) = (prefs.decimals(), prefs.shift_step(), prefs.scale_step());
        let keys = ["tex.face.scale", "tex.face.shift", "tex.face.rotation", "tex.face.lightmap"];
        let widest = keys
            .iter()
            .map(|k| {
                egui::WidgetText::from(t!(k))
                    .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body)
                    .size()
                    .x
            })
            .fold(0.0f32, f32::max);
        let (fw, label_w) = value_widths(ui.available_width(), widest, GRID_GAP);
        let label = |ui: &mut egui::Ui, key: &str| {
            let size = egui::vec2(label_w, ui.spacing().interact_size.y);
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.allocate_ui_with_layout(size, layout, |ui| ui.add(egui::Label::new(t!(key)).truncate()));
        };
        egui::Grid::new("hp_face_values").num_columns(3).spacing([GRID_GAP, 4.0]).show(ui, |ui| {
            ui.label("");
            let header = [fw, ui.spacing().interact_size.y];
            ui.add_sized(header, egui::Label::new(RichText::new("X / U").color(theme::text_weak())));
            ui.add_sized(header, egui::Label::new(RichText::new("Y / V").color(theme::text_weak())));
            ui.end_row();

            label(ui, "tex.face.scale");
            if let Some((v, r)) = multi_f64(ui, fw, &s.u_scale, scale_step, decimals)
                && v.abs() > 1e-4
            {
                self.edit(state, "u_scale", &r, FaceEdit { u_scale: Some(v), ..FaceEdit::default() });
            }
            if let Some((v, r)) = multi_f64(ui, fw, &s.v_scale, scale_step, decimals)
                && v.abs() > 1e-4
            {
                self.edit(state, "v_scale", &r, FaceEdit { v_scale: Some(v), ..FaceEdit::default() });
            }
            ui.end_row();

            label(ui, "tex.face.shift");
            if let Some((v, r)) = multi_f64(ui, fw, &s.u_shift, shift_step, decimals) {
                self.edit(state, "u_shift", &r, FaceEdit { u_shift: Some(v), ..FaceEdit::default() });
            }
            if let Some((v, r)) = multi_f64(ui, fw, &s.v_shift, shift_step, decimals) {
                self.edit(state, "v_shift", &r, FaceEdit { v_shift: Some(v), ..FaceEdit::default() });
            }
            ui.end_row();

            label(ui, "tex.face.rotation");
            if let Some((v, r)) = multi_f64(ui, fw, &s.rotation, 1.0, decimals) {
                self.edit(state, "rotation", &r, FaceEdit { rotation: Some(v), ..FaceEdit::default() });
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ROTATE_GAP;
                ui.spacing_mut().button_padding.x = 2.0;
                let size = [(fw - ROTATE_GAP) / 2.0, ui.spacing().interact_size.y];
                for (label, delta) in [("-90", -90.0), ("+90", 90.0)] {
                    let r = ui.add_sized(size, egui::Button::new(label)).on_hover_text(t!("tex.face.rotate_by"));
                    if r.clicked() {
                        let faces = Arc::clone(&self.cache.faces);
                        let res =
                            state.doc.edit_faces(&faces, &FaceEdit { rotate_by: Some(delta), ..FaceEdit::default() });
                        Self::report(state, res);
                    }
                }
            });
            ui.end_row();

            label(ui, "tex.face.lightmap");
            if let Some((v, r)) = multi_i32(ui, fw, &s.lightmap_scale) {
                self.edit(state, "lightmap", &r, FaceEdit { lightmap_scale: Some(v.max(1)), ..FaceEdit::default() });
            }
            ui.label("");
            ui.end_row();
        });
    }

    fn justify_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        hp_app::widgets::section(ui, t!("tex.face.justify"));
        let modes = [
            (Justify::Left, "tex.face.j_left"),
            (Justify::Right, "tex.face.j_right"),
            (Justify::Top, "tex.face.j_top"),
            (Justify::Bottom, "tex.face.j_bottom"),
            (Justify::Center, "tex.face.j_center"),
            (Justify::Fit, "tex.face.j_fit"),
        ];
        ui.horizontal_wrapped(|ui| {
            for (mode, key) in modes {
                if ui.button(t!(key)).clicked() {
                    let faces = Arc::clone(&self.cache.faces);
                    let mats = Arc::clone(&self.cache.summary);
                    let sizes = material_sizes(state, mats.materials.iter().map(String::as_str));
                    let lookup = size_lookup(&sizes);
                    let r = state.doc.justify_faces(&faces, mode, self.treat_as_one, &lookup);
                    Self::report(state, r);
                }
            }
        });
        ui.checkbox(&mut self.treat_as_one, t!("tex.face.treat_as_one")).on_hover_text(t!("tex.face.treat_as_one_tip"));

        hp_app::widgets::section(ui, t!("tex.face.align"));
        ui.horizontal_wrapped(|ui| {
            for (align, key) in
                [(TextureAlign::World, "tex.face.align_world"), (TextureAlign::Face, "tex.face.align_face")]
            {
                if ui.button(t!(key)).clicked() {
                    let faces = Arc::clone(&self.cache.faces);
                    let r = state.doc.edit_faces(&faces, &FaceEdit { align: Some(align), ..FaceEdit::default() });
                    Self::report(state, r);
                }
            }
            if ui.button(t!("tex.face.align_view")).on_hover_text(t!("tex.face.align_view_tip")).clicked() {
                let faces = Arc::clone(&self.cache.faces);
                let cam = state.cameras.cam3d;
                let r = state.doc.align_faces_to_view(&faces, cam.right(), cam.up());
                Self::report(state, r);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(t!("tex.face.fit_repeats"));
            ui.add(egui::DragValue::new(&mut self.fit_u).speed(0.05).range(0.01..=256.0).max_decimals(2).prefix("U "));
            ui.add(egui::DragValue::new(&mut self.fit_v).speed(0.05).range(0.01..=256.0).max_decimals(2).prefix("V "));
            if ui.button(t!("tex.face.fit")).clicked() {
                let faces = Arc::clone(&self.cache.faces);
                let mats = Arc::clone(&self.cache.summary);
                let sizes = material_sizes(state, mats.materials.iter().map(String::as_str));
                let lookup = size_lookup(&sizes);
                let r = state.doc.fit_faces(&faces, self.fit_u, self.fit_v, self.treat_as_one, &lookup);
                Self::report(state, r);
            }
        });
    }

    fn smoothing_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        hp_app::widgets::section(ui, t!("tex.face.smoothing"));
        let all = self.cache.summary.smoothing_all;
        let any = self.cache.summary.smoothing_any;
        let mut toggle: Option<(u32, bool)> = None;
        let bw = ((ui.available_width() - 7.0 * 2.0) / 8.0).clamp(16.0, 26.0);
        for row in 0..3u32 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.spacing_mut().button_padding.x = 1.0;
                for col in 0..8u32 {
                    let bit = row * 8 + col;
                    let mask = 1u32 << bit;
                    let on = all & mask != 0;
                    let partial = !on && any & mask != 0;
                    let mut text = RichText::new(format!("{}", bit + 1)).monospace();
                    if partial {
                        text = text.color(theme::warning());
                    }
                    let b = egui::Button::selectable(on, text).frame_when_inactive(true);
                    let tip = if partial { t!("tex.face.smoothing_partial") } else { t!("tex.face.smoothing_tip") };
                    if ui.add_sized([bw, 20.0], b).on_hover_text(tip).clicked() {
                        toggle = Some((bit, !on));
                    }
                }
            });
        }
        if let Some((bit, on)) = toggle {
            let faces = Arc::clone(&self.cache.faces);
            let r = faces::set_smoothing_bit(&mut state.doc, &faces, bit, on);
            Self::report(state, r);
        }
    }

    fn disp_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        hp_app::widgets::section(ui, t!("tex.face.disp"));
        ui.horizontal_wrapped(|ui| {
            ui.label(t!("tex.face.disp_create"));
            for power in [2u32, 3, 4] {
                if ui.button(format!("{power}")).on_hover_text(tf!("tex.face.disp_power", power)).clicked() {
                    let faces = Arc::clone(&self.cache.faces);
                    match state.doc.create_displacements(&faces, power) {
                        Ok(0) => state.notify(Severity::Warning, t!("tex.face.disp_none")),
                        Ok(n) => state.notify(Severity::Success, tf!("tex.face.disp_created", n)),
                        Err(e) => state.notify(Severity::Error, tf!("tex.face.disp_failed", e)),
                    }
                }
            }
            let has = self.cache.summary.displacements > 0;
            if ui.add_enabled(has, egui::Button::new(t!("tex.face.disp_destroy"))).clicked() {
                let faces = Arc::clone(&self.cache.faces);
                let r = state.doc.destroy_displacements(&faces);
                if let Some(n) = Self::report(state, r) {
                    state.notify(Severity::Success, tf!("tex.face.disp_destroyed", n));
                }
            }
        });
    }

    fn tools_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(t!("tex.face.mark")).on_hover_text(t!("tex.face.mark_tip")).clicked() {
                let mats = Arc::clone(&self.cache.summary);
                let list = faces::faces_with_materials(&state.doc, &mats.materials);
                state.doc.select_faces(&list, SelectOp::Replace);
                state.notify(Severity::Info, tf!("tex.face.marked", list.len()));
            }
            if ui
                .add(egui::Button::selectable(self.hide_mask, t!("tex.face.hide_mask")).frame_when_inactive(true))
                .on_hover_text(t!("tex.face.hide_mask_tip"))
                .clicked()
            {
                self.hide_mask = !self.hide_mask;
            }
            if ui.button(t!("tex.face.select_none")).clicked() {
                state.doc.clear_face_selection();
            }
        });
    }
}

const FIELD_WIDTH: f32 = 96.0;
const FIELD_MIN_WIDTH: f32 = 64.0;
const ROTATE_GAP: f32 = 4.0;
const GRID_GAP: f32 = 8.0;

pub(crate) fn value_widths(available: f32, widest_label: f32, gap: f32) -> (f32, f32) {
    let field = ((available - widest_label - 2.0 * gap) / 2.0).clamp(FIELD_MIN_WIDTH, FIELD_WIDTH);
    let label = (available - 2.0 * (field + gap)).clamp(24.0, widest_label.max(24.0));
    (field, label)
}

fn multi_f64(
    ui: &mut egui::Ui,
    width: f32,
    m: &Multi<f64>,
    speed: f64,
    decimals: usize,
) -> Option<(f64, egui::Response)> {
    let mut v = m.value()?;
    let mut dv = egui::DragValue::new(&mut v).speed(speed).max_decimals(decimals);
    if m.is_mixed() {
        let text = mixed_text(ui, width);
        dv = dv.custom_formatter(move |_, _| text.clone());
    }
    let r = ui.add_sized([width, ui.spacing().interact_size.y], dv);
    let r = if m.is_mixed() { r.on_hover_text(t!("common.multiple_values")) } else { r };
    (r.changed() && v.is_finite()).then_some((v, r))
}

fn mixed_text(ui: &egui::Ui, width: f32) -> String {
    let full = t!("common.multiple_values");
    let text_w = egui::WidgetText::from(full)
        .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button)
        .size()
        .x;
    if text_w + 2.0 * ui.spacing().button_padding.x <= width { full.to_owned() } else { "...".to_owned() }
}

fn multi_i32(ui: &mut egui::Ui, width: f32, m: &Multi<i32>) -> Option<(i32, egui::Response)> {
    let mut v = m.value()?;
    let mut dv = egui::DragValue::new(&mut v).speed(0.25).range(1..=1024);
    if m.is_mixed() {
        let text = mixed_text(ui, width);
        dv = dv.custom_formatter(move |_, _| text.clone());
    }
    let r = ui.add_sized([width, ui.spacing().interact_size.y], dv);
    let r = if m.is_mixed() { r.on_hover_text(t!("common.multiple_values")) } else { r };
    r.changed().then_some((v, r))
}

impl hp_app::Tool for TextureTool {
    fn id(&self) -> ToolId {
        ToolId::Texture
    }

    fn set_option(&mut self, state: &mut AppState, key: &str, value: &str) -> bool {
        let flag = match value.to_ascii_lowercase().as_str() {
            "on" | "true" | "1" => Some(true),
            "off" | "false" | "0" => Some(false),
            _ => None,
        };
        match key {
            "uv_place" => {
                let place = match value.to_ascii_lowercase().as_str() {
                    "panel" => UvPlace::Panel,
                    "window" | "detached" => UvPlace::Window,
                    _ => return false,
                };
                self.uv_place = place;
                true
            }
            "uv_all_faces" => flag.map(|f| self.uv.all_faces = f).is_some(),
            _ => self.uv.set_option(state, key, value),
        }
    }

    fn option_values(&self) -> Vec<hp_app::tool::ToolOption> {
        use hp_app::tool::ToolOption;
        let place = match self.uv_place {
            UvPlace::Panel => "panel",
            UvPlace::Window => "window",
        };
        let mut out = vec![
            ToolOption::new(
                "uv_place",
                place,
                "where the UV editor is: panel (docked in the Face edit panel) or window (a window of its own, like \
                 the Compile and run window)",
            ),
            ToolOption::new(
                "uv_all_faces",
                if self.uv.all_faces { "on" } else { "off" },
                "UV editor: edit every selected face (on) or only the edited one (off)",
            ),
        ];
        out.extend(self.uv.option_values());
        out
    }

    fn activate(&mut self, state: &mut AppState) {
        self.saved_objects = state.doc.selected_objects();
        if state.doc.selection().faces.is_empty() && !self.saved_objects.is_empty() {
            let faces = faces::faces_of_selected_solids(&state.doc);
            state.doc.select_faces(&faces, SelectOp::Replace);
        }
        if !self.saved_objects.is_empty() {
            state.doc.select(&[], SelectOp::Replace);
        }
        self.cache.valid = false;
        state.ui.right_tab = RightTab::Tool;
        self.hover = None;
    }

    fn deactivate(&mut self, state: &mut AppState) {
        self.mask.clear();
        state.doc.clear_face_selection();
        let saved = std::mem::take(&mut self.saved_objects);
        if !saved.is_empty() {
            state.doc.select(&saved, SelectOp::Replace);
        }
        self.hover = None;
        self.hover_key = None;
        if state.ui.right_tab == RightTab::Tool {
            state.ui.right_tab = RightTab::Textures;
        }
    }

    fn view_input(&mut self, state: &mut AppState, input: &ViewInput<'_>) -> ToolFlow {
        let this_view = input.view.index;
        let pointer = input.pointer.filter(|_| !input.view.is_2d() && !input.navigating);
        let Some(pos) = pointer else {
            if self.hover_view == Some(this_view) {
                self.hover = None;
                self.hover_key = None;
                self.hover_view = None;
            }
            return ToolFlow::Ignored;
        };
        let key = (pos, state.doc.revision(), this_view);
        if self.hover_key != Some(key) {
            self.hover = pick_face(state, input.view, pos);
            self.hover_key = Some(key);
        }
        self.hover_view = Some(this_view);
        self.hover_frame = state.frame.index;
        let r = input.response;
        let plain = !input.modifiers.alt;
        if r.drag_started_by(egui::PointerButton::Primary) && plain {
            self.painting = true;
            if let Some(face) = self.hover {
                let add = input.modifiers.ctrl || input.modifiers.command || input.modifiers.shift;
                start_select_drag(state, face, add);
            }
            return ToolFlow::Handled;
        }
        if self.painting {
            if r.dragged_by(egui::PointerButton::Primary) {
                if let Some(face) = self.hover
                    && !state.doc.selection().faces.contains(&face)
                {
                    state.doc.select_faces(&[face], SelectOp::Add);
                }
                return ToolFlow::Handled;
            }
            self.painting = false;
            if r.drag_stopped() {
                return ToolFlow::Handled;
            }
        }
        if r.drag_started_by(egui::PointerButton::Secondary) {
            let serial = PAINT_STROKES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut stroke = RightPaint {
                kind: click_kind(true, input.modifiers),
                tag: format!("hp_texture_paint:{serial}"),
                done: Vec::new(),
            };
            let origin = r.ctx.input(|i| i.pointer.press_origin());
            if let Some(face) = origin.and_then(|p| pick_face(state, input.view, p)) {
                paint_face(state, &mut stroke, face);
            }
            if let Some(face) = self.hover {
                paint_face(state, &mut stroke, face);
            }
            self.right_paint = Some(stroke);
            return ToolFlow::Handled;
        }
        if let Some(mut stroke) = self.right_paint.take() {
            if r.dragged_by(egui::PointerButton::Secondary) {
                if let Some(face) = self.hover {
                    paint_face(state, &mut stroke, face);
                }
                self.right_paint = Some(stroke);
                return ToolFlow::Handled;
            }
            if r.drag_stopped() {
                return ToolFlow::Handled;
            }
        }
        let kind = if r.clicked() {
            Some(click_kind(false, input.modifiers))
        } else if r.secondary_clicked() {
            Some(click_kind(true, input.modifiers))
        } else {
            None
        };
        let Some(kind) = kind else { return ToolFlow::Ignored };
        match self.hover {
            Some(face) => click_face(state, face, kind),
            None => {
                if kind == ClickKind::Select {
                    state.doc.clear_face_selection();
                }
            }
        }
        ToolFlow::Handled
    }

    fn click_while_flying(
        &mut self,
        state: &mut AppState,
        view: &ViewInfo,
        pos: egui::Pos2,
        modifiers: egui::Modifiers,
    ) -> ToolFlow {
        fly_click(state, view, pos, click_kind(false, modifiers))
    }

    fn secondary_click_while_flying(
        &mut self,
        state: &mut AppState,
        view: &ViewInfo,
        pos: egui::Pos2,
        modifiers: egui::Modifiers,
    ) -> ToolFlow {
        if modifiers.shift && !modifiers.ctrl && !modifiers.command && !modifiers.alt {
            return ToolFlow::Ignored;
        }
        fly_click(state, view, pos, click_kind(true, modifiers))
    }

    fn overlay(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        self.overlay_impl(state, view, out);
    }

    fn retained_overlay_version(&self, state: &AppState, view: &ViewInfo) -> Option<u64> {
        Some(self.highlight_version(state, view.kind))
    }

    fn retained_overlay(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        if self.shows_highlight(state) {
            self.mask.get(state, view.kind, select_style(state)).emit(out);
        }
    }

    fn options_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        self.refresh(state);
        self.uv_window(ui.ctx(), state);
        let (label, (changed, fill)) = hp_app::widgets::slider_row(ui, t!("tex.highlight"), |ui| {
            let mut fill = state.settings.view.selection_fill() * 100.0;
            let changed = ui
                .add(egui::Slider::new(&mut fill, 0.0..=100.0).suffix(" %").max_decimals(0))
                .on_hover_text(t!("tex.highlight_tip"))
                .changed();
            (changed, fill)
        });
        label.on_hover_text(t!("tex.highlight_tip"));
        if changed {
            state.settings.view.selection_fill_3d = fill / 100.0;
            state.settings_dirty = true;
        }
        let count = self.cache.summary.count;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let text = if self.cache.summary.displacements > 0 {
                    tf!("tex.face.count_disp", count, self.cache.summary.displacements)
                } else {
                    tf!("tex.face.count", count)
                };
                ui.weak(text);
            });
        });
        ui.horizontal_wrapped(|ui| {
            for (action, text, enabled) in [
                (Action::FaceSelectionBack, t!("tex.face.prev_selection"), state.doc.can_face_selection_back()),
                (Action::FaceSelectionForward, t!("tex.face.next_selection"), state.doc.can_face_selection_forward()),
            ] {
                let mut tip = action.label().to_owned();
                if let Some(sc) = state.keys.shortcut(action) {
                    tip.push_str(&format!(" ({})", shortcut_label(&sc)));
                }
                if ui.add_enabled(enabled, egui::Button::new(text).small()).on_hover_text(tip).clicked() {
                    if action == Action::FaceSelectionBack {
                        state.doc.face_selection_back();
                    } else {
                        state.doc.face_selection_forward();
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| match source_text(state) {
            Some(text) => {
                ui.label(RichText::new(text).color(hp_app::theme::info()).small());
                if state.lifted_face().is_some()
                    && ui
                        .small_button(t!("tex.tool.source_clear"))
                        .on_hover_text(t!("tex.tool.source_clear_tip"))
                        .clicked()
                {
                    state.clear_lifted_face();
                }
            }
            None => {
                ui.weak(RichText::new(t!("tex.tool.source_none")).small());
            }
        });
        ui.separator();
        egui::ScrollArea::vertical().id_salt("hp_face_edit_scroll").auto_shrink([false, false]).show(ui, |ui| {
            if count == 0 {
                ui.add_space(6.0);
                ui.label(RichText::new(t!("tex.face.none")).color(ui.visuals().weak_text_color()));
                return;
            }
            self.material_row(ui, state);
            ui.add_space(4.0);
            self.values_ui(ui, state);
            egui::CollapsingHeader::new(hp_app::widgets::header_text(ui, RichText::new(t!("tex.uv.title")).strong()))
                .id_salt("hp_face_uv_editor")
                .default_open(true)
                .show(ui, |ui| {
                    if self.uv_place != UvPlace::Panel {
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(t!("tex.uv.in_window"));
                            if ui.small_button(t!("tex.uv.back_to_panel")).clicked() {
                                self.uv_place = UvPlace::Panel;
                            }
                        });
                        return;
                    }
                    if ui.small_button(t!("tex.uv.detach")).on_hover_text(t!("tex.uv.detach_tip")).clicked() {
                        self.uv_place = UvPlace::Window;
                    }
                    self.uv.fill = false;
                    let faces = Arc::clone(&self.cache.faces);
                    self.uv.ui(ui, state, &faces);
                });
            self.justify_ui(ui, state);
            self.smoothing_ui(ui, state);
            self.disp_ui(ui, state);
            hp_app::widgets::section(ui, t!("tex.face.selection"));
            self.tools_ui(ui, state);
        });
    }

    fn wants_side_panel(&self) -> bool {
        true
    }

    fn panel_label_key(&self) -> &'static str {
        "tex.face.title"
    }

    fn cursor(&self, _state: &AppState, view: &ViewInfo, _pos: egui::Pos2) -> Option<egui::CursorIcon> {
        (!view.is_2d() && self.hover.is_some()).then_some(egui::CursorIcon::PointingHand)
    }

    fn status_hint(&self, state: &AppState) -> Option<String> {
        let mut text = t!("tex.tool.hint").to_owned();
        if state.settings.workflow.nav_scheme.right_free() {
            text = format!("{text} {}", t!("tex.tool.hint_paint"));
        }
        if let Some(source) = source_text(state) {
            text = format!("{source}. {text}");
        }
        Some(text)
    }

    fn cancel(&mut self, state: &mut AppState) -> bool {
        if state.doc.selection().faces.is_empty() {
            return false;
        }
        state.doc.clear_face_selection();
        true
    }
}

impl TextureTool {
    fn overlay_impl(&self, state: &AppState, view: &ViewInfo, out: &mut Overlay) {
        let fresh = state.frame.index <= self.hover_frame.saturating_add(1);
        if !view.is_2d()
            && fresh
            && let Some(h) = self.hover
        {
            crate::mask::face_outline(state, h, HOVER_LINE, true, out);
        }
        if !self.hide_mask
            && let Some(source) = current_source(state)
        {
            crate::mask::face_outline(state, source, SOURCE_LINE, true, out);
        }
    }

    fn uv_window(&mut self, ctx: &egui::Context, state: &mut AppState) {
        if self.uv_place == UvPlace::Panel {
            self.uv_native.forget();
            self.uv_builder = None;
            return;
        }
        let faces = Arc::clone(&self.cache.faces);
        let mut open = true;
        let mut back = false;
        if ctx.embed_viewports() {
            hp_app::chrome::Window::new(t!("tex.uv.title"))
                .id(egui::Id::unique("hp_uv_editor_window"))
                .default_size([580.0, 800.0])
                .resizable(true)
                .open(&mut open)
                .show(ctx, |ui| {
                    if ui.small_button(t!("tex.uv.back_to_panel")).clicked() {
                        back = true;
                    }
                    self.uv_contents(ui, state, &faces);
                });
        } else {
            let native = state.settings.ui.native_frames;
            let builder = self.uv_builder.get_or_insert_with(|| {
                hp_app::native_window::builder(
                    ctx,
                    t!("tex.uv.title"),
                    egui::vec2(640.0, 860.0),
                    egui::vec2(320.0, 360.0),
                    state.settings.ui.uv_window.as_ref(),
                    native,
                )
            });
            *builder = hp_app::chrome::builder(builder.clone(), native);
            let builder = builder.clone();
            let title = builder.title.clone().unwrap_or_default();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("hp_uv_editor_viewport"),
                builder,
                |ui, _class| {
                    let ctx = ui.ctx().clone();
                    let restore = state.settings.ui.uv_window.clone();
                    if let Some(now) = self.uv_native.follow(&ctx, &title, restore.as_ref(), Some(UV_WINDOW))
                        && restore.as_ref() != Some(&now)
                    {
                        state.settings.ui.uv_window = Some(now);
                        state.settings_dirty = true;
                    }
                    let spec = hp_app::chrome::ChromeSpec::dialog(t!("tex.uv.title"), native);
                    let ((), frame) = hp_app::chrome::dialog(ui, spec, |ui| {
                        egui::CentralPanel::default().show(ui, |ui| {
                            if native && ui.small_button(t!("tex.uv.back_to_panel")).clicked() {
                                back = true;
                            }
                            self.uv_contents(ui, state, &faces);
                        });
                    });
                    match frame.clicked {
                        Some(hp_app::chrome::ChromeButton::Place) => back = true,
                        Some(hp_app::chrome::ChromeButton::Close) => open = false,
                        _ => {}
                    }
                    if ctx.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                },
            );
        }
        if back || !open {
            self.uv_place = UvPlace::Panel;
            self.uv_native.forget();
            self.uv_builder = None;
        }
    }

    fn uv_contents(&mut self, ui: &mut egui::Ui, state: &mut AppState, faces: &[FaceRef]) {
        if faces.is_empty() {
            ui.weak(t!("tex.face.none"));
            return;
        }
        self.uv.fill = true;
        self.uv.ui(ui, state, faces);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    use hp_app::Tool;

    #[test]
    fn uv_editor_options() {
        use hp_app::Tool;
        let mut state = hp_app::testing::test_state();
        let mut tool = TextureTool::new();
        let get = |t: &TextureTool, k: &str| t.option_values().into_iter().find(|o| o.key == k).map(|o| o.value);
        assert!(tool.set_option(&mut state, "uv_place", "window"));
        assert!(tool.set_option(&mut state, "uv_mode", "edge"));
        assert!(tool.set_option(&mut state, "uv_layer", "bump2"));
        assert!(tool.set_option(&mut state, "uv_keep_layers", "off"));
        assert!(tool.set_option(&mut state, "uv_all_faces", "off"));
        assert!(tool.set_option(&mut state, "uv_fit_tiles", "2"));
        assert!(!tool.set_option(&mut state, "uv_mode", "corner"));
        assert!(!tool.set_option(&mut state, "uv_layer", "nope"));
        assert_eq!(get(&tool, "uv_place").as_deref(), Some("window"));
        assert!(tool.set_option(&mut state, "uv_place", "panel"));
        assert!(tool.set_option(&mut state, "uv_place", "detached"));
        assert_eq!(get(&tool, "uv_place").as_deref(), Some("window"));
        assert!(!tool.set_option(&mut state, "uv_place", "floating"));
        assert_eq!(get(&tool, "uv_mode").as_deref(), Some("edge"));
        assert_eq!(get(&tool, "uv_layer").as_deref(), Some("bump2"));
        assert_eq!(get(&tool, "uv_keep_layers").as_deref(), Some("off"));
        assert_eq!(get(&tool, "uv_all_faces").as_deref(), Some("off"));
        assert_eq!(get(&tool, "uv_fit_tiles").as_deref(), Some("2"));
    }

    #[test]
    fn click_mapping() {
        let none = egui::Modifiers::NONE;
        assert_eq!(click_kind(false, none), ClickKind::Select);
        assert_eq!(click_kind(false, egui::Modifiers::COMMAND), ClickKind::Toggle);
        assert_eq!(click_kind(false, egui::Modifiers::SHIFT), ClickKind::SelectSolid { add: false });
        assert_eq!(
            click_kind(false, egui::Modifiers { shift: true, command: true, ..none }),
            ClickKind::SelectSolid { add: true }
        );
        assert_eq!(click_kind(false, egui::Modifiers::ALT), ClickKind::Eyedropper);
        assert_eq!(click_kind(true, none), ClickKind::Apply);
        assert_eq!(click_kind(true, egui::Modifiers::CTRL), ClickKind::Nodraw);
        assert_eq!(click_kind(true, egui::Modifiers::COMMAND), ClickKind::Nodraw);
        assert_eq!(click_kind(true, egui::Modifiers::ALT), ClickKind::Wrap);
        assert_eq!(click_kind(true, egui::Modifiers { alt: true, ctrl: true, ..none }), ClickKind::Wrap);
        assert_eq!(click_kind(true, egui::Modifiers { alt: true, shift: true, ..none }), ClickKind::ApplyAlignment);
    }

    #[test]
    fn lifted_face_is_the_alignment_source() {
        let mut state = hp_app::testing::test_state();
        let (src, dst, other) = (FaceRef::new(2, 0), FaceRef::new(3, 0), FaceRef::new(3, 1));
        state.doc.edit_faces(&[src], &FaceEdit { u_shift: Some(11.0), ..FaceEdit::default() }).unwrap();
        state.doc.clear_face_selection();
        click_face(&mut state, src, ClickKind::Eyedropper);
        assert!(state.doc.selected_faces().is_empty());
        assert_eq!(alignment_source(&state, dst), Some(src));
        assert_eq!(alignment_source(&state, src), None);
        state.use_material("brick/brickwall001a");
        click_face(&mut state, dst, ClickKind::ApplyAlignment);
        let (s, d) = (state.doc.face_side(src).unwrap().clone(), state.doc.face_side(dst).unwrap().clone());
        assert_eq!(d.material, "brick/brickwall001a");
        assert_eq!((d.uaxis, d.vaxis), (s.uaxis, s.vaxis));
        state.doc.select_faces(&[other, dst], SelectOp::Replace);
        assert_eq!(alignment_source(&state, other), Some(src));
        state.clear_lifted_face();
        assert_eq!(alignment_source(&state, src), Some(dst));
    }

    #[test]
    fn eyedropper_wins_over_an_older_face_selection() {
        let mut state = hp_app::testing::test_state();
        let (a, b, dst) = (FaceRef::new(2, 0), FaceRef::new(3, 0), FaceRef::new(3, 5));
        click_face(&mut state, a, ClickKind::Select);
        click_face(&mut state, b, ClickKind::Eyedropper);
        assert_eq!(state.doc.selected_faces(), [a]);
        assert_eq!(alignment_source(&state, dst), Some(b));
        assert_eq!(current_source(&state), Some(b));
        let text = source_text(&state).expect("status text");
        assert!(text.contains("concrete/concretefloor001a") && text.contains('3'), "{text}");
    }

    #[test]
    fn source_follows_toggle_and_solid_clicks() {
        let mut state = hp_app::testing::test_state();
        let (a, b, c) = (FaceRef::new(2, 0), FaceRef::new(2, 1), FaceRef::new(3, 2));
        click_face(&mut state, a, ClickKind::Select);
        click_face(&mut state, b, ClickKind::Toggle);
        assert_eq!(state.lifted_face(), Some(b));
        click_face(&mut state, b, ClickKind::Toggle);
        assert_eq!(state.lifted_face(), Some(a));
        click_face(&mut state, a, ClickKind::Toggle);
        assert_eq!(state.lifted_face(), None);
        click_face(&mut state, c, ClickKind::SelectSolid { add: false });
        assert_eq!(state.doc.selected_faces().len(), 6);
        assert_eq!(state.lifted_face(), Some(c));
        assert_eq!(alignment_source(&state, a), Some(c));
    }

    #[test]
    fn drag_selection_lifts_like_a_click() {
        let mut state = hp_app::testing::test_state();
        let (a, b) = (FaceRef::new(3, 0), FaceRef::new(2, 0));
        state.use_material("tools/toolsnodraw");
        start_select_drag(&mut state, a, false);
        assert_eq!(state.lifted_face(), Some(a));
        assert_eq!(state.current_material, "concrete/concretefloor001a");
        start_select_drag(&mut state, b, true);
        assert_eq!(state.lifted_face(), Some(b));
        assert_eq!(state.current_material, "concrete/concretefloor001a");
    }

    #[test]
    fn deleted_source_is_forgotten_and_never_used() {
        let mut state = hp_app::testing::test_state();
        let (src, dst) = (FaceRef::new(3, 0), FaceRef::new(2, 0));
        click_face(&mut state, src, ClickKind::Eyedropper);
        state.doc.delete(&[ObjRef::Solid(3)]).unwrap();
        state.sync_lifted_face();
        assert_eq!(state.runtime.selection.lifted_face, None);
        assert!(state.doc.undo());
        state.sync_lifted_face();
        assert_eq!(state.lifted_face(), None);
        let before = state.doc.face_side(dst).unwrap().clone();
        click_face(&mut state, dst, ClickKind::Wrap);
        assert_eq!(state.doc.face_side(dst), Some(&before));
    }

    #[test]
    fn wrapping_the_source_onto_itself_does_nothing() {
        let mut state = hp_app::testing::test_state();
        let src = FaceRef::new(3, 0);
        click_face(&mut state, src, ClickKind::Select);
        state.use_material("brick/brickwall001a");
        let before = state.doc.face_side(src).unwrap().clone();
        let revision = state.doc.revision();
        click_face(&mut state, src, ClickKind::Wrap);
        click_face(&mut state, src, ClickKind::ApplyAlignment);
        assert_eq!(state.doc.face_side(src), Some(&before));
        assert_eq!(state.doc.revision(), revision);
    }

    #[test]
    fn plain_apply_keeps_the_target_alignment() {
        let mut state = hp_app::testing::test_state();
        let (src, dst) = (FaceRef::new(3, 0), FaceRef::new(2, 0));
        state.doc.edit_faces(&[src], &FaceEdit { u_shift: Some(37.0), ..FaceEdit::default() }).unwrap();
        click_face(&mut state, src, ClickKind::Eyedropper);
        state.use_material("brick/brickwall001a");
        let before = state.doc.face_side(dst).unwrap().clone();
        click_face(&mut state, dst, ClickKind::Apply);
        let after = state.doc.face_side(dst).unwrap();
        assert_eq!(after.material, "brick/brickwall001a");
        assert_eq!((after.uaxis, after.vaxis, after.rotation), (before.uaxis, before.vaxis, before.rotation));
    }

    #[test]
    fn click_actions() {
        let mut state = hp_app::testing::test_state();
        let f = FaceRef::new(2, 0);
        let material = state.doc.face_side(f).unwrap().material.to_ascii_lowercase();
        let before = state.doc.face_side(f).unwrap().clone();
        state.use_material("tools/toolsnodraw");
        click_face(&mut state, f, ClickKind::Select);
        assert_eq!(state.doc.selected_faces(), [f]);
        assert_eq!(state.current_material, material);
        assert_eq!(state.doc.face_side(f), Some(&before));
        click_face(&mut state, FaceRef::new(2, 1), ClickKind::Toggle);
        assert_eq!(state.doc.selected_faces().len(), 2);
        click_face(&mut state, FaceRef::new(2, 1), ClickKind::Toggle);
        assert_eq!(state.doc.selected_faces(), [f]);
        click_face(&mut state, FaceRef::new(3, 0), ClickKind::SelectSolid { add: false });
        assert_eq!(state.doc.selected_faces().len(), 6);
        click_face(&mut state, f, ClickKind::SelectSolid { add: true });
        assert_eq!(state.doc.selected_faces().len(), 12);

        click_face(&mut state, FaceRef::new(3, 2), ClickKind::Eyedropper);
        assert_eq!(state.current_material, "concrete/concretefloor001a");

        state.use_material("brick/brickwall001a");
        let before = state.doc.history_len().0;
        click_face(&mut state, f, ClickKind::Apply);
        assert_eq!(state.doc.face_side(f).map(|s| s.material.as_str()), Some("brick/brickwall001a"));
        assert_eq!(state.doc.history_len().0, before + 1);

        state.doc.select_faces(&[FaceRef::new(2, 0)], SelectOp::Replace);
        click_face(&mut state, FaceRef::new(2, 2), ClickKind::Wrap);
        assert_eq!(state.doc.face_side(FaceRef::new(2, 2)).map(|s| s.material.as_str()), Some("brick/brickwall001a"));

        let before = state.doc.face_side(f).unwrap().clone();
        let selected = state.doc.selected_faces();
        let steps = state.doc.history_len().0;
        click_face(&mut state, f, click_kind(true, egui::Modifiers::CTRL));
        assert_eq!(state.doc.face_side(f).unwrap().material, "tools/toolsnodraw");
        assert_eq!(state.current_material, "brick/brickwall001a");
        assert_eq!(state.doc.selected_faces(), selected);
        assert_eq!(state.doc.face_side(FaceRef::new(2, 2)).unwrap().material, "brick/brickwall001a");
        assert_eq!(state.doc.history_len().0, steps + 1);
        assert!(state.doc.undo());
        assert_eq!(state.doc.face_side(f), Some(&before));
        assert!(state.doc.redo());
        assert_eq!(state.doc.face_side(f).unwrap().material, "tools/toolsnodraw");
    }

    #[test]
    fn undo_brings_back_deselected_faces() {
        let mut state = hp_app::testing::test_state();
        state.apply_selection_undo_setting();
        assert!(state.doc.records_selection(), "on by default");
        let dirty = state.doc.is_dirty();
        let mut tool = TextureTool::new();
        tool.activate(&mut state);
        let (f, g) = (FaceRef::new(2, 0), FaceRef::new(3, 1));
        click_face(&mut state, f, ClickKind::Select);
        state.doc.end_selection_burst();
        click_face(&mut state, g, ClickKind::Toggle);
        state.doc.end_selection_burst();
        state.use_material("brick/brickwall001a");
        click_face(&mut state, g, ClickKind::Apply);
        state.doc.end_selection_burst();
        assert!(tool.cancel(&mut state));
        state.doc.end_selection_burst();
        assert!(state.doc.selected_faces().is_empty());
        assert_eq!(state.doc.undo_label(), Some(hp_editor::FACE_SELECTION_STEP));
        assert!(state.doc.undo());
        assert_eq!(state.doc.selected_faces(), [f, g], "the faces, in their order");
        assert!(state.doc.undo(), "the material");
        let material = state.doc.face_side(g).map(|s| s.material.to_ascii_lowercase());
        assert_eq!(material.as_deref(), Some("concrete/concretefloor001a"));
        assert_eq!(state.doc.selected_faces(), [f, g]);
        assert!(state.doc.undo());
        assert_eq!(state.doc.selected_faces(), [f]);
        assert_eq!(state.doc.is_dirty(), dirty, "selection steps are not modifications");
        assert!(state.doc.redo() && state.doc.redo() && state.doc.redo());
        assert!(state.doc.selected_faces().is_empty());
        state.settings.edit.undo_restores_selection = false;
        state.apply_selection_undo_setting();
        let steps = state.doc.history_len().0;
        click_face(&mut state, f, ClickKind::Select);
        state.doc.end_selection_burst();
        assert_eq!(state.doc.history_len().0, steps);
    }

    #[test]
    fn activation_converts_selection() {
        let mut state = hp_app::testing::test_state();
        state.doc.select(&[ObjRef::Solid(2)], SelectOp::Replace);
        let mut tool = TextureTool::new();
        tool.activate(&mut state);
        assert_eq!(state.doc.selected_faces().len(), 6);
        assert!(state.doc.selected_objects().is_empty());
        assert_eq!(state.ui.right_tab, RightTab::Tool);
        assert!(tool.cancel(&mut state));
        assert!(state.doc.selected_faces().is_empty());
        assert!(!tool.cancel(&mut state));
        tool.deactivate(&mut state);
        assert_eq!(state.doc.selected_objects(), [ObjRef::Solid(2)]);
        assert_eq!(state.ui.right_tab, RightTab::Textures);
    }

    fn retained(tool: &TextureTool, state: &AppState, view: &ViewInfo) -> Overlay {
        let mut out = Overlay::default();
        tool.retained_overlay(state, view, &mut out);
        out
    }

    #[test]
    fn overlay_of_selected_faces() {
        let mut state = hp_app::testing::test_state();
        state.doc.select_faces(&[FaceRef::new(2, 0), FaceRef::new(3, 1)], SelectOp::Replace);
        let tool = TextureTool::new();
        let (view, top) = views();
        let out = retained(&tool, &state, &view);
        assert_eq!(out.triangles.len(), 4);
        assert_eq!(out.lines.len(), 8);
        assert!(out.lines_on_top.is_empty());
        let out2 = retained(&tool, &state, &top);
        assert!(out2.triangles.is_empty());
        assert!(out2.lines.is_empty());
        assert_eq!(out2.lines_on_top.len(), 7);
        let mut frame = Overlay::default();
        tool.overlay(&state, &view, &mut frame);
        assert!(frame.triangles.is_empty(), "the live overlay only outlines the alignment source face");
    }

    fn views() -> (ViewInfo, ViewInfo) {
        let view = ViewInfo {
            index: 0,
            kind: hp_app::ViewKind::Perspective,
            rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            cam3d: hp_app::view::Camera3d::default(),
            cam2d: hp_app::view::Camera2d::default(),
            pixels_per_point: 1.0,
            grid: 16.0,
        };
        (view, ViewInfo { index: 1, kind: hp_app::ViewKind::Top, ..view })
    }

    #[test]
    fn shared_edges_are_drawn_once() {
        let mut state = hp_app::testing::test_state();
        let all = state.doc.all_faces_of(&[ObjRef::Solid(2)]);
        state.doc.select_faces(&all, SelectOp::Replace);
        let tool = TextureTool::new();
        let (view, top) = views();
        let out = retained(&tool, &state, &view);
        assert_eq!(out.triangles.len(), 12);
        assert_eq!(out.lines.len(), 12);
        let top_z = state.doc.scene().solid(2).map(|n| n.bounds.max.z).unwrap_or_default();
        let on_top = |t: &&hp_render::OverlayTri| t.p.iter().all(|p| (f64::from(p[2]) - top_z).abs() < 1e-6);
        assert_eq!(out.triangles.iter().filter(on_top).count(), 2, "the top face highlight lies exactly on the face");
        let out = retained(&tool, &state, &top);
        assert_eq!(out.lines_on_top.len(), 4);
    }

    #[test]
    fn retained_highlight_is_rebuilt_only_when_it_changes() {
        let mut state = hp_app::testing::test_state();
        let all = state.doc.all_faces_of(&[ObjRef::Solid(2)]);
        state.doc.select_faces(&all, SelectOp::Replace);
        let mut tool = TextureTool::new();
        let (view, top) = views();
        let version = |tool: &TextureTool, state: &AppState, v: &ViewInfo| tool.retained_overlay_version(state, v);
        let v3d = version(&tool, &state, &view);
        let v2d = version(&tool, &state, &top);
        assert!(v3d.is_some());
        assert_ne!(v3d, v2d, "2D and 3D content differ");
        let mut moved = view;
        moved.index = 2;
        moved.cam3d.pos = glam::DVec3::new(-900.0, 300.0, -400.0);
        moved.cam3d.look_at(glam::DVec3::ZERO);
        assert_eq!(version(&tool, &state, &moved), v3d);
        let panned =
            ViewInfo { cam2d: hp_app::view::Camera2d { center: glam::DVec2::new(20000.0, 0.0), zoom: 0.05 }, ..top };
        assert_eq!(version(&tool, &state, &panned), v2d);
        assert_eq!(retained(&tool, &state, &view), retained(&tool, &state, &moved));
        assert_eq!(retained(&tool, &state, &top), retained(&tool, &state, &panned));

        let edit = FaceEdit { u_shift: Some(7.0), ..FaceEdit::default() };
        state.doc.edit_faces(&all, &edit).unwrap();
        state.doc.apply_material(&all, "brick/brickwall001a").unwrap();
        assert_eq!(version(&tool, &state, &view), v3d);

        state.doc.select_faces(&all[..2], SelectOp::Replace);
        let v_sel = version(&tool, &state, &view);
        assert_ne!(v_sel, v3d);
        assert_eq!(retained(&tool, &state, &view).triangles.len(), 4);

        state.doc.translate(&[ObjRef::Solid(2)], glam::DVec3::new(0.0, 0.0, 512.0)).unwrap();
        let v_moved = version(&tool, &state, &view);
        assert_ne!(v_moved, v_sel);
        let out = retained(&tool, &state, &view);
        assert!(out.lines.iter().all(|l| l.a[2] > 300.0), "{:?}", out.lines.first());

        tool.hide_mask = true;
        let hidden = version(&tool, &state, &view);
        assert_ne!(hidden, v_moved);
        assert!(retained(&tool, &state, &view).is_empty());
        tool.hide_mask = false;
        assert_eq!(version(&tool, &state, &view), v_moved);
        state.doc.clear_face_selection();
        assert_eq!(version(&tool, &state, &view), hidden);
        assert!(retained(&tool, &state, &view).is_empty());

        state.doc.select_faces(&all[2..4], SelectOp::Replace);
        let first = version(&TextureTool::new(), &state, &view);
        state.doc.select_faces(&all[..1], SelectOp::Replace);
        let second = version(&TextureTool::new(), &state, &view);
        assert_ne!(first, second);
        tool.deactivate(&mut state);
        tool.activate(&mut state);
        state.doc.select_faces(&all[4..], SelectOp::Replace);
        let third = version(&tool, &state, &view);
        assert!(third != first && third != second);
    }

    #[test]
    fn mask_is_built_once_per_selection_or_geometry_change() {
        let mut state = hp_app::testing::test_state();
        let all = state.doc.all_faces_of(&[ObjRef::Solid(2)]);
        state.doc.select_faces(&all, SelectOp::Replace);
        let tool = TextureTool::new();
        let (view, top) = views();
        let mut seen: [Option<u64>; 2] = [None; 2];
        let mut fills = 0;
        let mut draw = |tool: &TextureTool, state: &AppState| {
            for (i, v) in [&view, &top].into_iter().enumerate() {
                let version = tool.retained_overlay_version(state, v);
                if seen[i] != version {
                    seen[i] = version;
                    let _ = retained(tool, state, v);
                    fills += 1;
                }
            }
        };
        for _ in 0..5 {
            draw(&tool, &state);
        }
        assert_eq!(tool.mask.builds(), 2, "one build per view kind");
        let edit = FaceEdit { u_shift: Some(7.0), ..FaceEdit::default() };
        state.doc.edit_faces(&all, &edit).unwrap();
        draw(&tool, &state);
        assert_eq!(tool.mask.builds(), 2, "texture edits keep the geometry");
        state.doc.select_faces(&all[..2], SelectOp::Replace);
        draw(&tool, &state);
        assert_eq!(tool.mask.builds(), 4);
        assert_eq!(fills, 4, "the viewports refill only on change");
    }

    #[test]
    fn right_drag_paints_every_face_swept_in_one_undo_step() {
        let mut state = hp_app::testing::test_state();
        state.current_material = "TOOLS/TOOLSSKYBOX".to_owned();
        let mut cam = hp_app::view::Camera3d { pos: DVec3::new(0.0, 0.0, 1000.0), ..Default::default() };
        cam.look_at(DVec3::new(0.0, 1.0, 0.0));
        cam.pitch_deg = -89.0;
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let view = ViewInfo {
            index: 0,
            kind: hp_app::ViewKind::Perspective,
            rect,
            cam3d: cam,
            cam2d: hp_app::view::Camera2d::default(),
            pixels_per_point: 1.0,
            grid: 16.0,
        };
        let start = rect.center();
        let floor = pick_face(&state, &view, start);
        assert_eq!(floor, Some(FaceRef::new(2, 0)));
        let target = (1..120)
            .map(|i| start + egui::vec2(0.0, -2.5 * i as f32))
            .find(|p| pick_face(&state, &view, *p).is_some_and(|f| f.solid == 3))
            .expect("the wall top is visible");
        let wall = pick_face(&state, &view, target).unwrap();
        let material = |state: &AppState, f: FaceRef| state.doc.face_side(f).unwrap().material.clone();
        let before = (material(&state, FaceRef::new(2, 0)), material(&state, wall));
        let ctx = egui::Context::default();
        let mut tool = TextureTool::new();
        let mut time = 0.0;
        let mut frame = |state: &mut AppState, tool: &mut TextureTool, pos: egui::Pos2, events: Vec<egui::Event>| {
            time += 1.0 / 60.0;
            let mut all = vec![egui::Event::PointerMoved(pos)];
            all.extend(events);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0))),
                time: Some(time),
                events: all,
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| {
                let response = ui.interact(rect, egui::Id::unique("tex_paint_view"), egui::Sense::click_and_drag());
                let input = ViewInput {
                    view: &view,
                    response: &response,
                    pointer: Some(pos),
                    modifiers: egui::Modifiers::NONE,
                    navigating: false,
                };
                tool.view_input(state, &input);
            });
        };
        let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut state, &mut tool, start, vec![]);
        frame(&mut state, &mut tool, start, vec![button(start, true)]);
        let steps = 12;
        for i in 1..=steps {
            let p = start + (target - start) * (i as f32 / steps as f32);
            frame(&mut state, &mut tool, p, vec![]);
        }
        frame(&mut state, &mut tool, target, vec![button(target, false)]);
        frame(&mut state, &mut tool, target, vec![]);
        assert_eq!(material(&state, FaceRef::new(2, 0)), "TOOLS/TOOLSSKYBOX");
        assert_eq!(material(&state, wall), "TOOLS/TOOLSSKYBOX");
        assert!(state.doc.selection().faces.is_empty(), "painting does not select");
        assert!(state.doc.undo());
        assert_eq!((material(&state, FaceRef::new(2, 0)), material(&state, wall)), before, "one undo step");
        frame(&mut state, &mut tool, start, vec![button(start, true)]);
        frame(&mut state, &mut tool, start, vec![button(start, false)]);
        frame(&mut state, &mut tool, start, vec![]);
        assert_eq!(material(&state, FaceRef::new(2, 0)), "TOOLS/TOOLSSKYBOX", "a right click still applies");
        assert_eq!(material(&state, wall), before.1);
    }

    #[test]
    fn picking_in_3d() {
        let state = hp_app::testing::test_state();
        let mut cam = hp_app::view::Camera3d { pos: DVec3::new(0.0, 0.0, 300.0), ..Default::default() };
        cam.look_at(DVec3::new(0.0, 1.0, 0.0));
        cam.pitch_deg = -89.0;
        let view = ViewInfo {
            index: 0,
            kind: hp_app::ViewKind::Perspective,
            rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            cam3d: cam,
            cam2d: hp_app::view::Camera2d::default(),
            pixels_per_point: 1.0,
            grid: 16.0,
        };
        let f = pick_face(&state, &view, view.rect.center());
        assert_eq!(f, Some(FaceRef::new(2, 0)));
        let top = ViewInfo { kind: hp_app::ViewKind::Top, ..view };
        assert_eq!(pick_face(&state, &top, top.rect.center()), None);
    }

    #[test]
    fn hover_survives_other_views() {
        let mut state = hp_app::testing::test_state();
        let mut cam = hp_app::view::Camera3d { pos: DVec3::new(0.0, 0.0, 300.0), ..Default::default() };
        cam.look_at(DVec3::new(0.0, 1.0, 0.0));
        cam.pitch_deg = -89.0;
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let view3d = ViewInfo {
            index: 0,
            kind: hp_app::ViewKind::Perspective,
            rect,
            cam3d: cam,
            cam2d: hp_app::view::Camera2d::default(),
            pixels_per_point: 1.0,
            grid: 16.0,
        };
        let top = ViewInfo { index: 1, kind: hp_app::ViewKind::Top, ..view3d };
        let mut tool = TextureTool::new();
        hp_app::testing::run_ui(&mut state, |ui, s| {
            let response = ui.allocate_rect(rect, egui::Sense::click());
            let input = ViewInput {
                view: &view3d,
                response: &response,
                pointer: Some(rect.center()),
                modifiers: egui::Modifiers::NONE,
                navigating: false,
            };
            assert_eq!(tool.view_input(s, &input), ToolFlow::Ignored);
            let input2 = ViewInput { view: &top, response: &response, pointer: None, ..input };
            tool.view_input(s, &input2);
        });
        assert_eq!(tool.hovered_face(), Some(FaceRef::new(2, 0)));
        let mut out = Overlay::default();
        tool.overlay(&state, &view3d, &mut out);
        assert_eq!(out.lines_on_top.len(), 4, "hover outline");
        hp_app::testing::run_ui(&mut state, |ui, s| {
            let response = ui.allocate_rect(rect, egui::Sense::click());
            let input = ViewInput {
                view: &view3d,
                response: &response,
                pointer: None,
                modifiers: egui::Modifiers::NONE,
                navigating: false,
            };
            tool.view_input(s, &input);
        });
        assert_eq!(tool.hovered_face(), None);
    }

    pub(crate) fn grid_map(n: i64) -> String {
        use std::fmt::Write as _;
        let mut s = String::from("world\n{\n\"id\" \"1\"\n\"classname\" \"worldspawn\"\n");
        let mut id = 2;
        let side = |s: &mut String, id: &mut i64, p: String| {
            let _ = write!(
                s,
                "side\n{{\n\"id\" \"{id}\"\n\"plane\" \"{p}\"\n\"material\" \"BRICK/BRICKWALL001A\"\n\
                 \"uaxis\" \"[1 0 0 0] 0.25\"\n\"vaxis\" \"[0 -1 0 0] 0.25\"\n\"rotation\" \"0\"\n\
                 \"lightmapscale\" \"16\"\n\"smoothing_groups\" \"0\"\n}}\n"
            );
            *id += 1;
        };
        for i in 0..n {
            for j in 0..n {
                let (x0, y0, z0) = (i * 96 - n * 48, j * 96 - n * 48, 0);
                let (x1, y1, z1) = (x0 + 64, y0 + 64, 64 * (1 + (i * 7 + j * 3) % 3));
                let _ = write!(s, "solid\n{{\n\"id\" \"{id}\"\n");
                id += 1;
                side(&mut s, &mut id, format!("({x0} {y1} {z1}) ({x1} {y1} {z1}) ({x1} {y0} {z1})"));
                side(&mut s, &mut id, format!("({x0} {y0} {z0}) ({x1} {y0} {z0}) ({x1} {y1} {z0})"));
                side(&mut s, &mut id, format!("({x0} {y1} {z1}) ({x0} {y0} {z1}) ({x0} {y0} {z0})"));
                side(&mut s, &mut id, format!("({x1} {y1} {z0}) ({x1} {y0} {z0}) ({x1} {y0} {z1})"));
                side(&mut s, &mut id, format!("({x1} {y1} {z1}) ({x0} {y1} {z1}) ({x0} {y1} {z0})"));
                side(&mut s, &mut id, format!("({x1} {y0} {z0}) ({x0} {y0} {z0}) ({x0} {y0} {z1})"));
                s.push_str("}\n");
            }
        }
        s.push_str("}\n");
        s
    }

    #[test]
    #[ignore]
    fn mask_timing_with_300k_faces() {
        let mut state = hp_app::testing::test_state();
        state.doc = hp_editor::Document::from_map(hp_vmf::parse(&grid_map(224)).unwrap());
        let objs = state.doc.scene().solids().keys().map(|id| ObjRef::Solid(*id)).collect::<Vec<_>>();
        let all = state.doc.all_faces_of(&objs);
        let t = std::time::Instant::now();
        state.doc.select_faces(&all, SelectOp::Replace);
        eprintln!("select {} faces: {:?}", all.len(), t.elapsed());
        let mut tool = TextureTool::new();
        let (mut view, top) = views();
        view.cam3d.pos = glam::DVec3::new(-12000.0, -12000.0, 3000.0);
        view.cam3d.look_at(glam::DVec3::ZERO);
        let front = ViewInfo { kind: hp_app::ViewKind::Front, ..top };
        let side = ViewInfo { kind: hp_app::ViewKind::Side, ..top };
        let zoomed_out =
            |v: ViewInfo| ViewInfo { cam2d: hp_app::view::Camera2d { center: glam::DVec2::ZERO, zoom: 0.02 }, ..v };
        let views = [view, zoomed_out(top), zoomed_out(front), zoomed_out(side)];
        let mut out = Overlay::default();
        for round in 0..3 {
            for v in &views {
                out.clear();
                let t = std::time::Instant::now();
                tool.retained_overlay(&state, v, &mut out);
                eprintln!(
                    "round {round} {:?}: {:?} ({} tris, {} lines, {} on top)",
                    v.kind,
                    t.elapsed(),
                    out.triangles.len(),
                    out.lines.len(),
                    out.lines_on_top.len()
                );
            }
        }
        let t = std::time::Instant::now();
        hp_app::testing::run_ui(&mut state, |ui, s| hp_app::Tool::options_ui(&mut tool, ui, s));
        eprintln!("panel (3 frames, summary once): {:?}", t.elapsed());
        let t = std::time::Instant::now();
        hp_app::testing::run_ui(&mut state, |ui, s| hp_app::Tool::options_ui(&mut tool, ui, s));
        eprintln!("panel (3 frames, cached): {:?}", t.elapsed());
    }
}

#[cfg(test)]
mod highlight_tests {
    #[test]
    fn the_face_highlight_follows_the_selection_highlight_setting() {
        let mut state = hp_app::testing::test_state();
        state.settings.view.selection_fill_3d = 0.0;
        assert_eq!(super::select_style(&state).fill[3], 0.0, "0 keeps only the outline");
        state.settings.view.selection_fill_3d = 1.0;
        assert!(super::select_style(&state).fill[3] > 0.5);
        assert_eq!(super::select_style(&state).line[3], 1.0, "the outline stays visible");
    }
}
