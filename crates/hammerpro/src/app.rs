use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::Receiver;
use hp_app::settings::Settings;
use hp_app::sidecar::Sidecar;
use hp_app::state::{AppState, AssetStatus, Gfx, RightTab};
use hp_app::{Action, Severity, Tool, ToolFlow, ToolId, ViewInput, t, tf};

use crate::Cli;
use crate::autosave::{self, Autosaver};
use crate::crash::{self, PendingCrash};
use crate::files::{self, PendingOp};
use crate::keyboard::{AppCapture, KeyRouter};
use crate::perf::Phase;
use crate::script::{self, Command, ScriptPos, Step};
use crate::tabs::{OpenTarget, TabAction, TabId, Tabs};

struct NullTool(ToolId);

impl Tool for NullTool {
    fn id(&self) -> ToolId {
        self.0
    }
    fn view_input(&mut self, _state: &mut AppState, _input: &ViewInput<'_>) -> ToolFlow {
        ToolFlow::Ignored
    }
}

struct ScreenshotJob {
    path: PathBuf,
    frames: u64,
    requested: bool,
    done: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Clone, Debug)]
pub(crate) struct RecoverPrompt {
    pub autosave: PathBuf,
    pub original: PathBuf,
}

const OPTIONS_ROW_HEIGHT: f32 = 30.0;
const DOCK_SELECTION: &str = "selection";
const DOCK_TABS: &str = "tabs";

const OPTIONS_FIRST_ROW: f32 = 24.0;
const MAX_DROPPED_MAPS: usize = 16;
const IDLE_GAP: f32 = 0.1;

pub struct HammerProApp {
    pub(crate) collaboration: crate::collaboration::Controller,
    pub(crate) state: AppState,
    pub(crate) tools: Vec<Box<dyn Tool>>,
    tools_available: Vec<ToolId>,
    pub(crate) shell: hp_ui_shell::Shell,
    pub(crate) viewports: hp_ui_viewports::Viewports,
    pub(crate) textures: hp_ui_textures::TextureBrowser,
    pub(crate) texture_dialogs: hp_ui_textures::TextureDialogs,
    pub(crate) entity_panel: hp_ui_entities::EntityPanel,
    pub(crate) models: hp_ui_entities::ModelBrowser,
    pub(crate) entity_dialogs: hp_ui_entities::EntityDialogs,
    pub(crate) visgroups: hp_ui_mapping::VisgroupPanel,
    pub(crate) outliner: hp_ui_mapping::Outliner,
    pub(crate) compile: hp_ui_mapping::CompileDialog,
    pub(crate) map_dialogs: hp_ui_mapping::MapDialogs,
    log_rx: Receiver<(Severity, String)>,
    autosaver: Autosaver,
    saves: autosave::BackgroundSaves,
    discord: crate::discord::DiscordPresence,
    pub(crate) update: crate::update::UpdateController,
    pub(crate) pending: Option<PendingOp>,
    pub(crate) allow_close: bool,
    pub(crate) hollow_prompt: Option<crate::prompts::HollowPrompt>,
    pub(crate) nodraw_prompt: Option<crate::prompts::NodrawPrompt>,
    pub(crate) trim_prompt: Option<crate::prompts::TrimPrompt>,
    pub(crate) recover_prompt: Option<RecoverPrompt>,
    pub(crate) crash_prompt: Option<PendingCrash>,
    pub(crate) compile_exit_prompt: bool,
    pub(crate) particle_exit: crate::particle_exit::Controller,
    background: hp_ui_shell::background::BackgroundImage,
    settings_saved_at: Instant,
    screenshot: Option<ScreenshotJob>,
    last_frame: Instant,
    start: Instant,
    avg_frame_time: f32,
    frame_rate: crate::perf::FrameRate,
    worst_frame: f32,
    title: String,
    pub(crate) titles: TitleCache,
    native_frames_at_start: bool,
    startup_maximized: Option<bool>,
    pub(crate) central_size: egui::Vec2,
    pub(crate) clipboard: Option<arboard::Clipboard>,
    pub(crate) paste_event_text: Option<String>,
    pub(crate) pkg: crate::dispatch::Packages,
    pub(crate) not_implemented_seen: HashSet<Action>,
    sidecar_serial: u64,
    keys: KeyRouter,
    reported_assets: Option<AssetStatus>,
    reported_fgd_classes: usize,
    pub(crate) emergency_saved: bool,
    emergency_saves: Vec<(TabId, PathBuf)>,
    low_memory_at: Option<Instant>,
    crash_context_at: Option<Instant>,
    initial_open: Option<PathBuf>,
    first_frame: bool,
    script: Option<std::collections::VecDeque<Step>>,
    script_command: Option<Command>,
    script_idle: Option<(Instant, u64)>,
    script_input_frame: Option<u64>,
    pub(crate) persist_settings: bool,
    save_preferences: bool,
    pub(crate) opener: crate::opening::Opener,
    pub(crate) startup: crate::timing::StartupReport,
    pub(crate) open_report: Option<crate::timing::OpenReport>,
    pub(crate) last_sync: std::time::Duration,
    pub(crate) sync_count: u64,
    pub(crate) open_longest_frame: std::time::Duration,
    pub(crate) bench: Option<crate::opening::Bench>,
    pub(crate) tabs: Tabs,
    pub(crate) open_target: Option<OpenTarget>,
    pub(crate) open_queue: VecDeque<(PathBuf, files::OpenKind, OpenTarget)>,
    pub(crate) close_queue: VecDeque<TabId>,
    pub(crate) close_keep: Option<TabId>,
    pub(crate) exit_answered: HashMap<TabId, u64>,
    pub(crate) published_tabs: Option<(crate::tabs::PublishedTabs, Option<PathBuf>)>,
    pub(crate) tab_bar_action: Option<TabAction>,
    pub(crate) unsaved_asked: Option<(PendingOp, TabId)>,
    dropped_maps: Vec<PathBuf>,
    pub(crate) vram: crate::vram::VramMonitor,
    pub(crate) gpu: crate::gpu_recovery::GpuRecovery,
    automated: bool,
    perf: crate::perf::PerfMonitor,
    phases: crate::perf::PhaseClock,
    primitives: crate::primitive_stats::Monitor,
    perf_bench: crate::perf::BenchDriver,
}

pub(crate) fn register_all_translations() {
    hp_app::register_translations();
    hp_assets::register_translations();
    hp_ui_shell::register_translations();
    hp_ui_viewports::register_translations();
    hp_tools_select::register_translations();
    hp_tools_create::register_translations();
    hp_tools_mesh::register_translations();
    hp_tools_physics::register_translations();
    hp_ui_textures::register_translations();
    hp_ui_entities::register_translations();
    hp_ui_mapping::register_translations();
    hp_app::i18n::register(TR);
    hp_app::i18n::register(crate::tabs::TR);
    hp_app::i18n::register(crate::vram::TR);
    hp_app::i18n::register(crate::perf::TR);
    hp_app::i18n::register(crate::particle_exit::TR);
    hp_app::i18n::register(crate::collaboration::TR);
    hp_app::i18n::register(crate::collaboration::access::TR);
    crate::dispatch::register_translations();
}

fn make_tools() -> (Vec<Box<dyn Tool>>, Vec<ToolId>) {
    let mut available: Vec<Box<dyn Tool>> = Vec::new();
    available.extend(hp_tools_select::tools());
    available.extend(hp_tools_create::tools());
    available.extend(hp_tools_mesh::tools());
    available.extend(hp_tools_physics::tools());
    available.push(hp_ui_textures::texture_tool());
    crate::dispatch::package_tools(&mut available);
    let ids: Vec<ToolId> = ToolId::ALL.iter().copied().filter(|id| available.iter().any(|t| t.id() == *id)).collect();
    let tools = ToolId::ALL
        .iter()
        .map(|&id| match available.iter().position(|t| t.id() == id) {
            Some(i) => available.swap_remove(i),
            None => Box::new(NullTool(id)) as Box<dyn Tool>,
        })
        .collect();
    (tools, ids)
}

fn tool_panel(ui: &mut egui::Ui, tool: &mut dyn Tool, state: &mut AppState) -> egui::scroll_area::ScrollAreaOutput<()> {
    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
    egui::ScrollArea::both().id_salt("hp_tool_panel").auto_shrink([false, true]).show(ui, |ui| {
        ui.set_max_width(width);
        ui.spacing_mut().slider_width = (width * 0.45).clamp(48.0, 100.0);
        tool.options_ui(ui, state);
    })
}

fn leave_face_selection(state: &mut AppState, next: ToolId) {
    if state.tool == ToolId::Displacement && next != ToolId::Texture {
        state.doc.clear_face_selection();
    }
}

fn tool_index(id: ToolId) -> usize {
    ToolId::ALL.iter().position(|&t| t == id).unwrap_or(0)
}

pub(crate) fn dock_rank(tab: RightTab) -> u8 {
    match tab {
        RightTab::Tool => 0,
        RightTab::Textures => 1,
        RightTab::Visgroups => 2,
        RightTab::Entity => 3,
        RightTab::Package(id) if id == crate::dispatch::PREFABS_TAB => 4,
        RightTab::Models => 5,
        RightTab::Outliner => 6,
        RightTab::Package(_) => 7,
    }
}

fn panel_key(tab: RightTab) -> String {
    match tab {
        RightTab::Textures => "textures".to_owned(),
        RightTab::Entity => "entity".to_owned(),
        RightTab::Models => "models".to_owned(),
        RightTab::Visgroups => "visgroups".to_owned(),
        RightTab::Outliner => "outliner".to_owned(),
        RightTab::Tool => "tool".to_owned(),
        RightTab::Package(id) => format!("package/{id}"),
    }
}

pub(crate) fn open_folder(path: &std::path::Path) {
    hp_app::os::open_folder(path, true);
}

fn make_assets(settings: &Settings, automated: bool) -> Box<dyn hp_app::AssetsApi> {
    let mut assets = hp_assets::AssetManager::new(settings);
    if !automated {
        assets.set_thumbnail_cache(Some(Settings::cache_dir().join("thumbs")));
        assets.set_live_reload(true);
    }
    Box::new(assets)
}

pub(crate) fn install_pipeline_cache(rs: &egui_wgpu::RenderState, gfx: Option<&mut Gfx>, msaa: bool) {
    let Some(gfx) = gfx else { return };
    if let Some(name) = hp_render::pipeline_cache::file_name(&rs.adapter.get_info()) {
        gfx.renderer.install_pipeline_cache(&Settings::cache_dir().join("pipelines").join(name));
    }
    gfx.renderer.prewarm_pipelines(msaa);
}

type TitleKey = (u64, Option<std::path::PathBuf>, bool, hp_app::i18n::Lang);

#[derive(Default)]
pub(crate) struct TitleCache {
    key: Option<TitleKey>,
    pub(crate) dirty: bool,
    pub(crate) chrome: String,
    pub(crate) tooltip: String,
    pub(crate) os: String,
    pub(crate) map_title: String,
}

impl TitleCache {
    pub(crate) fn refresh(&mut self, state: &AppState) {
        let revision = state.doc.revision();
        let dirty = state.doc.is_dirty();
        let lang = hp_app::i18n::lang();
        let path = state.doc.path();
        if self
            .key
            .as_ref()
            .is_some_and(|(r, p, d, l)| *r == revision && p.as_deref() == path && *d == dirty && *l == lang)
        {
            return;
        }
        self.key = Some((revision, path.map(std::path::Path::to_path_buf), dirty, lang));
        let name = files::map_display_name(state);
        self.map_title = state.map_title();
        self.dirty = dirty;
        self.chrome = format!("{name} - Hammer Pro");
        self.os = format!("{name}{} - Hammer Pro", if dirty { "*" } else { "" });
        let file = match path {
            Some(p) => p.display().to_string(),
            None => t!("shell.menu.not_saved_yet").to_owned(),
        };
        self.tooltip = if dirty { format!("{file}\n{}", t!("shell.menu.unsaved_changes")) } else { file };
    }
}

