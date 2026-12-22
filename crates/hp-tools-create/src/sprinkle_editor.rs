use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use egui::{RichText, vec2};
use hp_app::dnd::DragPayload;
use hp_app::state::{AppState, ThumbState};
use hp_app::{Severity, t, tf, theme};

use crate::sprinkle::{sprinkle_sources, user_sprinkle_dir};
use crate::sprinkle_def::{
    DraftIssue, ScanCache, SprinkleDraft, SprinkleEntry, SprinkleLibrary, SprinkleType, delete_type, is_own,
    save_draft, scan,
};

const LIST_WIDTH: f32 = 190.0;
const THUMB: f32 = 44.0;

#[derive(Default)]
pub struct SprinkleEditor {
    was_open: bool,
    library: SprinkleLibrary,
    scanning: Option<Receiver<SprinkleLibrary>>,
    select: Option<String>,
    origin: Option<Arc<SprinkleType>>,
    draft: Option<SprinkleDraft>,
    confirm_delete: bool,
}

impl SprinkleEditor {
    fn refresh(&mut self, ctx: &egui::Context, state: &AppState) {
        let sources = sprinkle_sources(state);
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new().name("hp-sprinkle-types".to_owned()).spawn(move || {
            let _ = tx.send(scan(&sources, &mut ScanCache::default()));
            ctx.request_repaint();
        });
        match spawned {
            Ok(_) => self.scanning = Some(rx),
            Err(e) => log::warn!("cannot read sprinkle definitions: {e}"),
        }
    }

