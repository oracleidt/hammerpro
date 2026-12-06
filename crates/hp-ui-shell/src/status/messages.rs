use egui::Ui;
use hp_app::extend::{StatusContext, StatusFit, StatusSegment, StatusSide, status_order};
use hp_app::i18n::TrTable;
use hp_app::{Action, AppState, Severity, t, tf};

pub(super) fn segments() -> Vec<Box<dyn StatusSegment>> {
    vec![Box::new(MessagesSegment::default())]
}

#[derive(Default)]
struct MessagesSegment {
    counted: Option<u64>,
    counts: (usize, usize),
}

pub fn problem_counts<'a>(lines: impl Iterator<Item = &'a hp_app::console::ConsoleLine>) -> (usize, usize) {
    lines.fold((0, 0), |(w, e), l| match l.severity {
        Severity::Warning => (w + 1, e),
        Severity::Error => (w, e + 1),
        _ => (w, e),
    })
}

impl StatusSegment for MessagesSegment {
    fn id(&self) -> &'static str {
        "messages"
    }

    fn side(&self) -> StatusSide {
        StatusSide::Right
    }

    fn order(&self) -> i32 {
        status_order::CONTENT + 20
    }

    fn fit(&mut self, _ui: &Ui, _state: &AppState) -> Option<StatusFit> {
        Some(StatusFit::fixed(84.0))
    }

    fn ui(&mut self, ui: &mut Ui, state: &mut AppState, _cx: &mut StatusContext) {
        if self.counted != Some(state.console.revision) {
            self.counted = Some(state.console.revision);
            self.counts = problem_counts(state.console.lines());
        }
        let (warnings, errors) = self.counts;
        let open = state.settings.ui.show_console;
        ui.spacing_mut().item_spacing.x = 6.0;
        let warn = if warnings > 0 { hp_app::theme::warning() } else { ui.visuals().weak_text_color() };
        let err = if errors > 0 { hp_app::theme::error() } else { ui.visuals().weak_text_color() };
        let mut job = egui::text::LayoutJob::default();
        let font = egui::TextStyle::Small.resolve(ui.style());
        let fmt = |c| egui::TextFormat { font_id: font.clone(), color: c, ..Default::default() };
        job.append(&format!("{} {warnings}", Severity::Warning.icon()), 0.0, fmt(warn));
        job.append(&format!("{} {errors}", Severity::Error.icon()), 8.0, fmt(err));
        let r = ui.add(egui::Button::selectable(open, job).frame_when_inactive(false));
        let tip = if open { t!("shell.messages.close") } else { t!("shell.messages.open") };
        if r.on_hover_text(format!("{tip}\n{}", tf!("shell.messages.counts", warnings, errors))).clicked() {
            state.request(Action::ShowConsole);
        }
    }
}

pub(crate) const TR: TrTable = &[
    ("shell.messages.open", "Open the console", "Ouvrir la console"),
    ("shell.messages.close", "Close the console", "Fermer la console"),
    ("shell.messages.counts", "{0} warnings, {1} errors", "{0} avertissements, {1} erreurs"),
];

#[cfg(test)]
mod tests {
    #[test]
    fn warnings_and_errors_are_counted_apart() {
        let mut c = hp_app::console::Console::default();
        c.info("a");
        c.warn("b");
        c.warn("c");
        c.error("d");
        assert_eq!(super::problem_counts(c.lines()), (2, 1));
    }
}