impl HammerProApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cli: Cli, log_rx: Receiver<(Severity, String)>) -> Self {
        let startup = crate::timing::StartupReport::new();
        register_all_translations();
        let automated = cli.is_automated();
        hp_compile::sandbox::set_sandboxed(automated);
        let settings_path = Settings::default_path();
        let first_run = !settings_path.exists();
        let mut settings = if automated {
            Settings { language_chosen: true, ..Settings::default() }
        } else {
            Settings::load_or_default(&settings_path)
        };
        if automated {
            settings.edit.autosave_minutes = 0;
            settings.compile.copy_to_maps = false;
            settings.compile.launch_game = false;
        }
        settings.sync_game();
        hp_app::i18n::set_lang(cli.lang.unwrap_or(settings.language));
        hp_app::theme::set_accent(settings.ui.accent_color);
        hp_app::theme::set_monochrome(settings.ui.monochrome);
        hp_app::fonts::install(&cc.egui_ctx);
        hp_app::hover::install(&cc.egui_ctx);
        hp_app::theme::apply(&cc.egui_ctx, settings.ui.theme, settings.ui.ui_scale);
        cc.egui_ctx.options_mut(|o| o.quit_shortcuts.clear());
        #[cfg(windows)]
        {
            use wgpu::rwh::{HasWindowHandle as _, RawWindowHandle};
            if let Ok(handle) = cc.window_handle()
                && let RawWindowHandle::Win32(h) = handle.as_raw()
            {
                hp_ui_mapping::native_window::set_main_window(h.hwnd.get());
                hp_ui_mapping::native_window::prepare_window(h.hwnd.get());
            }
        }

        let assets = make_assets(&settings, automated);
        crate::gpu_recovery::install_shadow_filter(&cc.egui_ctx);
        let mut state = AppState::new(settings, assets);
        if !automated {
            state.sidecar = Sidecar::open(Some(&Sidecar::default_dir()), None);
        }
        files::apply_doc_options(&mut state);
        let mut vram = crate::vram::VramMonitor::default();
        if let Some(rs) = cc.wgpu_render_state.as_ref() {
            crate::gpu_guard::install(&rs.device);
            state.gfx = Some(Gfx::new(rs));
            let msaa = state.settings.view.msaa;
            install_pipeline_cache(rs, state.gfx.as_mut(), msaa);
            vram = crate::vram::VramMonitor::new(&rs.adapter.get_info());
            crate::perf::PerfMonitor::set_adapter(&mut state, &rs.adapter.get_info());
        }
        state.ui.show_first_run = first_run && !automated;
        if let Some(tool) = cli.tool {
            state.tool = tool;
        }
        state.ui.maximized_view = cli.maximize_view;
        state.console.info(format!("Hammer Pro {}", env!("CARGO_PKG_VERSION")));

        let (mut tools, tools_available) = make_tools();
        let active = tool_index(state.tool);
        tools[active].activate(&mut state);

        let screenshot = cli.screenshot.clone().map(|path| ScreenshotJob {
            path,
            frames: cli.frames.max(2),
            requested: false,
            done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        let crash_prompt = if automated {
            None
        } else {
            let previous_log = Settings::log_dir().join("hammerpro.old.log");
            crash::begin_session(
                &Settings::crash_dir(),
                std::process::id(),
                Some(&previous_log),
                &hp_mcp::registry::pid_alive,
            )
        };

        let native_frames_at_start = state.settings.ui.native_frames;
        let startup_maximized = (!automated).then_some(state.settings.ui.start_fullscreen);
        let cli_restore = cli.restore.clone();
        let mut app = Self {
            state,
            tools,
            tools_available,
            shell: hp_ui_shell::Shell::new(),
            viewports: hp_ui_viewports::Viewports::new(),
            textures: hp_ui_textures::TextureBrowser::new(),
            texture_dialogs: hp_ui_textures::TextureDialogs::new(),
            entity_panel: hp_ui_entities::EntityPanel::new(),
            models: hp_ui_entities::ModelBrowser::new(),
            entity_dialogs: hp_ui_entities::EntityDialogs::new(),
            visgroups: hp_ui_mapping::VisgroupPanel::new(),
            outliner: hp_ui_mapping::Outliner::new(),
            compile: hp_ui_mapping::CompileDialog::new(),
            map_dialogs: hp_ui_mapping::MapDialogs::new(),
            log_rx,
            autosaver: Autosaver::new(),
            saves: autosave::BackgroundSaves::default(),
            discord: crate::discord::DiscordPresence::new(!automated),
            update: crate::update::UpdateController::new(automated),
            pending: None,
            allow_close: false,
            hollow_prompt: None,
            nodraw_prompt: None,
            trim_prompt: None,
            recover_prompt: None,
            crash_prompt,
            compile_exit_prompt: false,
            particle_exit: crate::particle_exit::Controller::default(),
            background: hp_ui_shell::background::BackgroundImage::default(),
            settings_saved_at: Instant::now(),
            screenshot,
            last_frame: Instant::now(),
            start: Instant::now(),
            avg_frame_time: 0.0,
            frame_rate: crate::perf::FrameRate::default(),
            worst_frame: 0.0,
            title: String::new(),
            titles: TitleCache::default(),
            native_frames_at_start,
            startup_maximized,
            central_size: egui::vec2(1200.0, 800.0),
            clipboard: arboard::Clipboard::new().ok(),
            paste_event_text: None,
            pkg: crate::dispatch::Packages::default(),
            not_implemented_seen: HashSet::new(),
            sidecar_serial: 0,
            keys: KeyRouter::default(),
            reported_assets: None,
            reported_fgd_classes: 0,
            emergency_saved: false,
            emergency_saves: Vec::new(),
            low_memory_at: None,
            crash_context_at: None,
            initial_open: cli.open,
            first_frame: true,
            script: cli.script.as_ref().map(|path| match std::fs::read_to_string(path) {
                Ok(text) => match script::parse(&text) {
                    Ok(cmds) => script::expand(cmds),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(2);
                    }
                },
                Err(e) => {
                    eprintln!("cannot read script {}: {e}", path.display());
                    std::process::exit(2);
                }
            }),
            script_command: None,
            script_idle: None,
            script_input_frame: None,
            persist_settings: !automated,
            save_preferences: !cli.no_save_settings,
            opener: crate::opening::Opener::default(),
            startup,
            open_report: None,
            last_sync: std::time::Duration::ZERO,
            sync_count: 0,
            open_longest_frame: std::time::Duration::ZERO,
            bench: cli.bench_open.clone().map(crate::opening::Bench::new),
            tabs: Tabs::default(),
            open_target: None,
            open_queue: VecDeque::new(),
            close_queue: VecDeque::new(),
            close_keep: None,
            exit_answered: HashMap::new(),
            published_tabs: None,
            tab_bar_action: None,
            unsaved_asked: None,
            dropped_maps: Vec::new(),
            vram,
            gpu: crate::gpu_recovery::GpuRecovery::new(cc.wgpu_render_state.clone()),
            automated,
            perf: crate::perf::PerfMonitor::default(),
            phases: crate::perf::PhaseClock::default(),
            primitives: crate::primitive_stats::Monitor::default(),
            collaboration: crate::collaboration::Controller::default(),
            perf_bench: crate::perf::BenchDriver::new(),
        };
        if let Some(bench) = &app.bench {
            app.initial_open = Some(bench.map().to_path_buf());
        }
        if let Some(list) = cli_restore {
            app.restore_session(&list);
        }
        app.viewports.add_layer(Box::new(crate::collaboration::TeamLayer));
        crate::dispatch::init(&mut app);
        app.startup.mark("app");
        app
    }

    pub(crate) fn active_tool_action(&mut self, action: Action) -> bool {
        let i = tool_index(self.state.tool);
        self.tools[i].action(&mut self.state, action)
    }

    pub(crate) fn active_face_selection(&self) -> Vec<hp_editor::FaceRef> {
        let faces = self.state.doc.selected_faces();
        if !faces.is_empty() {
            return faces;
        }
        self.tools[tool_index(self.state.tool)].face_selection(&self.state)
    }

    pub(crate) fn has_tool(&self, id: ToolId) -> bool {
        self.tools_available.contains(&id)
    }

    pub(crate) fn deactivate_tool(&mut self) {
        let i = tool_index(self.state.tool);
        self.unrecorded_selection(|app| {
            if app.state.tool == ToolId::Physics {
                app.tools[i].cancel(&mut app.state);
            }
            app.tools[i].deactivate(&mut app.state);
        });
    }

    pub(crate) fn activate_tool(&mut self) {
        let i = tool_index(self.state.tool);
        self.unrecorded_selection(|app| app.tools[i].activate(&mut app.state));
    }

    fn unrecorded_selection(&mut self, f: impl FnOnce(&mut Self)) {
        let on = self.state.doc.records_selection();
        self.state.doc.set_record_selection(false);
        f(self);
        self.state.doc.set_record_selection(on);
    }

    fn show_restored_selection(&mut self) {
        if !self.state.doc.take_selection_restored() {
            return;
        }
        let sel = self.state.doc.selection();
        let (faces, objects) = (!sel.faces.is_empty(), !sel.objects.is_empty());
        let tool = self.state.tool;
        if faces && !matches!(tool, ToolId::Texture | ToolId::Displacement) && self.has_tool(ToolId::Texture) {
            self.switch_tool(ToolId::Texture);
        } else if !faces && objects && tool == ToolId::Texture {
            let objs = self.state.doc.selected_objects();
            self.switch_tool(ToolId::Select);
            self.unrecorded_selection(|app| app.state.doc.select(&objs, hp_editor::SelectOp::Replace));
        }
    }

    pub(crate) fn viewports_size_2d(&self) -> egui::Vec2 {
        [hp_app::ViewKind::Top, hp_app::ViewKind::Front, hp_app::ViewKind::Side]
            .into_iter()
            .find_map(|k| self.viewports.view_size(k))
            .unwrap_or(self.central_size * 0.5)
    }

    pub(crate) fn switch_tool(&mut self, id: ToolId) {
        if id == self.state.tool {
            let i = tool_index(id);
            self.tools[i].reactivate(&mut self.state);
            return;
        }
        self.pkg.brush.drop_inset_modal();
        let old = tool_index(self.state.tool);
        let new = tool_index(id);
        self.unrecorded_selection(|app| {
            app.tools[old].deactivate(&mut app.state);
            leave_face_selection(&mut app.state, id);
            app.state.tool = id;
            app.tools[new].activate(&mut app.state);
        });
        if self.tools[new].wants_side_panel() {
            self.state.ui.right_tab = RightTab::Tool;
        } else if self.state.ui.right_tab == RightTab::Tool {
            self.state.ui.right_tab = RightTab::Textures;
        }
    }

    pub(crate) fn modal_open(&self) -> bool {
        self.pending.is_some()
            || self.hollow_prompt.is_some()
            || self.recover_prompt.is_some()
            || self.crash_prompt.is_some()
            || self.compile_exit_prompt
            || self.particle_exit.active()
            || self.state.runtime.lab.propper_create_open
            || self.state.ui.show_first_run
            || self.state.ui.show_command_palette
    }

    fn app_capture(&self) -> AppCapture {
        AppCapture {
            dialog: self.shell.dialog_open(&self.state)
                || self.modal_open()
                || self.state.runtime.startup.resources.is_some(),
            keyboard: self.viewports.captures_keyboard() || self.shell.capturing_shortcut(),
            context_menu: self.viewports.is_context_menu_open(),
            reason: self.capture_reason(),
        }
    }