    fn poll(&mut self) {
        let Some(rx) = &self.scanning else { return };
        match rx.try_recv() {
            Ok(lib) => {
                self.scanning = None;
                self.library = lib;
                if let Some(name) = self.select.take() {
                    self.open_type(&name);
                }
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.scanning = None,
        }
    }

    fn open_type(&mut self, name: &str) {
        self.confirm_delete = false;
        if let Some(t) = self.library.find(name) {
            self.draft = Some(SprinkleDraft::of(t));
            self.origin = Some(Arc::clone(t));
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, state: &mut AppState) {
        if !state.runtime.placement.sprinkle_editor {
            self.was_open = false;
            return;
        }
        if !std::mem::replace(&mut self.was_open, true) {
            self.select = Some(state.settings.placement.sprinkle.kind.clone());
            self.refresh(ctx, state);
        }
        self.poll();
        let mut open = true;
        hp_app::chrome::Window::new(t!("sprinkle.editor.title"))
            .id(egui::Id::unique("hp_sprinkle_editor"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(vec2(680.0, 480.0))
            .min_size(vec2(520.0, 320.0))
            .show(ctx, |ui| self.ui(ui, state));
        if !open {
            state.runtime.placement.sprinkle_editor = false;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        let size = ui.available_size();
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.allocate_ui_with_layout(
                vec2(LIST_WIDTH, size.y),
                egui::Layout::top_down_justified(egui::Align::Min),
                |ui| {
                    ui.set_min_height(size.y);
                    self.types_ui(ui);
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), size.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_height(size.y);
                    self.form_ui(ui, state);
                },
            );
        });
    }

    fn types_ui(&mut self, ui: &mut egui::Ui) {
        if ui.button(format!("➕ {}", t!("sprinkle.editor.new"))).clicked() {
            let taken = |n: &str| self.library.find(n).is_some();
            let stem = t!("sprinkle.editor.new_name");
            let name = std::iter::once(stem.to_owned())
                .chain((2..1000).map(|k| format!("{stem} {k}")))
                .find(|n| !taken(n))
                .unwrap_or_default();
            self.draft = Some(SprinkleDraft { name, ..SprinkleDraft::default() });
            self.origin = None;
            self.confirm_delete = false;
        }
        ui.separator();
        let mut chosen = None;
        egui::ScrollArea::vertical().id_salt("hp_sprinkle_types").auto_shrink([false, false]).show(ui, |ui| {
            if self.scanning.is_some() && self.library.types.is_empty() {
                ui.weak(t!("sprinkle.loading"));
            }
            for k in &self.library.types {
                let on = self.origin.as_ref().is_some_and(|o| o.name == k.name);
                let r = ui.add(egui::Button::selectable(on, k.name.as_str()).truncate());
                if r.on_hover_text(k.source.label()).clicked() {
                    chosen = Some(k.name.clone());
                }
            }
        });
        if let Some(name) = chosen {
            self.open_type(&name);
        }
    }

    fn form_ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        let Some(mut draft) = self.draft.take() else {
            ui.weak(t!("sprinkle.editor.none"));
            return;
        };
        let user = user_sprinkle_dir(state);
        let own = self.origin.as_ref().is_some_and(|t| is_own(t, &user));
        egui::Grid::new("hp_sprinkle_form").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(t!("sprinkle.editor.name"));
            ui.add(egui::TextEdit::singleline(&mut draft.name).desired_width(260.0));
            ui.end_row();
            ui.label(t!("sprinkle.editor.class"));
            let mut class = draft.class().to_owned();
            if ui.add(egui::TextEdit::singleline(&mut class).desired_width(260.0)).changed() {
                draft.set_class(&class);
            }
            ui.end_row();
            ui.label(t!("sprinkle.editor.grid")).on_hover_text(t!("sprinkle.editor.grid_tip"));
            ui.horizontal(|ui| {
                for v in &mut draft.grid {
                    ui.add(egui::DragValue::new(v).range(1.0..=16384.0).speed(1.0))
                        .on_hover_text(t!("sprinkle.editor.grid_tip"));
                }
            });
            ui.end_row();
        });
        ui.add_space(4.0);
        ui.label(RichText::new(t!("sprinkle.editor.models")).strong());
        ui.horizontal_wrapped(|ui| {
            let props = selected_models(state);
            if ui
                .add_enabled(!props.is_empty(), egui::Button::new(t!("sprinkle.editor.from_selection")))
                .on_hover_text(t!("sprinkle.editor.from_selection_tip"))
                .clicked()
            {
                for (model, skin) in &props {
                    draft.add_model(model, *skin);
                }
            }
            let current = state.current_model.clone();
            if ui
                .add_enabled(current.is_some(), egui::Button::new(t!("sprinkle.editor.from_browser")))
                .on_hover_text(t!("sprinkle.editor.from_browser_tip"))
                .on_disabled_hover_text(t!("sprinkle.editor.from_browser_tip"))
                .clicked()
                && let Some(model) = &current
            {
                draft.add_model(model, state.current_model_skin);
            }
            if ui.button(t!("sprinkle.editor.add_blank")).clicked() {
                draft.entries.push(SprinkleEntry { weight: 1.0, keyvalues: Vec::new() });
            }
        });
        let height = (ui.available_height() - 74.0).max(90.0);
        let list = egui::Frame::new()
            .fill(ui.visuals().extreme_bg_color)
            .corner_radius(egui::CornerRadius::same(4))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("hp_sprinkle_entries")
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| entries_ui(ui, state, &mut draft));
            })
            .response;
        if let Some(payload) = list.dnd_release_payload::<DragPayload>()
            && let DragPayload::Model { path, skin } = payload.as_ref()
        {
            draft.add_model(path, *skin);
        }
        ui.add_space(4.0);
        if let Some(t) = self.origin.as_ref().filter(|_| !own) {
            ui.add(
                egui::Label::new(RichText::new(tf!("sprinkle.editor.copy", t.source.label())).small().weak())
                    .truncate(),
            )
            .on_hover_text(t.source.label());
        }
        let issue = draft.issue();
        let mut keep = true;
        ui.horizontal(|ui| {
            let changed = self.origin.as_ref().is_none_or(|t| SprinkleDraft::of(t) != draft);
            if ui.add_enabled(issue.is_none() && changed, egui::Button::new(t!("sprinkle.editor.save"))).clicked() {
                match save_draft(&draft, self.origin.as_deref(), &user) {
                    Ok(_) => {
                        state.notify(Severity::Success, tf!("sprinkle.editor.saved", draft.name));
                        state.settings.placement.sprinkle.kind.clone_from(&draft.name);
                        state.settings_dirty = true;
                        state.runtime.placement.sprinkle_refresh = true;
                        self.select = Some(draft.name.clone());
                        self.refresh(ui.ctx(), state);
                    }
                    Err(e) => state.notify(Severity::Error, tf!("sprinkle.editor.failed", e)),
                }
            }
            if own {
                let text = if self.confirm_delete {
                    RichText::new(t!("sprinkle.editor.delete_confirm")).color(theme::error())
                } else {
                    RichText::new(t!("sprinkle.editor.delete"))
                };
                if ui.button(text).clicked()
                    && std::mem::replace(&mut self.confirm_delete, true)
                    && let Some(t) = self.origin.take()
                {
                    self.confirm_delete = false;
                    match delete_type(&t, &user) {
                        Ok(()) => {
                            keep = false;
                            state.runtime.placement.sprinkle_refresh = true;
                            self.refresh(ui.ctx(), state);
                        }
                        Err(e) => {
                            self.origin = Some(t);
                            state.notify(Severity::Error, tf!("sprinkle.editor.failed", e));
                        }
                    }
                }
            }
            let hint = match issue {
                Some(DraftIssue::Name) => t!("sprinkle.editor.issue_name"),
                Some(DraftIssue::Class) => t!("sprinkle.editor.issue_class"),
                Some(DraftIssue::Entries) => t!("sprinkle.editor.issue_entries"),
                None => "",
            };
            ui.label(RichText::new(hint).small().color(theme::warning()));
        });
        if keep {
            self.draft = Some(draft);
        }
    }
}

