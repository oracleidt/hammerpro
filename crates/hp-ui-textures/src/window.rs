use egui::{RichText, vec2};
use hp_app::{AppState, t, theme};

use crate::browser::{TextureBrowser, apply_to_selection, mark_material};

const FOLDERS_WIDTH: f32 = 170.0;
const FOOTER_HEIGHT: f32 = 34.0;

#[derive(Default)]
pub struct TextureWindow {
    browser: Option<TextureBrowser>,
    folders: (Option<(usize, usize)>, Vec<(String, usize)>),
    was_open: bool,
    escape: crate::util::DialogEscape,
}

fn top_folders(names: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut out: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for n in names {
        if let Some((top, _)) = n.split_once('/') {
            *out.entry(top.to_owned()).or_default() += 1;
        }
    }
    out.into_iter().collect()
}

impl TextureWindow {
    pub fn browser(&mut self) -> &mut TextureBrowser {
        self.browser.get_or_insert_with(|| TextureBrowser::with_salt("window"))
    }

    pub fn show(&mut self, ctx: &egui::Context, state: &mut AppState) {
        if !state.ui.show_texture_window {
            self.was_open = false;
            return;
        }
        let opening = !std::mem::replace(&mut self.was_open, true);
        if opening {
            state.ui.focus_texture_search = true;
        }
        let mut open = true;
        let mut close = false;
        self.escape.begin(ctx);
        let room = ctx.content_rect().size();
        let size = vec2((room.x * 0.7).clamp(560.0, 1200.0), (room.y * 0.75).clamp(380.0, 860.0));
        let response = hp_app::chrome::Window::new(t!("tex.window.title"))
            .id(egui::Id::unique("hp_texture_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(size)
            .min_size(vec2(480.0, 320.0))
            .show(ctx, |ui| close = self.ui(ui, state));
        let escape = self.escape.update(ctx, response.as_ref().map(|r| &r.response));
        if !open || close || escape {
            state.ui.show_texture_window = false;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, state: &mut AppState) -> bool {
        self.browser();
        let list = state.assets.materials();
        let key = (std::sync::Arc::as_ptr(&list) as usize, list.len());
        if self.folders.0 != Some(key) {
            self.folders = (Some(key), top_folders(list.iter().map(|e| e.name.clone())));
        }
        let Some(browser) = self.browser.as_mut() else { return false };
        let mut close = false;
        browser.refresh(ui, state);
        browser.window_search(ui, state);
        ui.separator();
        let height = (ui.available_height() - FOOTER_HEIGHT).max(120.0);
        let width = ui.available_width();
        ui.allocate_ui_with_layout(vec2(width, height), egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.allocate_ui_with_layout(
                vec2(FOLDERS_WIDTH, height),
                egui::Layout::top_down_justified(egui::Align::Min),
                |ui| {
                    ui.set_min_height(height);
                    folder_list(ui, browser, &self.folders.1);
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_height(height);
                    browser.window_grid(ui, state);
                },
            );
        });
        ui.separator();
        ui.horizontal(|ui| {
            let name = state.current_material.clone();
            browser.size_slider(ui, state);
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t!("common.close")).clicked() {
                    close = true;
                }
                let named = !name.is_empty();
                if ui
                    .add_enabled(named, egui::Button::new(t!("tex.browser.replace")))
                    .on_hover_text(t!("tex.browser.replace_tip"))
                    .clicked()
                {
                    crate::shared::post_replace(
                        ui.ctx(),
                        crate::shared::ReplacePrefill { find: name.clone(), replace: String::new() },
                    );
                    state.ui.show_replace_textures = true;
                }
                if ui
                    .add_enabled(named, egui::Button::new(t!("tex.browser.mark")))
                    .on_hover_text(t!("tex.browser.mark_tip"))
                    .clicked()
                {
                    mark_material(state, &name);
                }
                let selected = !state.doc.selection().is_empty();
                if ui
                    .add_enabled(named && selected, egui::Button::new(t!("tex.browser.apply")))
                    .on_hover_text(t!("tex.browser.apply_tip"))
                    .on_disabled_hover_text(t!("tex.browser.nothing_selected"))
                    .clicked()
                {
                    apply_to_selection(state, &name);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let size = state
                        .assets
                        .material_info(&name)
                        .filter(|i| i.width > 0 && i.height > 0)
                        .map_or(String::new(), |i| format!("  {} × {}", i.width, i.height));
                    ui.add(egui::Label::new(RichText::new(format!("{name}{size}")).strong()).truncate())
                        .on_hover_text(t!("tex.window.double_click"));
                });
            });
        });
        close || browser.take_applied()
    }
}

fn folder_list(ui: &mut egui::Ui, browser: &mut TextureBrowser, folders: &[(String, usize)]) {
    ui.label(RichText::new(t!("tex.window.folders")).strong());
    let search = browser.search().trim().to_ascii_lowercase();
    let mut chosen: Option<String> = None;
    let row = ui.spacing().interact_size.y;
    egui::ScrollArea::vertical().id_salt("hp_tex_window_folders").auto_shrink([false, false]).show_rows(
        ui,
        row,
        folders.len() + 1,
        |ui, range| {
            for k in range {
                let (text, count, value) = match k.checked_sub(1).and_then(|i| folders.get(i)) {
                    Some((name, n)) => (name.as_str(), Some(*n), format!("{name}/")),
                    None => (t!("common.all"), None, String::new()),
                };
                let on = search == value;
                let label = RichText::new(match count {
                    Some(n) => format!("{text}  {n}"),
                    None => text.to_owned(),
                });
                let label = if on { label.color(theme::accent()) } else { label };
                if ui.add(egui::Button::selectable(on, label).truncate()).clicked() {
                    chosen = Some(value);
                }
            }
        },
    );
    if let Some(value) = chosen {
        browser.set_search(&value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_counted_once_per_top_folder() {
        let names = ["brick/a", "brick/sub/b", "tools/toolsnodraw", "loose"];
        assert_eq!(
            top_folders(names.iter().map(|n| (*n).to_owned())),
            vec![("brick".to_owned(), 2), ("tools".to_owned(), 1)]
        );
    }

    #[test]
    fn the_window_opens_and_fits() {
        crate::register_translations();
        let mut state = hp_app::testing::test_state();
        state.ui.show_texture_window = true;
        let ctx = egui::Context::default();
        let mut window = TextureWindow::default();
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 800.0))),
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| window.show(ui.ctx(), &mut state));
        }
        assert!(state.ui.show_texture_window, "it stays open until closed");
    }
}