    fn capture_reason(&self) -> &'static str {
        if self.shell.dialog_open(&self.state) {
            "a dialog of the menu is open (settings, shortcuts, about, palette)"
        } else if self.modal_open() {
            "a prompt is waiting for an answer"
        } else if self.state.runtime.startup.resources.is_some() {
            "the content is still loading"
        } else if let Some(why) = self.viewports.keyboard_capture_reason() {
            why
        } else if self.shell.capturing_shortcut() {
            "the shortcut editor is waiting for a key"
        } else if self.viewports.is_context_menu_open() {
            "the view context menu is open"
        } else {
            ""
        }
    }

    pub(crate) fn keyboard_report(&self, ctx: &egui::Context) -> serde_json::Value {
        self.keys.report(ctx, self.app_capture())
    }

    fn begin_frame(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;
        self.worst_frame = self.worst_frame.max(elapsed);
        let dt = elapsed.min(0.25);
        if elapsed > 0.0 && elapsed < IDLE_GAP {
            self.avg_frame_time =
                if self.avg_frame_time == 0.0 { elapsed } else { self.avg_frame_time * 0.9 + elapsed * 0.1 };
        }
        self.state.apply_selection_undo_setting();
        self.state.sync_pick_elements();
        self.state.sync_lifted_face();
        let (fps, settle) = self.frame_rate.note(now);
        let shown = self.state.settings.view.show_fps
            || self.state.settings.render.perf_hud
            || self.state.settings.workflow.show_view_info;
        if let Some(wait) = settle.filter(|_| shown) {
            ctx.request_repaint_after(wait);
        }
        let f = &mut self.state.frame;
        f.dt = dt;
        f.time = now.duration_since(self.start).as_secs_f64();
        f.index += 1;
        f.fps = fps;

        self.tick_gpu_recovery(frame);

        while let Ok((severity, text)) = self.log_rx.try_recv() {
            self.state.console.push(severity, text);
        }
        self.report_gpu_errors();
        let now = self.state.frame.time;
        {
            let _span = hp_app::runtime::Span::new("vram");
            self.vram.tick(&mut self.state, now);
            if let Some(wait) = self.vram.release_idle_features(&mut self.state) {
                ctx.request_repaint_after(wait);
            }
            if let Some(wait) = self.vram.collect_unused(&mut self.state, now) {
                ctx.request_repaint_after(wait);
            }
        }
        let busy = self.state.assets.busy();
        let (focused, input, minimized) = ctx.input(|i| {
            let focused =
                i.viewport().focused.unwrap_or(true) || i.raw.viewports.values().any(|v| v.focused == Some(true));
            let input = i.events.iter().any(|e| !matches!(e, egui::Event::WindowFocused(_)))
                || i.pointer.any_down()
                || !i.keys_down.is_empty();
            (focused, input, i.viewport().minimized.unwrap_or(false))
        });
        self.state.runtime.render.minimized = minimized;
        self.state.runtime.render.update_animation(&self.state.settings.render, focused && !minimized, input, now);
        let continuous = self.perf.note_repaints(&mut self.state, ctx, now);
        self.perf.tick(&mut self.state, elapsed, self.avg_frame_time * 1000.0, busy, continuous, now);
        self.primitives.tick(&mut self.state, &self.pkg.lighting, ctx);
        self.perf_bench.tick(&mut self.state, ctx, elapsed);
        if self.state.runtime.gpu.pressure >= hp_app::runtime::VramPressure::High
            && crate::dispatch::lighting::release_hidden(self)
        {
            log::info!("graphics memory: the lighting preview, not shown, was freed");
        }

        let AppState { assets, gfx, .. } = &mut self.state;
        {
            let _span = hp_app::runtime::Span::new("assets");
            assets.begin_frame(ctx, gfx.as_mut());
        }
        self.report_assets();
        self.poll_open(ctx);
        let shared = self.collaboration.bound_tab();
        if self.collaboration.active() {
            let _span = hp_app::runtime::Span::new("team_mapping");
            let controller = &mut self.collaboration;
            if !self.tabs.with_document(&mut self.state, shared, |state| controller.tick(state, ctx, shared)) {
                self.collaboration.stop(&mut self.state);
            }
        }
        self.state.runtime.collaboration.active_map = self.collaboration.active() && shared == self.tabs.active_id();

        let openable = |e: &std::ffi::OsStr| ["vmf", "vmx", "vmm", "map"].iter().any(|x| e.eq_ignore_ascii_case(x));
        self.dropped_maps = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| p.extension().is_some_and(openable))
                .take(MAX_DROPPED_MAPS)
                .collect()
        });
        if !self.state.settings.workflow.open_in_new_tab {
            self.dropped_maps.truncate(1);
        }

        if self.first_frame {
            self.first_frame = false;
            if let Some(path) = self.initial_open.take() {
                self.state.requested_open = Some(path);
            } else {
                files::frame_map(&mut self.state, self.central_size);
            }
        }
        crate::dispatch::tick(self, ctx);
    }

    fn report_assets(&mut self) {
        for (severity, text) in self.state.assets.take_messages() {
            self.state.log(severity, text);
        }
        let status = self.state.assets.status();
        if self.reported_assets.as_ref() != Some(&status) {
            if status == AssetStatus::Ready {
                let materials = self.state.assets.materials().len();
                let models = self.state.assets.models().len();
                self.state.log(Severity::Info, tf!("app.content_ready", materials, models));
            }
            self.reported_assets = Some(status);
        }
        let classes = self.state.assets.fgd().map_or(0, |f| f.len());
        if classes != self.reported_fgd_classes {
            if classes > 0 {
                self.state.log(Severity::Info, tf!("app.fgd_loaded", classes));
            }
            self.reported_fgd_classes = classes;
        }
    }

    fn route_keys(&mut self, ctx: &egui::Context) {
        let capture = self.app_capture();
        let i = tool_index(self.state.tool);
        let routed = match self.pkg.brush.inset_modal.as_mut() {
            Some(modal) => {
                let mut tool = hp_tools_create::WithInset { modal, inner: self.tools[i].as_mut() };
                self.keys.after_ui(ctx, &mut self.state, &mut tool, capture)
            }
            None => self.keys.after_ui(ctx, &mut self.state, self.tools[i].as_mut(), capture),
        };
        self.pkg.brush.settle_inset_modal();
        self.paste_event_text = routed.paste_text;
        for action in routed.actions {
            self.state.request(action);
        }
    }

    fn window(&mut self, ui: &mut egui::Ui) {
        if let Some(maximized) = self.startup_maximized.take() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(maximized));
            ui.ctx().request_repaint();
        }
        let native = self.state.settings.ui.native_frames;
        hp_app::chrome::sync_decorations(ui.ctx(), native, self.native_frames_at_start);
        if ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
        self.state.ui.fullscreen = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        self.titles.refresh(&self.state);
        let mut spec = hp_app::chrome::ChromeSpec::main(self.titles.chrome.clone(), native);
        spec.dirty = self.titles.dirty;
        spec.title_tooltip = Some(self.titles.tooltip.clone());
        let mut chrome = hp_app::chrome::Chrome::begin(ui, spec);
        let menus_end = chrome.title_bar(ui, |ui| self.shell.title_menus(ui, &mut self.state));
        if let Some(x) = menus_end {
            chrome.set_title_left(x);
        }
        let in_title = menus_end.is_some();
        chrome.body(ui, |ui| {
            let enabled = self.state.runtime.startup.resources.is_none();
            ui.add_enabled_ui(enabled, |ui| self.layout(ui, !in_title));
        });
        chrome.end(ui);
        self.shell.loading_overlay(ui, &mut self.state);
    }

    fn layout(&mut self, ui: &mut egui::Ui, menu_bar: bool) {
        crate::panel_layout::fitted_top(ui, "hp_top", |ui| {
            if menu_bar {
                self.shell.menu_bar(ui, &mut self.state);
            }
            self.shell.toolbar(ui, &mut self.state);
            let i = tool_index(self.state.tool);
            ui.separator();
            let row = ui.spacing().interact_size.y.max(OPTIONS_FIRST_ROW);
            let pad = ((OPTIONS_ROW_HEIGHT - row) / 2.0).max(0.0);
            let (bar, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), OPTIONS_ROW_HEIGHT), egui::Sense::hover());
            let inner = bar.shrink2(egui::vec2(0.0, pad));
            let label = egui::RichText::new(t!(self.state.tool.label_key())).strong();
            let mut lead = ui.new_child(
                egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            lead.label(label);
            let gap = lead.spacing().item_spacing.x;
            let (line, _) = lead.allocate_exact_size(egui::vec2(gap, row), egui::Sense::hover());
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            let x = ui.painter().round_to_pixel_center(line.center().x);
            ui.painter().vline(x, inner.y_range(), stroke);
            let left = line.right() + gap * 0.5;
            let options = egui::Rect::from_min_max(egui::pos2(left, inner.top()), inner.max);
            let wants_panel = self.tools[i].wants_side_panel();
            let mut strip = ui.new_child(
                egui::UiBuilder::new().max_rect(options).layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            strip.set_clip_rect(options.intersect(strip.clip_rect()));
            egui::ScrollArea::horizontal()
                .id_salt("hp_tool_options")
                .max_height(row)
                .max_width(options.width())
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(&mut strip, |ui| {
                    ui.set_height(row);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    ui.horizontal_centered(|ui| {
                        if wants_panel {
                            ui.label(egui::RichText::new(t!("app.options_in_dock")).weak());
                        } else {
                            self.tools[i].options_ui(ui, &mut self.state);
                        }
                    });
                });
        });

        let tool_hint = {
            let i = tool_index(self.state.tool);
            match self.pkg.brush.inset_modal.as_ref().filter(|m| m.is_active()) {
                Some(m) => Some(m.hint(&self.state)),
                None => self.tools[i].status_hint(&self.state),
            }
        };
        let compile_hint = self.compile.is_running().then(|| t!("menu.compiling").to_owned());
        let pick_hint = self.viewports.pick_hint(&self.state);
        if self.state.settings.workflow.show_status_bar {
            egui::Panel::bottom("hp_status").show(ui, |ui| {
                self.shell.status_bar(ui, &mut self.state, compile_hint.or(pick_hint).or(tool_hint));
            });
        }

        self.shell.tool_strip(ui, &mut self.state);

        self.dock(ui);

        if self.state.settings.ui.show_console {
            use crate::panel_layout as pl;
            let max = pl::console_max(ui.available_height());
            let wanted = self.state.settings.ui.console_height;
            let r = pl::sized_panel(ui, pl::Side::Bottom, "hp_console", wanted, (pl::CONSOLE_MIN, max), |ui| {
                self.shell.console(ui, &mut self.state);
            });
            self.state.ui.console_size = r.size;
            if let Some(height) = r.committed {
                self.commit_panel_size(height, |s| &mut s.console_height);
            }
        }

        egui::Panel::top("hp_map_tabs").exact_size(crate::tabs::TAB_BAR_HEIGHT).show(ui, |ui| {
            self.map_tabs_ui(ui);
        });

        self.phases.mark(Phase::Panels);
        {
            hp_app::runtime::wind::update(&self.state);
            let i = tool_index(self.state.tool);
            if self.state.runtime.startup.resources.is_none() {
                self.tools[i].update(&mut self.state, ui.ctx());
            }
            self.phases.mark(Phase::Tool);
            let opts = self.state.scene_options();
            let AppState { assets, doc, gfx, .. } = &mut self.state;
            if let Some(gfx) = gfx.as_mut() {
                let _span = hp_app::runtime::Span::new("scene_sync");
                let start = Instant::now();
                assets.sync_scene(doc, gfx, &opts);
                self.last_sync = start.elapsed();
                self.sync_count += 1;
            }
        }
        self.phases.mark(Phase::Sync);
        {
            let _span = hp_app::runtime::Span::new("detail_preview");
            crate::dispatch::detail_split::tick(&mut self.state, ui.ctx());
            let request = hp_app::runtime::render::DetailPreviewRequest {
                enabled: self.state.settings.render.detail_preview,
                eye: self.state.cameras.cam3d.pos.as_vec3().to_array(),
                split: self.state.runtime.render.detail_split.clone(),
            };
            let AppState { assets, doc, gfx, runtime, .. } = &mut self.state;
            if let Some(gfx) = gfx.as_mut() {
                runtime.render.detail_preview = assets.sync_detail_preview(doc, gfx, &request);
            }
        }
        {
            let _span = hp_app::runtime::Span::new("lighting");
            crate::dispatch::lighting::scene_synced(self);
        }
        self.phases.mark(Phase::Lighting);

        egui::CentralPanel::no_frame().show(ui, |ui| {
            self.central_size = ui.available_size();
            if self.state.runtime.startup.resources.as_ref().is_some_and(|progress| !progress.installing) {
                ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
                return;
            }
            let i = tool_index(self.state.tool);
            let (state, tools) = (&mut self.state, &mut self.tools);
            match self.pkg.brush.inset_modal.as_mut() {
                Some(modal) => {
                    let mut tool = hp_tools_create::WithInset { modal, inner: tools[i].as_mut() };
                    self.viewports.ui(ui, state, &mut tool);
                }
                None => self.viewports.ui(ui, state, tools[i].as_mut()),
            }
        });
        self.phases.mark(Phase::Views);
    }

    fn dock_tabs(&self) -> Vec<(RightTab, String)> {
        let ui = &self.state.settings.ui;
        let mut tabs = Vec::new();
        let i = tool_index(self.state.tool);
        let mut push = |tab: RightTab, key: &str| tabs.push((tab, t!(key).to_owned()));
        if self.tools[i].wants_side_panel() {
            push(RightTab::Tool, self.tools[i].panel_label_key());
        }
        if ui.show_texture_browser {
            push(RightTab::Textures, "dock.textures");
        }
        if ui.show_entity_properties {
            push(RightTab::Entity, "dock.entity");
        }
        if ui.show_model_browser {
            push(RightTab::Models, "dock.models");
        }
        if ui.show_visgroups {
            push(RightTab::Visgroups, "dock.visgroups");
        }
        if ui.show_outliner {
            push(RightTab::Outliner, "dock.outliner");
        }
        for tab in crate::dispatch::dock_tabs(self) {
            tabs.push((RightTab::Package(tab.id), tab.label));
        }
        tabs.sort_by_key(|(tab, _)| dock_rank(*tab));
        tabs
    }

    fn dock_divider(&mut self, ui: &mut egui::Ui, key: &str) {
        let collapsed = self.state.settings.ui.collapsed_dock.contains(key);
        if hp_app::widgets::section_divider(ui, collapsed, t!("dock.collapse"), t!("dock.expand")).clicked() {
            let set = &mut self.state.settings.ui.collapsed_dock;
            if collapsed {
                set.remove(key);
            } else {
                set.insert(key.to_owned());
            }
            self.state.settings_dirty = true;
        }
    }

    fn dock(&mut self, ui: &mut egui::Ui) {
        let available = self.dock_tabs();
        let tabs: Vec<_> = available
            .iter()
            .filter(|(tab, _)| !self.state.settings.ui.floating_panels.contains(&panel_key(*tab)))
            .cloned()
            .collect();
        self.floating_panels(ui.ctx(), &available);
        if tabs.is_empty() {
            return;
        }
        if !tabs.iter().any(|(t, _)| *t == self.state.ui.right_tab) {
            self.state.ui.right_tab = tabs[0].0;
        }
        use crate::panel_layout as pl;
        let max = pl::dock_max(ui.available_width());
        let wanted = self.state.settings.ui.dock_width;
        let r = pl::sized_panel(ui, pl::Side::Right, "hp_dock", wanted, (pl::DOCK_MIN, max), |ui| {
            if !self.state.settings.ui.collapsed_dock.contains(DOCK_SELECTION) {
                self.shell.selection_bar(ui, &mut self.state);
            }
            self.dock_divider(ui, DOCK_SELECTION);
            let tabs_open = !self.state.settings.ui.collapsed_dock.contains(DOCK_TABS);
            if tabs_open {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (tab, label) in &tabs {
                        let selected = self.state.ui.right_tab == *tab;
                        let response = hp_app::widgets::tab(ui, selected, label.as_str());
                        if response.clicked() {
                            self.state.ui.right_tab = *tab;
                        }
                        response.context_menu(|ui| {
                            if ui.button(t!("dock.detach")).on_hover_text(t!("dock.detach_tip")).clicked() {
                                self.state.settings.ui.floating_panels.insert(panel_key(*tab));
                                self.state.settings_dirty = true;
                                ui.close();
                            }
                        });
                    }
                    let float = ui.add(egui::Button::new("\u{29c9}").frame(false)).on_hover_text(format!(
                        "{}\n{}",
                        t!("dock.detach"),
                        t!("dock.detach_tip")
                    ));
                    if float.clicked() {
                        self.state.settings.ui.floating_panels.insert(panel_key(self.state.ui.right_tab));
                        self.state.settings_dirty = true;
                    }
                });
            }
            self.dock_divider(ui, DOCK_TABS);
            self.dock_panel_ui(ui, self.state.ui.right_tab);
        });
        self.state.ui.dock_size = r.size;
        if let Some(width) = r.committed {
            self.commit_panel_size(width, |s| &mut s.dock_width);
        }
    }

    fn commit_panel_size(&mut self, size: f32, field: impl FnOnce(&mut hp_app::settings::UiSettings) -> &mut f32) {
        let slot = field(&mut self.state.settings.ui);
        if (*slot - size).abs() > 0.5 {
            *slot = size;
            self.state.settings_dirty = true;
        }
    }

    fn dock_panel_ui(&mut self, ui: &mut egui::Ui, tab: RightTab) {
        match tab {
            RightTab::Tool => {
                let i = tool_index(self.state.tool);
                tool_panel(ui, self.tools[i].as_mut(), &mut self.state);
            }
            RightTab::Textures => self.textures.ui(ui, &mut self.state),
            RightTab::Entity => self.entity_panel.ui(ui, &mut self.state),
            RightTab::Models => self.models.ui(ui, &mut self.state),
            RightTab::Visgroups => self.visgroups.ui(ui, &mut self.state),
            RightTab::Outliner => self.outliner.ui(ui, &mut self.state),
            RightTab::Package(id) => crate::dispatch::dock_ui(self, ui, id),
        }
    }

    fn floating_panels(&mut self, ctx: &egui::Context, tabs: &[(RightTab, String)]) {
        for (tab, label) in tabs {
            let key = panel_key(*tab);
            if !self.state.settings.ui.floating_panels.contains(&key) {
                continue;
            }
            let mut open = true;
            let mut redock = false;
            hp_app::chrome::Window::new(label)
                .id(egui::Id::unique(("hp_floating_panel", &key)))
                .open(&mut open)
                .default_size(egui::vec2(420.0, 560.0))
                .min_width(240.0)
                .resizable(true)
                .show(ctx, |ui| {
                    redock = ui.button(t!("dock.redock")).on_hover_text(t!("dock.redock_tip")).clicked();
                    ui.separator();
                    ui.push_id(&key, |ui| self.dock_panel_ui(ui, *tab));
                });
            if !open || redock {
                self.state.settings.ui.floating_panels.remove(&key);
                self.state.ui.right_tab = *tab;
                self.state.settings_dirty = true;
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.collaboration.ui(&mut self.state, ctx, self.tabs.active_id(), self.persist_settings) {
            self.new_tab();
            self.collaboration.bind_tab(self.tabs.active_id());
        }
        if let Some(tab) = self.collaboration.take_host_request()
            && self.tabs.contains(tab)
        {
            self.switch_to_tab(tab);
            self.collaboration.start_host(&mut self.state, tab, self.persist_settings);
        }
        if let Some(tab) = self.collaboration.take_switch_request() {
            self.switch_to_tab(tab);
        }
        self.shell.dialogs(ctx, &mut self.state);
        self.texture_dialogs.show(ctx, &mut self.state);
        self.entity_dialogs.show(ctx, &mut self.state);
        self.map_dialogs.show(ctx, &mut self.state);
        self.compile.show(ctx, &mut self.state);
        crate::dispatch::dialogs(self, ctx);
        self.unsaved_prompt(ctx);
        crate::particle_exit::show(self, ctx);
        self.hollow_dialog(ctx);
        self.nodraw_fill_dialog(ctx);
        self.trim_dialog(ctx);
        self.compile_exit_dialog(ctx);
        self.recover_dialog(ctx);
        self.crash_dialog(ctx);
        self.update.dialog(ctx, &mut self.state);
        self.shell.toasts(ctx, &mut self.state);
    }

    pub(crate) fn run_pending(&mut self, ctx: &egui::Context, op: PendingOp) {
        let here = OpenTarget::Replace(self.tabs.active_id());
        match op {
            PendingOp::New => {
                self.opener.cancel();
                self.open_queue.clear();
                self.deactivate_tool();
                files::new_map(&mut self.state, self.central_size);
                self.tabs.touch();
                self.activate_tool();
            }
            PendingOp::NewTab => self.new_tab(),
            PendingOp::OpenTab(path) => self.start_open(ctx, &path, files::OpenKind::Map, OpenTarget::NewTab),
            PendingOp::Open(path) => self.start_open(ctx, &path, files::OpenKind::Map, here),
            PendingOp::Recover { autosave, original } => {
                self.start_open(ctx, &autosave, files::OpenKind::Recovered { original }, here);
            }
            PendingOp::Exit => {
                self.exit_answered.insert(self.tabs.active_id(), self.state.doc.revision());
                self.continue_exit(ctx);
            }
            PendingOp::Close => self.finish_close(),
        }
    }

    pub(crate) fn offer_recovery(&mut self, path: &std::path::Path) {
        if self.persist_settings
            && let Some(autosave) = autosave::recovery_candidate(&Settings::autosave_dir(), path)
        {
            self.recover_prompt = Some(RecoverPrompt { autosave, original: path.to_path_buf() });
        }
    }

    pub(crate) fn save_in_background(&mut self, ctx: &egui::Context) {
        let Some(path) = self.state.doc.path().map(Path::to_path_buf) else {
            files::save_map_as(&mut self.state);
            return;
        };
        if !self.state.doc.can_save_in_background(&path) {
            files::save_map_to(&mut self.state, &path);
            return;
        }
        files::store_view_in_doc(&mut self.state);
        files::remember_view(&mut self.state);
        match self.state.doc.begin_save(&path) {
            Ok((map, ticket)) => {
                if let Err(e) = self.state.sidecar.save_as(&path) {
                    self.state.log(Severity::Warning, tf!("app.sidecar_failed", e));
                }
                self.state.settings.add_recent(&path);
                self.state.settings_dirty = true;
                self.saves.start(self.tabs.active_id(), map, ticket, Some(ctx.clone()));
            }
            Err(e) => {
                self.state.notify(Severity::Error, tf!("dialog.save_failed", crate::dispatch::edit_error_text(&e)));
            }
        }
    }

    pub(crate) fn apply_finished_saves(&mut self, wait: bool) {
        if self.saves.is_empty() {
            return;
        }
        for done in self.saves.take_finished(wait) {
            let autosave::FinishedSave { tab, ticket, outcome } = done;
            let name = ticket.path().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match outcome {
                autosave::SaveOutcome::Saved => {
                    self.tabs.with_document(&mut self.state, tab, |state| state.doc.finish_save(ticket, true));
                    self.state.notify(Severity::Success, tf!("status.saved", name));
                }
                autosave::SaveOutcome::Failed(e) => {
                    self.tabs.with_document(&mut self.state, tab, |state| state.doc.finish_save(ticket, false));
                    self.state.notify(Severity::Error, tf!("dialog.save_failed", crate::dispatch::edit_error_text(&e)));
                }
                autosave::SaveOutcome::Superseded => {}
            }
        }
    }

    pub(crate) fn guard_unsaved(&mut self, ctx: &egui::Context, op: PendingOp) {
        self.apply_finished_saves(true);
        if op == PendingOp::Exit {
            self.exit_answered.clear();
            self.continue_exit(ctx);
        } else if self.state.doc.is_dirty() {
            self.pending = Some(op);
        } else {
            self.run_pending(ctx, op);
        }
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.allow_close {
            return;
        }
        self.apply_finished_saves(true);
        self.flush_particle_edits();
        if self.compile.is_running() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.compile_exit_prompt = true;
        } else if self.any_map_dirty() || self.particle_document_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.pending.is_none() {
                self.exit_answered.clear();
                self.continue_exit(ctx);
            }
        }
    }

    pub(crate) fn confirm_exit_while_compiling(&mut self, ctx: &egui::Context) {
        self.compile_exit_prompt = false;
        self.compile.cancel_compile(&mut self.state);
        self.guard_unsaved(ctx, PendingOp::Exit);
    }

    fn end_frame(&mut self, ctx: &egui::Context) {
        let holes: Vec<egui::Rect> = if self.state.settings.ui.background_hide_3d {
            self.viewports
                .view_rects()
                .iter()
                .flatten()
                .filter(|(kind, _)| *kind == hp_app::ViewKind::Perspective)
                .map(|(_, rect)| *rect)
                .collect()
        } else {
            Vec::new()
        };
        self.background.paint(ctx, &self.state.settings.ui, &holes);
        if let Some(tool) = self.state.requested_tool.take() {
            self.switch_tool(tool);
        }
        let actions = std::mem::take(&mut self.state.requested_actions);
        for action in actions {
            self.execute(ctx, action);
        }
        self.paste_event_text = None;
        if let Some(action) = self.tab_bar_action.take()
            && self.pending.is_none()
        {
            self.tab_action(ctx, action);
        }
        if let Some(path) = self.state.requested_open.take() {
            self.request_open(ctx, path);
        }
        for path in std::mem::take(&mut self.dropped_maps) {
            if self.pending.is_some() {
                break;
            }
            self.request_open(ctx, path);
        }
        self.tabs_tick(ctx);
        self.show_restored_selection();
        if !ctx.input(|i| i.pointer.any_down()) {
            self.state.doc.end_selection_burst();
        }

        self.handle_close_request(ctx);

        if self.state.sidecar.serial() != self.sidecar_serial {
            self.sidecar_serial = self.state.sidecar.serial();
            crate::dispatch::map_loaded(self);
        }

        self.titles.refresh(&self.state);
        if self.titles.os != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.titles.os.clone()));
            self.title.clone_from(&self.titles.os);
        }

        {
            let _span = hp_app::runtime::Span::new("autosave");
            self.autosaver.tick(&mut self.state, &self.tabs, ctx);
        }
        self.apply_finished_saves(false);
        self.discord.tick(&mut self.state);
        self.update.tick(&mut self.state, ctx);
        if std::mem::take(&mut self.state.runtime.update.restart_requested) {
            self.begin_update_restart(ctx);
        }

        if self.state.settings_dirty && self.settings_saved_at.elapsed().as_secs_f32() > 2.0 {
            self.save_settings();
        }

        if matches!(self.state.assets.status(), AssetStatus::Mounting) {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        self.screenshot_tick(ctx);
    }

    pub(crate) fn begin_update_restart(&mut self, ctx: &egui::Context) {
        if self.compile.is_running() {
            self.state.notify(Severity::Warning, t!("update.busy_compile"));
            return;
        }
        if self.update.arm() {
            self.state.notify(Severity::Info, t!("update.restarting"));
            self.guard_unsaved(ctx, PendingOp::Exit);
        }
    }

    pub(crate) fn save_settings(&mut self) {
        if !self.persist_settings || !self.save_preferences {
            self.state.settings_dirty = false;
            return;
        }
        self.state.settings.keybindings = self.state.keys.to_settings();
        if let Err(e) = self.state.settings.save(&Settings::default_path()) {
            self.state.log(Severity::Warning, tf!("app.settings_save_failed", e));
        }
        self.state.settings_dirty = false;
        self.settings_saved_at = Instant::now();
    }

    fn report_gpu_errors(&mut self) {
        let (errors, more) = crate::gpu_guard::take();
        for e in errors {
            self.state.log(Severity::Error, tf!("app.gpu_error", e));
        }
        if more > 0 {
            self.state.log(Severity::Warning, tf!("app.gpu_errors_more", more));
        }
    }

    pub(crate) fn make_assets(&self) -> Box<dyn hp_app::AssetsApi> {
        make_assets(&self.state.settings, self.automated)
    }

    pub(crate) fn is_automated(&self) -> bool {
        self.automated
    }

    pub(crate) fn gpu_lost_exit(&mut self, reason: &str) {
        if !self.persist_settings {
            eprintln!("the graphics device was lost ({reason}): the run ends");
            std::process::exit(4);
        }
        match crash::write_device_lost_report(&Settings::crash_dir(), reason) {
            Ok(path) => eprintln!("crash report written to {}", path.display()),
            Err(e) => eprintln!("cannot write the crash report: {e}"),
        }
        self.emergency_save();
        self.save_settings();
        let session = self.restart_session();
        let restart = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(t!("app.gpu_lost_title"))
            .set_description(tf!("app.gpu_lost_restart", reason))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes;
        if restart {
            crate::restart::relaunch(&session);
        }
        std::process::exit(4);
    }

    fn update_crash_context(&mut self) {
        crate::native_crash::frame_started(self.state.frame.index);
        if self.crash_context_at.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(1)) {
            return;
        }
        self.crash_context_at = Some(Instant::now());
        let doc = &self.state.doc;
        let scene = doc.scene();
        let cam = self.state.cameras.cam3d.pos;
        let compiling =
            self.state.runtime.compile.progress.is_some() || self.state.runtime.compile.background.is_some();
        let text = format!(
            "map {} ({} solids, {} entities, {} selected), {} open maps, render mode {:?}, tool {:?}, camera {:.0} {:.0} {:.0}{}",
            self.state.map_title(),
            scene.solids().len(),
            scene.entities().len(),
            doc.selection().objects.len(),
            self.state.runtime.workflow.tabs.len().max(1),
            self.state.render_mode(),
            self.state.tool,
            cam.x,
            cam.y,
            cam.z,
            if compiling { ", compiling" } else { "" }
        );
        crate::native_crash::set_context(&text);
        match self.opener.loading() {
            Some((path, since)) => {
                crate::native_crash::set_activity(&format!("opening {} for {} ms", path.display(), since.as_millis()))
            }
            None if compiling => crate::native_crash::set_activity("compiling"),
            None => crate::native_crash::set_activity(""),
        }
    }

    fn watch_native_failures(&mut self) {
        if crate::native_crash::emergency_wanted() {
            self.emergency_save();
            crate::native_crash::emergency_done();
        }
        if crate::native_crash::take_low_memory() {
            self.state.notify(Severity::Error, t!("app.low_memory"));
            self.emergency_saved = false;
            self.emergency_save();
            self.emergency_saved = false;
            self.low_memory_at = Some(Instant::now());
        }
        if self.low_memory_at.is_some_and(|t| t.elapsed() > std::time::Duration::from_secs(30)) {
            crate::native_crash::take_reserve();
            if crate::native_crash::has_reserve() {
                self.low_memory_at = None;
            }
        }
    }

    fn restore_session(&mut self, list: &Path) {
        let entries = crate::restart::take(list);
        if entries.is_empty() {
            return;
        }
        if let Some(c) = self.crash_prompt.as_mut() {
            c.emergency_save = None;
            c.original = None;
        }
        self.initial_open = None;
        for (i, e) in entries.into_iter().enumerate() {
            let target = if i == 0 { OpenTarget::Replace(self.tabs.active_id()) } else { OpenTarget::NewTab };
            let (path, kind) = match e {
                crate::restart::Entry::Map(p) => (p, files::OpenKind::Map),
                crate::restart::Entry::Recovered { save, original } => (save, files::OpenKind::Recovered { original }),
            };
            self.open_queue.push_back((path, kind, target));
        }
        self.state.notify(Severity::Info, t!("app.restored_session"));
    }

    pub(crate) fn restart_session(&self) -> Vec<crate::restart::Entry> {
        let mut out = Vec::new();
        for id in self.tabs.ids() {
            let Some(doc) = self.tabs.doc(&self.state, id) else { continue };
            let saved = self.emergency_saves.iter().find(|(t, _)| *t == id).map(|(_, p)| p.clone());
            let entry = match (saved, doc.path()) {
                (Some(save), original) => {
                    crate::restart::Entry::Recovered { save, original: original.map(Path::to_path_buf) }
                }
                (None, Some(path)) => crate::restart::Entry::Map(path.to_path_buf()),
                (None, None) => continue,
            };
            if id == self.tabs.active_id() {
                out.insert(0, entry);
            } else {
                out.push(entry);
            }
        }
        out
    }

    pub(crate) fn emergency_save(&mut self) {
        if self.emergency_saved || !self.persist_settings || !self.any_map_dirty() {
            return;
        }
        self.emergency_saved = true;
        let dir = Settings::autosave_dir();
        let settings = &self.state.settings;
        let mut saves = Vec::new();
        if self.state.doc.is_dirty() {
            let (doc, cameras) = (&self.state.doc, &self.state.cameras);
            let saved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                autosave::save_doc_now(doc, cameras, settings, &dir)
            }));
            match saved {
                Ok(Ok(path)) => {
                    eprintln!("emergency save written to {}", path.display());
                    if let Some(report) = crash::last_report() {
                        crash::add_emergency_save(&Settings::crash_dir(), &report, &path, self.state.doc.path());
                    }
                    saves.push((self.tabs.active_id(), path));
                }
                Ok(Err(e)) => eprintln!("emergency save failed: {e}"),
                Err(_) => eprintln!("emergency save failed"),
            }
        }
        for (id, parked) in self.tabs.parked().filter(|(_, p)| p.doc.is_dirty()) {
            let saved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                autosave::save_doc_now(&parked.doc, &parked.cameras, settings, &dir)
            }));
            match saved {
                Ok(Ok(path)) => {
                    eprintln!("emergency save written to {}", path.display());
                    saves.push((id, path));
                }
                Ok(Err(e)) => eprintln!("emergency save failed: {e}"),
                Err(_) => eprintln!("emergency save failed"),
            }
        }
        self.emergency_saves = saves;
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(job) = self.screenshot.as_mut() else { return };
        if job.done.load(std::sync::atomic::Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            self.allow_close = true;
            return;
        }
        ctx.request_repaint();
        if !job.requested && self.state.frame.index >= job.frames {
            job.requested = true;
            let path = job.path.clone();
            let done = job.done.clone();
            let ctx2 = ctx.clone();
            crate::dispatch::mcp::automation::request_root_screenshot(ctx, move |image| {
                let [w, h] = image.size;
                let mut rgba = Vec::with_capacity(w * h * 4);
                for c in &image.pixels {
                    rgba.extend_from_slice(&c.to_array());
                }
                match image::save_buffer(&path, &rgba, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                    Ok(()) => eprintln!("screenshot saved to {}", path.display()),
                    Err(e) => eprintln!("screenshot failed: {e}"),
                }
                done.store(true, std::sync::atomic::Ordering::Relaxed);
                ctx2.request_repaint();
            });
        }
    }

    fn frame(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let frame_start = Instant::now();
        self.phases.start(frame_start);
        let ctx = ui.ctx().clone();
        self.begin_frame(&ctx, frame);
        self.phases.mark(Phase::Begin);
        self.window(ui);
        self.phases.mark(Phase::Chrome);
        self.dialogs(&ctx);
        self.phases.mark(Phase::Dialogs);
        self.route_keys(&ctx);
        self.end_frame(&ctx);
        self.run_script_command(&ctx);
        self.keep_script_running(&ctx);
        self.after_frame(&ctx, frame_start.elapsed());
        self.phases.mark(Phase::End);
        self.phases.publish(&mut self.state);
    }
}