fn selected_models(state: &AppState) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for id in state.doc.selected_entity_ids() {
        let Some(node) = state.doc.scene().entity(id) else { continue };
        let Some(model) = node.entity.get("model").map(str::trim).filter(|m| m.to_ascii_lowercase().ends_with(".mdl"))
        else {
            continue;
        };
        let skin = node.entity.get("skin").and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        if !out.iter().any(|(m, s)| m.eq_ignore_ascii_case(model) && *s == skin) {
            out.push((model.to_owned(), skin));
        }
    }
    out
}

fn keys_ui(ui: &mut egui::Ui, keys: &mut Vec<(String, String)>, hidden: &[&str]) {
    let mut remove = None;
    for (i, (k, v)) in keys.iter_mut().enumerate() {
        if hidden.iter().any(|h| k.eq_ignore_ascii_case(h)) {
            continue;
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(k).hint_text(t!("sprinkle.editor.key")).desired_width(110.0));
            let width = (ui.available_width() - 30.0).clamp(60.0, 280.0);
            ui.add(egui::TextEdit::singleline(v).hint_text(t!("sprinkle.editor.value")).desired_width(width));
            if ui.small_button("✖").on_hover_text(t!("sprinkle.editor.remove")).clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        keys.remove(i);
    }
    if ui.small_button(t!("sprinkle.editor.add_key")).clicked() {
        keys.push((String::new(), String::new()));
    }
}

fn entries_ui(ui: &mut egui::Ui, state: &mut AppState, draft: &mut SprinkleDraft) {
    if draft.entries.is_empty() {
        ui.weak(t!("sprinkle.editor.empty"));
    }
    let total: f64 = draft.entries.iter().map(|e| e.weight.max(0.0)).sum();
    let mut remove = None;
    for (i, e) in draft.entries.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                let model = e.keyvalues.iter().position(|(k, _)| k.eq_ignore_ascii_case("model"));
                let (rect, resp) = ui.allocate_exact_size(vec2(THUMB, THUMB), egui::Sense::hover());
                ui.painter().rect_filled(rect, 4.0, ui.visuals().faint_bg_color);
                let path = model.map(|m| e.keyvalues[m].1.clone()).unwrap_or_default();
                if path.to_ascii_lowercase().ends_with(".mdl")
                    && let ThumbState::Ready { texture, .. } = state.assets.model_thumbnail(ui.ctx(), &path)
                {
                    let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
                    ui.painter().image(texture, rect.shrink(2.0), uv, egui::Color32::WHITE);
                }
                resp.on_hover_text(path);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 160.0).max(80.0);
                        let mut text = model.map(|m| e.keyvalues[m].1.clone()).unwrap_or_default();
                        let hint = "models/props/rock.mdl";
                        if ui.add(egui::TextEdit::singleline(&mut text).hint_text(hint).desired_width(width)).changed()
                        {
                            match model {
                                Some(m) => e.keyvalues[m].1 = text,
                                None => e.keyvalues.insert(0, ("model".to_owned(), text)),
                            }
                        }
                        ui.add(egui::DragValue::new(&mut e.weight).range(0.0..=1000.0).speed(0.1))
                            .on_hover_text(t!("sprinkle.editor.weight_tip"));
                        let share = if total > 0.0 { e.weight.max(0.0) / total * 100.0 } else { 0.0 };
                        ui.label(RichText::new(format!("{share:.0} %")).weak());
                        if ui.small_button("✖").on_hover_text(t!("sprinkle.editor.remove")).clicked() {
                            remove = Some(i);
                        }
                    });
                    let others = e.keyvalues.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("model")).count();
                    let title = RichText::new(format!("{} ({others})", t!("sprinkle.editor.keys"))).small();
                    egui::CollapsingHeader::new(title).id_salt("keys").show(ui, |ui| {
                        keys_ui(ui, &mut e.keyvalues, &["model"]);
                    });
                });
            });
        });
        ui.separator();
    }
    if let Some(i) = remove {
        draft.entries.remove(i);
    }
    let shared = draft.base.iter().filter(|(k, _)| !k.eq_ignore_ascii_case("classname")).count();
    let title = format!("{} ({shared})", t!("sprinkle.editor.shared_keys"));
    egui::CollapsingHeader::new(title).id_salt("hp_sprinkle_shared").show(ui, |ui| {
        keys_ui(ui, &mut draft.base, &["classname"]);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_editor_draws_a_draft() {
        hp_app::i18n::register(crate::SPRINKLE_TR);
        let mut state = hp_app::testing::test_state();
        let mut editor = SprinkleEditor::default();
        let mut draft = SprinkleDraft { name: "Rocks".to_owned(), ..SprinkleDraft::default() };
        draft.add_model("models/rock.mdl", 1);
        draft.add_model("models/rock.mdl", 1);
        assert_eq!(draft.entries.len(), 1, "the same model is added once");
        editor.draft = Some(draft.clone());
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| editor.ui(ui, &mut state));
        }
        assert_eq!(editor.draft, Some(draft));
    }
}