impl HammerProApp {
    fn resolve_script_pos(&self, ctx: &egui::Context, pos: &ScriptPos) -> Option<egui::Pos2> {
        let rects = self.viewports.view_rects();
        match pos {
            ScriptPos::Window(p) => Some(*p),
            ScriptPos::ViewFraction { view, x, y } => {
                let (_, rect) = rects.get(*view).copied().flatten()?;
                Some(egui::pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y))
            }
            ScriptPos::World2d { kind, x, y } => {
                let (_, rect) = rects.iter().flatten().find(|(k, _)| k == kind).copied()?;
                let view = hp_app::ViewInfo {
                    index: 0,
                    kind: *kind,
                    rect,
                    cam3d: self.state.cameras.cam3d,
                    cam2d: self.state.cameras.cam2d(*kind),
                    pixels_per_point: ctx.pixels_per_point(),
                    grid: self.state.grid_size(),
                };
                view.world_to_screen(kind.from_2d(glam::DVec2::new(*x, *y), 0.0))
            }
        }
    }

    fn inject_script_input(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if ctx.viewport_id() != egui::ViewportId::ROOT {
            return;
        }
        let Some(steps) = self.script.as_mut() else { return };
        if self.script_command.is_some() || self.script_input_frame == Some(self.state.frame.index) {
            ctx.request_repaint();
            return;
        }
        if let Some((until, first_frame)) = self.script_idle {
            let now = Instant::now();
            if now < until {
                ctx.request_repaint_after(until - now);
                return;
            }
            let frames = self.state.frame.index.saturating_sub(first_frame);
            eprintln!("script: idle over, {frames} frame(s) drawn meanwhile");
            self.script_idle = None;
        }
        let Some(step) = steps.pop_front() else { return };
        ctx.request_repaint();
        self.script_input_frame = Some(self.state.frame.index);
        match step {
            Step::Idle => {}
            Step::Sleep(ms) => {
                let until = Instant::now() + std::time::Duration::from_millis(u64::from(ms));
                self.script_idle = Some((until, self.state.frame.index + 1));
                ctx.request_repaint_after(std::time::Duration::from_millis(u64::from(ms)));
            }
            Step::App(cmd) => self.script_command = Some(cmd),
            Step::Events(events) => {
                for ev in &events {
                    let pos = script::event_pos(ev).and_then(|p| self.resolve_script_pos(ctx, p));
                    raw_input.events.push(egui::Event::ModifiersChanged(script::event_mods(ev)));
                    raw_input.events.extend(script::to_event(ev, pos));
                }
            }
        }
    }

    fn keep_script_running(&self, ctx: &egui::Context) {
        if self.script.as_ref().is_none_or(|s| s.is_empty()) {
            return;
        }
        match self.script_idle {
            Some((until, _)) => ctx.request_repaint_after(until.saturating_duration_since(Instant::now())),
            None => ctx.request_repaint(),
        }
    }

    fn run_script_command(&mut self, ctx: &egui::Context) {
        let Some(cmd) = self.script_command.take() else { return };
        eprintln!("script: {cmd:?}");
        match cmd {
            Command::Action(id) => match hp_app::Action::from_id(&id) {
                Some(a) => self.state.request(a),
                None => eprintln!("script: unknown action {id}"),
            },
            Command::Tool(name) => {
                match ToolId::ALL.into_iter().find(|t| format!("{t:?}").eq_ignore_ascii_case(&name)) {
                    Some(t) => self.state.set_tool(t),
                    None => eprintln!("script: unknown tool {name}"),
                }
            }
            Command::Open(path) if self.tabs.find_map(&self.state, &path).is_some() => {
                if let Some(id) = self.tabs.find_map(&self.state, &path) {
                    self.switch_to_tab(id);
                }
            }
            Command::Open(path) => {
                let target =
                    if self.state.settings.workflow.open_in_new_tab && !crate::tabs::is_pristine(&self.state.doc) {
                        OpenTarget::NewTab
                    } else {
                        OpenTarget::Replace(self.tabs.active_id())
                    };
                self.start_open(ctx, &path, files::OpenKind::Map, target);
                if let Some(loaded) = self.opener.wait(std::time::Duration::from_secs(120)) {
                    self.finish_open(loaded);
                }
            }
            Command::Material(name) => self.state.use_material(&name),
            Command::Background(opacity, path) => {
                self.state.settings.ui.background_image = path;
                self.state.settings.ui.background_opacity = opacity;
            }
            Command::ScreenshotWindow { name, path } => match hp_app::native_window::capture_window(&name) {
                Some(Ok(image)) => {
                    let [w, h] = image.size;
                    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    match image::save_buffer(&path, &rgba, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                        Ok(()) => eprintln!("script: screenshot of {name} saved to {}", path.display()),
                        Err(e) => eprintln!("script: screenshot of {name} failed: {e}"),
                    }
                }
                Some(Err(e)) => eprintln!("script: screenshot of {name} failed: {e}"),
                None => eprintln!("script: {name} is not open as a window of its own"),
            },
            Command::Screenshot(path) => {
                crate::dispatch::mcp::automation::request_root_screenshot(ctx, move |image| {
                    let [w, h] = image.size;
                    let mut rgba = Vec::with_capacity(w * h * 4);
                    for c in &image.pixels {
                        rgba.extend_from_slice(&c.to_array());
                    }
                    match image::save_buffer(&path, &rgba, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                        Ok(()) => eprintln!("script: screenshot saved to {}", path.display()),
                        Err(e) => eprintln!("script: screenshot failed: {e}"),
                    }
                });
            }
            Command::Log(text) => eprintln!("script: {text}"),
            Command::Save(path) => {
                files::store_view_in_doc(&mut self.state);
                match self.state.doc.save(&path) {
                    Ok(()) => eprintln!("script: saved {}", path.display()),
                    Err(e) => eprintln!("script: save failed: {e}"),
                }
            }
            Command::CustomFolder { path, prefix } => {
                let prefix = prefix.unwrap_or_else(|| hp_fs::suggest_prefix(&path));
                self.state.settings.game.custom_texture_dirs.push(hp_app::settings::CustomDirSetting {
                    path,
                    prefix,
                    enabled: true,
                    include_models: true,
                });
                self.state.assets.remount(&self.state.settings);
            }
            Command::Vram => {
                let g = &self.state.runtime.gpu;
                let e = &g.estimate;
                eprintln!(
                    "script: vram usage_mb={} budget_mb={} source={} pressure={} estimate_mb={} geometry={} textures={} models={} lightmaps={} compiled={} other={} background={} background_maps={} texture_limit={} oom={} releases={} peak_mb={} mode={} textures_smaller={} device_losses={} device_recoveries={}",
                    g.usage >> 20,
                    g.budget >> 20,
                    g.source.id(),
                    g.pressure.id(),
                    e.total() >> 20,
                    e.geometry >> 20,
                    e.textures >> 20,
                    e.models >> 20,
                    e.lightmaps >> 20,
                    e.compiled >> 20,
                    e.other >> 20,
                    e.background_maps >> 20,
                    g.background_maps,
                    g.texture_limit,
                    g.out_of_memory_events,
                    g.releases,
                    g.peak_usage >> 20,
                    g.tier.id(),
                    g.squeezed_textures,
                    g.device_losses,
                    g.device_recoveries
                );
            }
            Command::Stats => {
                let s = self.state.doc.stats();
                eprintln!(
                    "script: stats fps={:.1} dt_ms={:.2} worst_ms={:.1} solids={} faces={} entities={} selected={} assets={:?}",
                    self.state.frame.fps,
                    self.avg_frame_time * 1000.0,
                    std::mem::take(&mut self.worst_frame) * 1000.0,
                    s.solids,
                    s.faces,
                    s.entities,
                    self.state.doc.selected_objects().len(),
                    self.state.assets.status()
                );
                if let Some(gfx) = self.state.gfx.as_ref() {
                    eprintln!("script: render {:?}", gfx.renderer.stats());
                    eprintln!("script: particles {}", crate::dispatch::lab::particle_stats(self));
                    eprintln!(
                        "script: cubemaps {:?} player_sources={:?}",
                        gfx.renderer.cubemap_stats(),
                        self.state.assets.play_cubemap_sources()
                    );
                }
                let styles = &self.state.runtime.lab.player.light_styles;
                if self.state.runtime.lab.player.active && !styles.styles.is_empty() {
                    let list: Vec<String> = styles.styles.iter().map(|(s, p, v)| format!("{s}:{v:.3}:{p}")).collect();
                    eprintln!("script: light styles t={:.3} {}", styles.time, list.join(" "));
                }
            }
            Command::History => {
                let doc = &self.state.doc;
                let mut b = hp_geom::Aabb::EMPTY;
                for o in doc.selected_objects() {
                    if let Some(ob) = doc.object_bounds(o, &|e| self.state.entity_bounds(e)) {
                        b = b.union(&ob);
                    }
                }
                eprintln!(
                    "script: history undo={:?} redo={:?} open_tx={} selection_bounds={:?}",
                    doc.undo_labels(),
                    doc.redo_labels(),
                    doc.in_transaction(),
                    (!b.is_empty()).then_some((b.min, b.max))
                );
            }
            Command::Camera { pos, yaw, pitch } => {
                let cam = &mut self.state.cameras.cam3d;
                cam.pos = pos;
                cam.yaw_deg = yaw;
                cam.pitch_deg = pitch;
            }
            Command::Player { eye, yaw, pitch } => {
                let p = &mut self.state.runtime.lab.player;
                p.feet = eye - glam::DVec3::Z * hp_ui_viewports::player::EYE;
                p.velocity = glam::DVec3::ZERO;
                p.noclip = true;
                p.crouched = false;
                p.duck = 0.0;
                let cam = &mut self.state.cameras.cam3d;
                cam.pos = eye;
                cam.yaw_deg = yaw;
                cam.pitch_deg = pitch;
            }
            Command::SelectId(id) => {
                let obj = if self.state.doc.scene().entity(id).is_some() {
                    hp_editor::ObjRef::Entity(id)
                } else {
                    hp_editor::ObjRef::Solid(id)
                };
                self.state.doc.select(&[obj], hp_editor::SelectOp::Replace);
            }
            Command::Grid(g) => self.state.settings.edit.grid_size = g,
            Command::ToolOption { key, value } => {
                let i = tool_index(self.state.tool);
                if !self.tools[i].set_option(&mut self.state, &key, &value) {
                    eprintln!("script: tool {:?} has no option {key} = {value}", self.state.tool);
                }
            }
            Command::AssertTabs(n) => {
                let got = self.tabs.len();
                if got != n {
                    eprintln!("script: ASSERTION FAILED: expected {n} open maps, got {got}");
                    std::process::exit(3);
                }
                eprintln!("script: assert ok ({n} open maps)");
            }
            Command::AssertSelected(n) => {
                let got = self.state.doc.selected_objects().len();
                if got != n {
                    eprintln!("script: ASSERTION FAILED: expected {n} selected objects, got {got}");
                    std::process::exit(3);
                }
                eprintln!("script: assert ok ({n} selected)");
            }
            Command::ImportModel { path, confirm, scale } => {
                crate::dispatch::lab::import_model_file(self, ctx, path, confirm, scale);
            }
            Command::ImportModelsBatch(path) => self.pkg.blender.add_batch_inputs(vec![path]),
            Command::MeshToDisp { path, confirm } => crate::dispatch::mesh_disp::script_open(self, path, confirm),
            Command::Theme(theme) => {
                self.state.settings.ui.theme = theme;
                hp_app::theme::apply(ctx, theme, self.state.settings.ui.ui_scale);
            }
            Command::Setting { path, value } => {
                match crate::dispatch::mcp::script_setting(&mut self.state, ctx, &path, &value) {
                    Ok(()) => eprintln!("script: setting {path} = {value}"),
                    Err(e) => eprintln!("script: setting {path}: {e}"),
                }
            }
            Command::WindowSize(w, h) => {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            }
            Command::WindowMaximize(on) => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(on)),
            Command::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            _ => {}
        }
    }
}

impl eframe::App for HammerProApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if let Some(mut config) = frame.wgpu_surface_config() {
            let present_mode = if self.state.settings.render.vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            };
            if config.present_mode != present_mode {
                config.present_mode = present_mode;
                frame.set_wgpu_surface_config(config);
                log::info!("Presentation mode: {present_mode:?}");
            }
            crate::perf_report::note_present_mode(present_mode);
        }
        self.watch_native_failures();
        self.update_crash_context();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.frame(ui, frame)));
        hp_app::native_window::upload_textures(ui.ctx());
        crate::native_crash::frame_finished();
        if let Err(payload) = result {
            self.emergency_save();
            std::panic::resume_unwind(payload);
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.inject_script_input(ctx, raw_input);
        crate::dispatch::mcp::inject_input(self, ctx, raw_input);
        let keep_tabs = self.shell.capturing_shortcut() || self.modal_open();
        self.keys.before_frame(ctx, raw_input, keep_tabs, self.app_capture());
    }

    fn on_exit(&mut self) {
        crate::native_crash::remove_blackbox();
        self.apply_finished_saves(true);
        if self.persist_settings {
            crash::end_session(&Settings::crash_dir(), std::process::id());
        }
        self.save_settings();
        files::flush_sidecar(&mut self.state);
        self.update.spawn_on_exit();
        for (_, parked) in self.tabs.parked_mut() {
            if let Err(e) = parked.sidecar.flush() {
                log::warn!("cannot write the sidecar of {}: {e}", files::doc_display_name(&parked.doc));
            }
        }
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if !self.state.settings.ui.native_frames && hp_app::chrome::transparency_available() {
            return [0.0; 4];
        }
        visuals.panel_fill.to_normalized_gamma_f32()
    }
}

impl Drop for HammerProApp {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.emergency_save();
        }
    }
}

pub const TR: hp_app::i18n::TrTable = &[
    ("dock.detach", "Float panel", "Détacher le panneau"),
    ("dock.collapse", "Collapse this section", "Replier cette section"),
    ("dock.expand", "Expand this section", "Déplier cette section"),
    ("dock.detach_tip", "Show this panel in its own movable, resizable window inside the editor. Other panels remain available. You can also right-click a tab.", "Afficher ce panneau dans sa propre fenêtre déplaçable et redimensionnable dans l'éditeur. Les autres panneaux restent disponibles. Vous pouvez aussi faire un clic droit sur un onglet."),
    ("dock.redock", "Dock panel", "Rattacher le panneau"),
    ("dock.redock_tip", "Return this panel to the side tabs. Closing the floating window also docks it.", "Remettre ce panneau dans les onglets latéraux. Fermer la fenêtre flottante le rattache également."),
    ("dock.textures", "Textures", "Textures"),
    ("dock.entity", "Entity", "Entité"),
    ("dock.models", "Models", "Modèles"),
    ("dock.visgroups", "Visgroups", "Visgroups"),
    ("dock.outliner", "Outliner", "Arborescence"),
    ("menu.compiling", "Compiling...", "Compilation..."),
    ("hollow.thickness", "Wall thickness", "Épaisseur des murs"),
    ("hollow.hint", "Negative values hollow outward.", "Une valeur négative creuse vers l'extérieur."),
    ("app.need_two", "Select at least two objects", "Sélectionnez au moins deux objets"),
    ("app.need_two_solids", "Select at least two brushes", "Sélectionnez au moins deux brushes"),
    ("app.nothing_selected", "Nothing is selected", "Rien n'est sélectionné"),
    ("app.need_solids", "Select one or more brushes first", "Sélectionnez d'abord un ou plusieurs brushes"),
    ("app.paste_failed", "Nothing to paste: {0}", "Rien à coller : {0}"),
    ("app.op_failed", "{0} failed: {1}", "{0} a échoué : {1}"),
    ("app.pointfile_loaded", "Pointfile loaded: {0} points", "Pointfile chargé : {0} points"),
    ("app.pointfile_failed", "Could not read the pointfile: {0}", "Impossible de lire le pointfile : {0}"),
    ("app.pointfile_filter", "Leak pointfile", "Pointfile de fuite"),
    (
        "app.options_in_dock",
        "Tool options are in the right panel.",
        "Les options de l'outil sont dans le panneau de droite.",
    ),
    (
        "app.load_problems_one",
        "Opened {0} with 1 problem. See the console.",
        "{0} ouvert avec 1 problème. Voir la console.",
    ),
    (
        "app.load_problems_many",
        "Opened {0} with {1} problems. See the console.",
        "{0} ouvert avec {1} problèmes. Voir la console.",
    ),
    (
        "app.load_damaged",
        "{0} is damaged: part of the map is missing. It was opened as a new document: use Save as to keep it under another name. Details in the console.",
        "{0} est endommagé : une partie de la map manque. Elle a été ouverte comme un nouveau document : utilisez Enregistrer sous pour la garder sous un autre nom. Détails dans la console.",
    ),
    ("app.title_damaged", "{0} (damaged)", "{0} (endommagé)"),
    (
        "app.load.unterminated",
        "The file ends inside a quoted string: it is truncated or corrupt and part of the map is missing",
        "Le fichier se termine au milieu d'une chaîne entre guillemets : il est tronqué ou corrompu et une partie de la map manque",
    ),
    (
        "app.load.unclosed_one",
        "The file ends with 1 unclosed block: it is truncated and part of the map is missing",
        "Le fichier se termine avec 1 bloc non fermé : il est tronqué et une partie de la map manque",
    ),
    (
        "app.load.unclosed_many",
        "The file ends with {0} unclosed blocks: it is truncated and part of the map is missing",
        "Le fichier se termine avec {0} blocs non fermés : il est tronqué et une partie de la map manque",
    ),
    ("app.load.stray_one", "1 unexpected closing brace was ignored", "1 accolade fermante inattendue a été ignorée"),
    (
        "app.load.stray_many",
        "{0} unexpected closing braces were ignored",
        "{0} accolades fermantes inattendues ont été ignorées",
    ),
    ("app.load.no_value_one", "1 key without a value was ignored", "1 clé sans valeur a été ignorée"),
    ("app.load.no_value_many", "{0} keys without a value were ignored", "{0} clés sans valeur ont été ignorées"),
    (
        "app.load.unreadable_one",
        "1 value could not be read and is kept unchanged (the brush using it is invalid)",
        "1 valeur illisible est conservée telle quelle (le brush qui l'utilise est invalide)",
    ),
    (
        "app.load.unreadable_many",
        "{0} values could not be read and are kept unchanged (the brushes using them are invalid)",
        "{0} valeurs illisibles sont conservées telles quelles (les brushes qui les utilisent sont invalides)",
    ),
    ("app.load.examples", "{0}: {1}", "{0} : {1}"),
    (
        "app.load.no_id_one",
        "1 object had no valid id and got a new one",
        "1 objet n'avait pas d'identifiant valide et en a reçu un nouveau",
    ),
    (
        "app.load.no_id_many",
        "{0} objects had no valid id and got a new one",
        "{0} objets n'avaient pas d'identifiant valide et en ont reçu un nouveau",
    ),
    (
        "app.load.damaged_note",
        "The map was opened as a new document so that saving does not overwrite the damaged file: use Save as",
        "La map a été ouverte comme un nouveau document pour que l'enregistrement n'écrase pas le fichier endommagé : utilisez Enregistrer sous",
    ),
    ("app.imported_one", "Imported 1 object from {0}", "1 objet importé depuis {0}"),
    ("app.imported_many", "Imported {0} objects from {1}", "{0} objets importés depuis {1}"),
    ("app.import_empty", "{0} has no objects to import", "{0} ne contient aucun objet à importer"),
    ("app.import_failed", "Could not import {0}: {1}", "Impossible d'importer {0} : {1}"),
    (
        "app.recovered",
        "Autosave {0} opened. Save to keep it.",
        "Sauvegarde automatique {0} ouverte. Enregistrez pour la conserver.",
    ),
    ("app.recover_open", "Open the autosave", "Ouvrir la sauvegarde automatique"),
    ("app.recover_keep", "Keep the saved map", "Garder la map enregistrée"),
    ("app.recover_detail", "Autosave: {0}", "Sauvegarde automatique : {0}"),
    ("app.autosave_folder", "Open the autosave folder", "Ouvrir le dossier des sauvegardes automatiques"),
    ("app.crash_title", "Hammer Pro closed unexpectedly", "Hammer Pro s'est fermé de façon inattendue"),
    (
        "app.crash_body",
        "A crash report was saved. To report the problem, send this file (or copy its text into your message).",
        "Un rapport de plantage a été enregistré. Pour signaler le problème, envoyez ce fichier (ou copiez son texte dans votre message).",
    ),
    ("app.crash_report_label", "Report file:", "Fichier du rapport :"),
    (
        "app.crash_saved",
        "Your unsaved changes were saved to {0}.",
        "Vos modifications non enregistrées ont été sauvegardées dans {0}.",
    ),
    ("app.crash_open_save", "Open the saved changes", "Ouvrir les modifications sauvegardées"),
    ("app.crash_open_folder", "Show the report file", "Afficher le fichier du rapport"),
    (
        "app.crash_open_folder_tip",
        "Open its folder with the report selected",
        "Ouvre son dossier avec le rapport sélectionné",
    ),
    ("app.crash_copy", "Copy the report", "Copier le rapport"),
    (
        "app.crash_copy_tip",
        "Copy the text of the report, to paste it in a message",
        "Copie le texte du rapport, pour le coller dans un message",
    ),
    ("app.crash_copied", "Report copied to the clipboard.", "Rapport copié dans le presse-papiers."),
    (
        "app.crash_copy_failed",
        "The report file cannot be read (moved or deleted?).",
        "Le fichier du rapport est illisible (déplacé ou supprimé ?).",
    ),
    ("app.gpu_error", "Graphics error (one frame was skipped): {0}", "Erreur graphique (une image a été sautée) : {0}"),
    (
        "app.gpu_errors_more",
        "{0} more graphics errors (see the log file)",
        "{0} autres erreurs graphiques (voir le fichier journal)",
    ),
    (
        "app.gpu_lost",
        "The graphics device was lost ({0}), usually because the graphics card ran out of memory or its driver was reset. Your modified maps were autosaved and Hammer Pro starts the graphics again.",
        "Le périphérique graphique a été perdu ({0}), en général parce que la carte graphique manquait de mémoire ou que son pilote a été réinitialisé. Vos maps modifiées ont été sauvegardées automatiquement et Hammer Pro relance le graphisme.",
    ),
    (
        "app.gpu_recovering",
        "The graphics card stopped answering: Hammer Pro starts the graphics again, the map comes back in a moment.",
        "La carte graphique ne répond plus : Hammer Pro relance le graphisme, la map revient dans un instant.",
    ),
    (
        "app.gpu_recovered",
        "The graphics work again: textures, models and lighting load again. If it happens often, set Settings > Render > Graphics memory to Low.",
        "Le graphisme fonctionne de nouveau : textures, modèles et éclairage se rechargent. Si cela arrive souvent, réglez Paramètres > Rendu > Mémoire graphique sur Faible.",
    ),
    ("app.gpu_lost_title", "Graphics device lost", "Périphérique graphique perdu"),
    (
        "app.gpu_lost_restart",
        "The graphics device was lost ({0}), usually a reset of the graphics driver or a graphics card out of memory. Hammer Pro cannot draw any more and must close. Your modified maps were saved and a crash report was written.

Restart Hammer Pro now? It opens your maps again, with the saved changes.",
        "Le périphérique graphique a été perdu ({0}), en général une réinitialisation du pilote graphique ou une carte graphique sans mémoire libre. Hammer Pro ne peut plus dessiner et doit se fermer. Vos maps modifiées ont été sauvegardées et un rapport de plantage a été écrit.

Relancer Hammer Pro maintenant ? Il rouvre vos maps, avec les modifications sauvegardées.",
    ),
    (
        "app.low_memory",
        "The computer is out of memory: your modified maps were saved to the autosave folder. Close other programs or some tabs before going on.",
        "L'ordinateur n'a plus de mémoire libre : vos maps modifiées ont été sauvegardées dans le dossier des sauvegardes automatiques. Fermez d'autres programmes ou des onglets avant de continuer.",
    ),
    (
        "app.restored_session",
        "Hammer Pro restarted after a graphics device loss: your maps are opened again.",
        "Hammer Pro a redémarré après la perte du périphérique graphique : vos maps sont rouvertes.",
    ),
    ("app.compile_exit_title", "A compile is running", "Une compilation est en cours"),
    (
        "app.compile_exit_body",
        "Quitting stops the compile. Quit anyway?",
        "Quitter arrête la compilation. Quitter quand même ?",
    ),
    ("app.compile_exit_quit", "Stop and quit", "Arrêter et quitter"),
    (
        "app.content_ready",
        "Game content ready: {0} materials, {1} models",
        "Contenu du jeu prêt : {0} matériaux, {1} modèles",
    ),
    ("app.fgd_loaded", "Entity definitions loaded: {0} classes", "Définitions d'entités chargées : {0} classes"),
    ("app.started", "Hammer Pro started in {0} ms", "Hammer Pro a démarré en {0} ms"),
    ("app.map_filter", "Quake style map (Valve 220)", "Map de style Quake (Valve 220)"),
    (
        "app.map_imported",
        "Imported from a .map file (brushes: {0}, entities: {1})",
        "Importé d'un fichier .map (brushes : {0}, entités : {1})",
    ),
    (
        "app.map_skipped",
        "{0} blocks or faces of the .map file could not be used and were skipped",
        "{0} blocs ou faces du fichier .map étaient inutilisables et ont été ignorés",
    ),
    (
        "app.map_save_as",
        "Imported map: Save as to keep it as a VMF",
        "Map importée : utilisez Enregistrer sous pour la garder en VMF",
    ),
    ("app.settings_save_failed", "Could not save the settings: {0}", "Impossible d'enregistrer les paramètres : {0}"),
    (
        "app.sidecar_failed",
        "Could not save the map editor data: {0}",
        "Impossible d'enregistrer les données d'édition de la map : {0}",
    ),
    (
        "app.err.empty_clipboard",
        "the clipboard does not contain map objects",
        "le presse-papiers ne contient aucun objet de map",
    ),
    ("app.err.not_found", "the object no longer exists", "l'objet n'existe plus"),
    ("app.err.group_not_found", "group {0} not found", "groupe {0} introuvable"),
    ("app.err.visgroup_not_found", "visgroup {0} not found", "visgroup {0} introuvable"),
    ("app.err.invalid", "invalid value ({0})", "valeur invalide ({0})"),
    ("app.err.nothing", "nothing to do ({0})", "rien à faire ({0})"),
    ("app.err.busy", "another edit is in progress", "une autre modification est en cours"),
    ("app.err.no_path", "the map has not been saved yet", "la map n'a pas encore été enregistrée"),
];

#[cfg(test)]
mod tests {

    #[test]
    fn binary_table_is_clean() {
        assert!(hp_app::i18n::lint_table(super::TR).is_empty());
    }

    #[test]
    fn russian_covers_the_registered_interface_and_preserves_format_arguments() {
        super::register_all_translations();
        let entries = hp_app::i18n::entries();
        if let Some(path) = std::env::var_os("HP_EXPORT_I18N") {
            std::fs::write(path, serde_json::to_vec_pretty(&entries).expect("translation export"))
                .expect("write translations");
        }
        let arguments = |text: &str| {
            let mut out: Vec<_> = text
                .split('{')
                .skip(1)
                .filter_map(|part| part.split_once('}').and_then(|(index, _)| index.parse::<usize>().ok()))
                .collect();
            out.sort_unstable();
            out
        };
        let mut missing = Vec::new();
        for (key, en, _) in entries {
            if key.starts_with("test.") {
                continue;
            }
            if !hp_app::i18n::has_translation(key, hp_app::i18n::Lang::Ru) {
                missing.push(key);
                continue;
            }
            assert_eq!(arguments(en), arguments(hp_app::i18n::tr_in(key, hp_app::i18n::Lang::Ru)), "{key}");
        }
        assert!(missing.is_empty(), "Missing Russian translations: {missing:?}");
    }

    #[test]
    fn chinese_covers_the_registered_interface_and_preserves_format_arguments() {
        super::register_all_translations();
        let entries = hp_app::i18n::entries();
        let arguments = |text: &str| {
            let mut out: Vec<_> = text
                .split('{')
                .skip(1)
                .filter_map(|part| part.split_once('}').and_then(|(index, _)| index.parse::<usize>().ok()))
                .collect();
            out.sort_unstable();
            out
        };
        let mut missing = Vec::new();
        for (key, en, _) in entries {
            if key.starts_with("test.") {
                continue;
            }
            if !hp_app::i18n::has_translation(key, hp_app::i18n::Lang::Zh) {
                missing.push(key);
                continue;
            }
            assert_eq!(arguments(en), arguments(hp_app::i18n::tr_in(key, hp_app::i18n::Lang::Zh)), "{key}");
        }
        assert!(missing.is_empty(), "Missing Simplified Chinese translations: {missing:?}");
    }

    #[test]
    fn every_text_is_registered_once_without_doubled_words() {
        super::register_all_translations();
        let conflicts = hp_app::i18n::conflicting_keys();
        assert!(conflicts.is_empty(), "keys registered twice with different texts: {conflicts:?}");
        let doubled: Vec<String> = hp_app::i18n::entries()
            .into_iter()
            .filter_map(|(k, en, fr)| {
                hp_app::i18n::doubled_word(en).or_else(|| hp_app::i18n::doubled_word(fr)).map(|w| format!("{k}: {w}"))
            })
            .collect();
        assert!(doubled.is_empty(), "doubled words: {doubled:#?}");
    }

    fn tool_frame(ctx: &egui::Context, tools: &mut [Box<dyn super::Tool>], state: &mut super::AppState) {
        let i = super::tool_index(state.tool);
        state.frame.index += 1;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::Panel::right("hp_dock").show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("hp_tool_panel").show(ui, |ui| tools[i].options_ui(ui, state));
            });
        });
        out.textures_delta.clear();
        let view = hp_app::view::ViewInfo {
            index: 0,
            kind: hp_app::ViewKind::Perspective,
            rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
            cam3d: hp_app::view::Camera3d::default(),
            cam2d: hp_app::view::Camera2d::default(),
            pixels_per_point: 1.0,
            grid: 16.0,
        };
        for view in [view, hp_app::view::ViewInfo { index: 1, kind: hp_app::ViewKind::Top, ..view }] {
            let mut overlay = hp_render::Overlay::default();
            tools[i].overlay(state, &view, &mut overlay);
            let _ = tools[i].retained_overlay_version(state, &view);
            tools[i].retained_overlay(state, &view, &mut overlay);
            let _ = tools[i].cursor(state, &view, view.rect.center());
        }
        let _ = tools[i].status_hint(state);
    }

    fn switch(tools: &mut [Box<dyn super::Tool>], state: &mut super::AppState, id: super::ToolId) {
        if id == state.tool {
            return;
        }
        tools[super::tool_index(state.tool)].deactivate(state);
        super::leave_face_selection(state, id);
        state.tool = id;
        tools[super::tool_index(id)].activate(state);
    }

    fn tool_panel_variants(id: hp_app::ToolId) -> Vec<Vec<(&'static str, &'static str)>> {
        use hp_app::ToolId;
        match id {
            ToolId::Displacement => {
                let mut v = vec![vec![("mode", "select")], vec![("mode", "alpha")], vec![("mode", "tag")]];
                for effect in ["raise", "lower", "smooth", "set", "relax", "slope"] {
                    v.push(vec![("mode", "geometry"), ("effect", effect)]);
                }
                v.push(vec![("mode", "geometry"), ("axis", "custom")]);
                for op in ["push", "carve", "project", "pinch", "grab", "inflate", "flatten", "relax"] {
                    v.push(vec![("mode", "sculpt"), ("sculpt", op)]);
                }
                v
            }
            ToolId::Foliage => ["paint", "erase", "detail_alpha", "detail_face"].map(|m| vec![("mode", m)]).to_vec(),
            _ => vec![Vec::new()],
        }
    }

    fn overflowing_texts(shapes: &[egui::epaint::ClippedShape], right: f32) -> Vec<String> {
        let mut out: Vec<String> = shapes
            .iter()
            .filter_map(|s| {
                let r = s.shape.visual_bounding_rect();
                if !(r.max.x > right + 0.5 && r.max.x < 4000.0) {
                    return None;
                }
                let what = match &s.shape {
                    egui::Shape::Text(t) => t.galley.text().to_owned(),
                    other => format!("{:?}", std::mem::discriminant(other)),
                };
                Some((r.min.y, format!("{what} [{:.0}..{:.0} y{:.0}]", r.min.x, r.max.x, r.min.y)))
            })
            .filter(|(y, _)| *y > 1.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|(y, t)| (y as i64, t))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .map(|(_, t)| t)
            .collect();
        out.truncate(6);
        out
    }

    #[test]
    fn every_tool_panel_fits_a_narrow_dock() {
        use hp_editor::{ObjRef, SelectOp};
        super::register_all_translations();
        let _lang = hp_app::testing::lang_lock();
        let (mut tools, ids) = super::make_tools();
        let mut state = hp_app::testing::test_state();
        state.doc.select(&[ObjRef::Solid(2)], SelectOp::Replace);
        let palette = state.settings.placement.foliage.palette_mut();
        palette.add_model("models/props_foliage/a_rather_long_tree_model_name_01.mdl");
        palette.add_model("models/props/de_inferno/bush01.mdl");
        let mut grew = Vec::new();
        for lang in hp_app::i18n::Lang::ALL {
            hp_app::i18n::set_lang(lang);
            for &id in &ids {
                switch(&mut tools, &mut state, id);
                let i = super::tool_index(id);
                if id == hp_app::ToolId::Displacement {
                    state.doc.select(&[ObjRef::Solid(2)], SelectOp::Replace);
                    tools[i].set_option(&mut state, "create", "3");
                }
                for variant in tool_panel_variants(id) {
                    for (key, value) in &variant {
                        tools[i].set_option(&mut state, key, value);
                    }
                    if !tools[i].wants_side_panel() {
                        continue;
                    }
                    let ctx = egui::Context::default();
                    hp_app::theme::apply(&ctx, hp_app::settings::ThemeChoice::Dark, 1.0);
                    ctx.data_mut(|d| d.insert_temp(hp_app::widgets::open_all_sections_id(), true));
                    let (mut width, mut content, mut right) = (0.0f32, 0.0f32, 0.0f32);
                    let mut shapes = Vec::new();
                    for _ in 0..8 {
                        state.frame.index += 1;
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1600.0))),
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| {
                            let r = egui::Panel::right("hp_test_dock")
                                .resizable(true)
                                .default_size(crate::panel_layout::DOCK_MIN)
                                .min_size(crate::panel_layout::DOCK_MIN)
                                .show(ui, |ui| super::tool_panel(ui, tools[i].as_mut(), &mut state));
                            width = r.response.rect.width();
                            content = r.inner.content_size.x - r.inner.inner_rect.width();
                            right = r.inner.inner_rect.max.x;
                        });
                        out.textures_delta.clear();
                        shapes = out.shapes;
                    }
                    if width > crate::panel_layout::DOCK_MIN + 0.5 || content > 0.5 {
                        grew.push(format!(
                            "{lang:?} {id:?} {variant:?}: panel {width}, content wider by {content}: {:?}",
                            overflowing_texts(&shapes, right)
                        ));
                    }
                }
            }
        }
        hp_app::i18n::set_lang(hp_app::i18n::Lang::En);
        assert!(grew.is_empty(), "tool panels wider than the narrow dock: {grew:#?}");
    }

    #[test]
    fn leaving_the_displacement_tool_drops_its_face_selection_except_for_the_texture_tool() {
        use hp_app::ToolId;
        use hp_editor::{FaceRef, SelectOp};
        super::register_all_translations();
        let (mut tools, _) = super::make_tools();
        let mut state = hp_app::testing::test_state();
        let top = FaceRef::new(2, 0);
        assert!(state.doc.create_displacements(&[top], 2).is_ok_and(|n| n > 0));
        switch(&mut tools, &mut state, ToolId::Displacement);
        state.doc.select_faces(&[top], SelectOp::Replace);
        switch(&mut tools, &mut state, ToolId::Select);
        assert!(state.doc.selected_faces().is_empty(), "no displacement stays tinted after the tool is left");
        switch(&mut tools, &mut state, ToolId::Displacement);
        state.doc.select_faces(&[top], SelectOp::Replace);
        switch(&mut tools, &mut state, ToolId::Texture);
        assert_eq!(state.doc.selected_faces(), vec![top], "the texture tool edits the same faces, as in Hammer");
        switch(&mut tools, &mut state, ToolId::Block);
        assert!(state.doc.selected_faces().is_empty());
    }

    #[test]
    fn every_tool_switches_with_the_uv_editor_in_its_window() {
        use hp_app::ToolId;
        use hp_editor::{ObjRef, SelectOp};
        super::register_all_translations();
        let (mut tools, ids) = super::make_tools();
        assert!(ids.contains(&ToolId::Texture) && ids.contains(&ToolId::Displacement));
        let mut state = hp_app::testing::test_state();
        let ctx = egui::Context::default();
        state.doc.select(&[ObjRef::Solid(2)], SelectOp::Replace);
        switch(&mut tools, &mut state, ToolId::Texture);
        assert!(!state.doc.selected_faces().is_empty(), "the solid's faces are selected");
        let texture = super::tool_index(ToolId::Texture);
        for round in 0..4 {
            assert!(tools[texture].set_option(&mut state, "uv_place", "window"));
            for _ in 0..3 {
                tool_frame(&ctx, &mut tools, &mut state);
            }
            for &id in &ids {
                switch(&mut tools, &mut state, id);
                if id == ToolId::Displacement && round % 2 == 1 {
                    state.doc.select(&[ObjRef::Solid(2)], SelectOp::Replace);
                    tools[super::tool_index(id)].set_option(&mut state, "create", "3");
                }
                for _ in 0..3 {
                    tool_frame(&ctx, &mut tools, &mut state);
                }
                let _ = tools[super::tool_index(id)].cancel(&mut state);
                tool_frame(&ctx, &mut tools, &mut state);
                switch(&mut tools, &mut state, ToolId::Texture);
                tool_frame(&ctx, &mut tools, &mut state);
            }
            match round {
                0 => {
                    let faces = state.doc.selected_faces();
                    let _ = state.doc.create_displacements(&faces, 2);
                }
                1 => {
                    state.doc.undo();
                    state.doc.undo();
                    state.doc.redo();
                }
                _ => state.doc = hp_editor::Document::default(),
            }
            tool_frame(&ctx, &mut tools, &mut state);
        }
        assert!(tools[texture].set_option(&mut state, "uv_place", "panel"));
        tool_frame(&ctx, &mut tools, &mut state);
        switch(&mut tools, &mut state, ToolId::Displacement);
        tool_frame(&ctx, &mut tools, &mut state);
    }

    #[test]
    fn french_punctuation_has_a_space() {
        for &(key, _, fr) in super::TR {
            for (i, c) in fr.char_indices() {
                if matches!(c, ':' | '?' | '!') && i > 0 {
                    let before = fr[..i].chars().last();
                    assert!(before.is_some_and(char::is_whitespace), "{key}: {fr}");
                }
            }
        }
    }
}
