//! État global, navigation, import asynchrone, toasts, raccourcis, persistance.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, Context, FontId, Frame, Id, Layout, Margin, Order, Rect,
    RichText, Rounding, Sense, Stroke, Ui,
};

use formetric_core::history::{data_dir, History, HistoryEntry};
use formetric_core::model::{self, LoadedModel};
use formetric_core::settings::Settings;
use formetric_core::{demo, report};

use crate::icons::{self, Icon};
use crate::theme::*;
use crate::viewport::render::{self, DisplayData};
use crate::viewport::ViewportState;
use crate::views;
use crate::widgets::{self, BtnKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Import,
    Viewer,
    Analysis,
    History,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Accueil",
            Page::Import => "Importer un fichier",
            Page::Viewer => "Visualisation 3D",
            Page::Analysis => "Analyse dimensionnelle",
            Page::History => "Historique",
            Page::Settings => "Paramètres",
        }
    }
    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Vos fichiers 3D, compris en un instant",
            Page::Import => "STL et STEP — glissez-déposez ou parcourez",
            Page::Viewer => "Explorez votre modèle sous tous les angles",
            Page::Analysis => "Des mesures claires, avec leur fiabilité",
            Page::History => "Retrouvez vos analyses précédentes",
            Page::Settings => "Réglages simples, options avancées masquées",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::Import => Icon::Upload,
            Page::Viewer => Icon::Cube,
            Page::Analysis => Icon::Ruler,
            Page::History => Icon::History,
            Page::Settings => Icon::Settings,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Recent,
    Oldest,
    Name,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfirmKind {
    ClearHistory,
    ResetApp,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Success,
    Info,
    Warn,
    Error,
}

impl ToastKind {
    fn color(self) -> Color32 {
        match self {
            ToastKind::Success => GREEN,
            ToastKind::Info => BLUE,
            ToastKind::Warn => AMBER,
            ToastKind::Error => RED,
        }
    }
    fn icon(self) -> Icon {
        match self {
            ToastKind::Success => Icon::Check,
            ToastKind::Info => Icon::Info,
            ToastKind::Warn => Icon::Alert,
            ToastKind::Error => Icon::Alert,
        }
    }
}

#[derive(Clone)]
pub enum ToastAction {
    UndoHistory(HistoryEntry),
    OpenFolder(PathBuf),
}

#[derive(Clone)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub msg: String,
    pub action: Option<(String, ToastAction)>,
    pub born: f64,
    pub ttl: f64,
}

pub enum ImportMsg {
    Progress(f32, String),
    Done(Box<LoadedModel>, Box<DisplayData>),
    Failed(formetric_core::Error),
    Cancelled,
}

pub struct ImportJob {
    pub rx: Receiver<ImportMsg>,
    pub cancel: Arc<AtomicBool>,
    pub path: PathBuf,
    pub progress: f32,
    pub stage: String,
}

pub struct AnalyzerApp {
    pub page: Page,
    pub clock: f64,
    pub model: Option<LoadedModel>,
    pub display: Option<DisplayData>,
    pub viewport: ViewportState,
    pub hero: DisplayData,
    pub history: History,
    pub settings: Settings,
    pub job: Option<ImportJob>,
    pub last_error: Option<(PathBuf, String, String)>,
    pub toasts: Vec<Toast>,
    toast_seq: u64,
    pub search: String,
    pub sort: SortMode,
    pub confirm: Option<ConfirmKind>,
    pub measure_anim: f64,
    fade_reset: bool,
}

impl AnalyzerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply(&cc.egui_ctx);
        let (history, hw) = History::load_default();
        let (settings, sw) = Settings::load_default();
        let hero = render::prepare(
            &formetric_core::model::Geometry::Mesh(demo::mesh(demo::DemoKind::Gear)),
            20_000,
        );
        let mut app = Self {
            page: Page::Home,
            clock: 0.0,
            model: None,
            display: None,
            viewport: ViewportState::default(),
            hero,
            history,
            settings,
            job: None,
            last_error: None,
            toasts: vec![],
            toast_seq: 0,
            search: String::new(),
            sort: SortMode::Recent,
            confirm: None,
            measure_anim: -10.0,
            fade_reset: false,
        };
        if let Some(w) = hw {
            app.toast(ToastKind::Warn, w);
        }
        if let Some(w) = sw {
            app.toast(ToastKind::Warn, w);
        }
        app
    }

    pub fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.confirm = None;
            self.fade_reset = true;
        }
    }

    pub fn toast(&mut self, kind: ToastKind, msg: impl Into<String>) {
        self.push_toast(kind, msg, None, 3.5);
    }

    pub fn push_toast(
        &mut self,
        kind: ToastKind,
        msg: impl Into<String>,
        action: Option<(String, ToastAction)>,
        ttl: f64,
    ) {
        self.toast_seq += 1;
        self.toasts.push(Toast {
            id: self.toast_seq,
            kind,
            msg: msg.into(),
            action,
            born: self.clock,
            ttl,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn save_settings(&mut self) {
        if let Err(e) = self.settings.save() {
            self.toast(ToastKind::Warn, format!("Réglages non enregistrés : {}", e));
        }
    }

    pub fn save_history(&mut self) {
        if let Err(e) = self.history.save() {
            self.toast(
                ToastKind::Warn,
                format!("Historique non enregistré : {}", e),
            );
        }
    }

    pub fn browse(&mut self) {
        if self.job.is_some() {
            self.toast(ToastKind::Info, "Un import est déjà en cours.");
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Choisir un fichier 3D")
            .add_filter("Fichiers 3D (STL, STEP)", &["stl", "step", "stp"])
            .add_filter("STL", &["stl"])
            .add_filter("STEP", &["step", "stp"])
            .pick_file()
        {
            self.start_import(path);
            self.go(Page::Import);
        }
    }

    pub fn load_demo(&mut self, kind: demo::DemoKind) {
        if self.job.is_some() {
            self.toast(ToastKind::Info, "Un import est déjà en cours.");
            return;
        }
        match demo::ensure_file(&data_dir(), kind) {
            Ok(path) => {
                self.start_import(path);
                self.go(Page::Import);
            }
            Err(e) => self.toast(ToastKind::Error, format!("Démo indisponible : {}", e)),
        }
    }

    pub fn start_import(&mut self, path: PathBuf) {
        if self.job.is_some() {
            self.toast(
                ToastKind::Info,
                "Un import est déjà en cours — patientez ou annulez-le.",
            );
            return;
        }
        self.last_error = None;
        let (tx, rx): (Sender<ImportMsg>, Receiver<ImportMsg>) = std::sync::mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel2 = cancel.clone();
        let unit = self.settings.assumed_unit;
        let weld = self.settings.weld_rel();
        let budget = self.settings.display_budget as usize;
        let p = path.clone();
        std::thread::spawn(move || {
            let mut progress = |f: f32, stage: &str| -> bool {
                if cancel2.load(Ordering::Relaxed) {
                    return false;
                }
                let _ = tx.send(ImportMsg::Progress(f, stage.to_string()));
                true
            };
            match model::load(&p, unit, weld, &mut progress) {
                Ok(m) => {
                    let _ = tx.send(ImportMsg::Progress(
                        0.94,
                        "Préparation de l'affichage…".into(),
                    ));
                    let disp = render::prepare(&m.geometry, budget);
                    let _ = tx.send(ImportMsg::Done(Box::new(m), Box::new(disp)));
                }
                Err(formetric_core::Error::Cancelled) => {
                    let _ = tx.send(ImportMsg::Cancelled);
                }
                Err(e) => {
                    let _ = tx.send(ImportMsg::Failed(e));
                }
            }
        });
        self.job = Some(ImportJob {
            rx,
            cancel,
            path,
            progress: 0.0,
            stage: "Démarrage…".into(),
        });
    }

    pub fn cancel_import(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn install_model(&mut self, m: LoadedModel, d: DisplayData) {
        let name = m.info.name.clone();
        let detail = match &d.kind {
            render::DisplayKind::Mesh { .. } => format!(
                "{} triangles",
                formetric_core::units::fmt_num(d.total_tris as f64, 0)
            ),
            render::DisplayKind::Points { total, .. } => format!(
                "structure + {} points",
                formetric_core::units::fmt_num(*total as f64, 0)
            ),
        };
        self.viewport.set_model(&d, &self.settings);
        self.model = Some(m);
        self.display = Some(d);
        self.history.record(self.model.as_ref().unwrap());
        self.save_history();
        self.measure_anim = self.clock;
        self.go(Page::Viewer);
        self.toast(
            ToastKind::Success,
            format!("Import réussi : {} — {}", name, detail),
        );
    }

    pub fn rebuild_display(&mut self) {
        if let Some(m) = &self.model {
            let d = render::prepare(&m.geometry, self.settings.display_budget as usize);
            self.display = Some(d);
        }
    }

    pub fn export_report(&mut self) {
        let Some(m) = &self.model else { return };
        let stem = m
            .info
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("modele");
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Enregistrer le rapport")
            .set_file_name(format!("{}_rapport.md", stem))
            .add_filter("Rapport Markdown", &["md"])
            .save_file()
        {
            match std::fs::write(&path, report::markdown(m)) {
                Ok(_) => self.push_toast(
                    ToastKind::Success,
                    "Rapport enregistré.",
                    Some((
                        "Ouvrir le dossier".into(),
                        ToastAction::OpenFolder(
                            path.parent()
                                .map(|p| p.to_path_buf())
                                .unwrap_or_else(data_dir),
                        ),
                    )),
                    5.0,
                ),
                Err(e) => self.toast(ToastKind::Error, format!("Écriture impossible : {}", e)),
            }
        }
    }

    pub fn export_json(&mut self) {
        let Some(m) = &self.model else { return };
        let stem = m
            .info
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("modele");
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Exporter les données")
            .set_file_name(format!("{}_analyse.json", stem))
            .add_filter("Données JSON", &["json"])
            .save_file()
        {
            match std::fs::write(&path, report::json(m)) {
                Ok(_) => self.push_toast(
                    ToastKind::Success,
                    "Données JSON exportées.",
                    Some((
                        "Ouvrir le dossier".into(),
                        ToastAction::OpenFolder(
                            path.parent()
                                .map(|p| p.to_path_buf())
                                .unwrap_or_else(data_dir),
                        ),
                    )),
                    5.0,
                ),
                Err(e) => self.toast(ToastKind::Error, format!("Écriture impossible : {}", e)),
            }
        }
    }

    pub fn export_svg(&mut self) {
        let (Some(m), Some(d)) = (&self.model, &self.display) else {
            return;
        };
        let opts = self.viewport.opts_for(m);
        let svg = render::export_svg(&self.viewport.cur, d, &opts, &m.info.name);
        let stem = m
            .info
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("modele");
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Exporter la vue")
            .set_file_name(format!("{}_vue.svg", stem))
            .add_filter("Image vectorielle SVG", &["svg"])
            .save_file()
        {
            match std::fs::write(&path, svg) {
                Ok(_) => self.push_toast(
                    ToastKind::Success,
                    "Vue SVG exportée (état courant de la caméra).",
                    Some((
                        "Ouvrir le dossier".into(),
                        ToastAction::OpenFolder(
                            path.parent()
                                .map(|p| p.to_path_buf())
                                .unwrap_or_else(data_dir),
                        ),
                    )),
                    5.0,
                ),
                Err(e) => self.toast(ToastKind::Error, format!("Écriture impossible : {}", e)),
            }
        }
    }

    pub fn copy_summary(&mut self, ctx: &Context) {
        if let Some(m) = &self.model {
            ctx.copy_text(report::summary_text(m));
            self.toast(ToastKind::Success, "Résumé copié dans le presse-papiers.");
        }
    }

    pub fn remove_history(&mut self, id: &str) {
        if let Some(e) = self.history.remove(id) {
            self.save_history();
            self.push_toast(
                ToastKind::Info,
                format!("« {} » retiré de l'historique.", e.name),
                Some(("Annuler".into(), ToastAction::UndoHistory(e))),
                6.0,
            );
        }
    }

    pub fn open_folder(path: &std::path::Path) -> std::io::Result<()> {
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer").arg(path).spawn()?;
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open").arg(path).spawn()?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            std::process::Command::new("xdg-open").arg(path).spawn()?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Boucle principale
    // ------------------------------------------------------------------

    fn poll_job(&mut self) {
        enum Outcome {
            Done(Box<LoadedModel>, Box<DisplayData>),
            Failed(formetric_core::Error),
            Cancelled,
        }
        let mut outcome = None;
        if let Some(job) = self.job.as_mut() {
            while let Ok(msg) = job.rx.try_recv() {
                match msg {
                    ImportMsg::Progress(p, s) => {
                        job.progress = p;
                        job.stage = s;
                    }
                    ImportMsg::Done(m, d) => {
                        outcome = Some(Outcome::Done(m, d));
                        break;
                    }
                    ImportMsg::Failed(e) => {
                        outcome = Some(Outcome::Failed(e));
                        break;
                    }
                    ImportMsg::Cancelled => {
                        outcome = Some(Outcome::Cancelled);
                        break;
                    }
                }
            }
        }
        if let Some(o) = outcome {
            let path = self
                .job
                .as_ref()
                .map(|j| j.path.clone())
                .unwrap_or_default();
            self.job = None;
            match o {
                Outcome::Done(m, d) => self.install_model(*m, *d),
                Outcome::Failed(e) => {
                    let msg = e.to_string();
                    let conseil = e.conseil().to_string();
                    self.last_error = Some((path, msg.clone(), conseil));
                    self.toast(ToastKind::Error, msg);
                }
                Outcome::Cancelled => self.toast(ToastKind::Info, "Import annulé."),
            }
        }
    }

    fn handle_input(&mut self, ctx: &Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            if dropped.len() > 1 {
                self.toast(
                    ToastKind::Info,
                    "Un fichier à la fois dans cette version — le premier a été importé.",
                );
            }
            if let Some(p) = dropped[0].path.clone() {
                self.start_import(p);
                self.go(Page::Import);
            } else {
                self.toast(
                    ToastKind::Warn,
                    "Fichier déposé sans chemin d'accès — utilisez « Parcourir ».",
                );
            }
        }
        let (ctrl_o, key_r, key_f) = ctx.input(|i| {
            (
                i.modifiers.ctrl && i.key_pressed(egui::Key::O),
                i.key_pressed(egui::Key::R),
                i.key_pressed(egui::Key::F),
            )
        });
        if ctrl_o {
            self.browse();
        }
        if self.page == Page::Viewer && self.model.is_some() {
            if key_r {
                self.viewport.reset();
            }
            if key_f {
                self.viewport.fit();
            }
        }
    }

    fn sidebar(&mut self, ctx: &Context) {
        egui::SidePanel::left("nav")
            .exact_width(224.0)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(SIDEBAR_BG)
                    .inner_margin(Margin::symmetric(14.0, 18.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    icons::tile(ui, 38.0, Icon::Cube, TEAL);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new("Formetric").size(16.0).strong().color(TEXT));
                        ui.label(
                            RichText::new("Analyse de modèles 3D")
                                .size(10.5)
                                .color(TEXT_3),
                        );
                    });
                });
                ui.add_space(22.0);
                widgets::overline(ui, "Navigation");
                ui.add_space(6.0);
                let pages = [
                    Page::Home,
                    Page::Import,
                    Page::Viewer,
                    Page::Analysis,
                    Page::History,
                    Page::Settings,
                ];
                for p in pages {
                    let w = ui.available_width();
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 42.0), Sense::click());
                    if resp.clicked() {
                        self.go(p);
                    }
                    let active = self.page == p;
                    let painter = ui.painter();
                    if active {
                        painter.rect_filled(rect, Rounding::same(10.0), alpha(TEAL, 24));
                        painter.rect_filled(
                            Rect::from_min_size(
                                rect.left_center() + vec2(0.0, -11.0),
                                vec2(3.0, 22.0),
                            ),
                            Rounding::same(2.0),
                            TEAL,
                        );
                    } else if resp.hovered() {
                        painter.rect_filled(rect, Rounding::same(10.0), alpha(TEXT, 8));
                    }
                    let ic = if active {
                        TEAL
                    } else if resp.hovered() {
                        TEXT
                    } else {
                        TEXT_2
                    };
                    icons::paint(
                        painter,
                        Rect::from_min_size(
                            rect.left_center() + vec2(12.0, -9.0),
                            vec2(18.0, 18.0),
                        ),
                        p.icon(),
                        ic,
                        1.7,
                    );
                    painter.text(
                        rect.left_center() + vec2(42.0, 0.0),
                        Align2::LEFT_CENTER,
                        p.title(),
                        FontId::proportional(13.5),
                        if active { TEXT } else { TEXT_2 },
                    );
                    if p == Page::History && !self.history.entries.is_empty() {
                        let n = format!("{}", self.history.entries.len());
                        let c = rect.right_center() - vec2(22.0, 0.0);
                        painter.circle_filled(c, 10.0, alpha(BLUE, 40));
                        painter.text(
                            c,
                            Align2::CENTER_CENTER,
                            n,
                            FontId::proportional(10.5),
                            BLUE,
                        );
                    }
                    ui.add_space(2.0);
                }
                ui.with_layout(Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.5, GREEN);
                        ui.label(RichText::new("Moteur 100 % Rust").size(11.0).color(TEXT_2));
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                    .size(10.5)
                                    .color(TEXT_3),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    let open_viewer = if let Some(m) = &self.model {
                        let w = ui.available_width();
                        let (rect, resp) = ui.allocate_exact_size(vec2(w, 52.0), Sense::click());
                        ui.painter().rect_filled(
                            rect,
                            Rounding::same(10.0),
                            if resp.hovered() { SURFACE_2 } else { SURFACE },
                        );
                        ui.painter().rect_stroke(
                            rect,
                            Rounding::same(10.0),
                            Stroke::new(1.0_f32, BORDER_SOFT),
                        );
                        let fc = format_color(m.info.format);
                        icons::paint(
                            ui.painter(),
                            Rect::from_min_size(
                                rect.left_center() + vec2(10.0, -8.0),
                                vec2(16.0, 16.0),
                            ),
                            Icon::Cube,
                            fc,
                            1.7,
                        );
                        ui.painter().text(
                            rect.left_center() + vec2(34.0, -8.0),
                            Align2::LEFT_CENTER,
                            widgets::ellipsize(&m.info.name, 18),
                            FontId::proportional(12.0),
                            TEXT,
                        );
                        ui.painter().text(
                            rect.left_center() + vec2(34.0, 9.0),
                            Align2::LEFT_CENTER,
                            format!("{} · chargé", m.info.format.label()),
                            FontId::proportional(10.5),
                            fc,
                        );
                        ui.add_space(8.0);
                        resp.clicked()
                    } else {
                        false
                    };
                    if open_viewer {
                        self.go(Page::Viewer);
                    }
                    ui.separator();
                });
            });
    }

    fn topbar(&mut self, ctx: &Context) {
        let ir = egui::TopBottomPanel::top("top")
            .exact_height(64.0)
            .frame(
                Frame::none()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(24.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new(self.page.title())
                                .size(17.0)
                                .strong()
                                .color(TEXT),
                        );
                        ui.label(RichText::new(self.page.subtitle()).size(11.5).color(TEXT_3));
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(
                            ui,
                            "Nouvelle analyse",
                            Some(Icon::Plus),
                            BtnKind::Primary,
                        )
                        .clicked()
                        {
                            self.go(Page::Import);
                        }
                        if let Some(job) = &self.job {
                            ui.add(egui::Spinner::new().size(16.0).color(TEAL));
                            ui.label(
                                RichText::new(format!("{:.0} %", job.progress * 100.0))
                                    .monospace()
                                    .size(12.0)
                                    .color(TEAL),
                            );
                        } else if let Some(m) = &self.model {
                            if widgets::button(
                                ui,
                                &widgets::ellipsize(&m.info.name, 22),
                                Some(Icon::Cube),
                                BtnKind::Ghost,
                            )
                            .clicked()
                            {
                                self.go(Page::Viewer);
                            }
                        }
                    });
                });
            });
        let r = ir.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            Id::new("topline"),
        ))
        .line_segment(
            [r.left_bottom(), r.right_bottom()],
            Stroke::new(1.0_f32, BORDER_SOFT),
        );
    }

    fn toasts_ui(&mut self, ctx: &Context) {
        let now = self.clock;
        self.toasts.retain(|t| now - t.born < t.ttl);
        let screen = ctx.screen_rect();
        let mut actions: Vec<(u64, Option<ToastAction>)> = Vec::new();
        for (idx, t) in self.toasts.iter().rev().enumerate().take(3) {
            let age = (now - t.born) as f32;
            let remain = (t.ttl - (now - t.born)) as f32;
            let a_in = (age / 0.25).min(1.0);
            let a_out = (remain / 0.3).min(1.0);
            let a = a_in.min(a_out).clamp(0.0, 1.0);
            let pos = pos2(
                screen.right() - 380.0 + (1.0 - a_in) * 30.0,
                screen.bottom() - 20.0 - (idx as f32 + 1.0) * 78.0,
            );
            let t = t.clone();
            egui::Area::new(Id::new(("toast", t.id)))
                .order(Order::Foreground)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    ui.set_opacity(a);
                    Frame::none()
                        .fill(SURFACE_2)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::symmetric(12.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(344.0);
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                                icons::paint(ui.painter(), r, t.kind.icon(), t.kind.color(), 1.8);
                                ui.vertical(|ui| {
                                    ui.set_max_width(230.0);
                                    ui.label(RichText::new(&t.msg).size(12.5).color(TEXT));
                                    if let Some((label, action)) = &t.action {
                                        if widgets::button(ui, label, None, BtnKind::Ghost)
                                            .clicked()
                                        {
                                            actions.push((t.id, Some(action.clone())));
                                        }
                                    }
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if widgets::icon_button(ui, Icon::X, "Fermer", false).clicked()
                                    {
                                        actions.push((t.id, None));
                                    }
                                });
                            });
                        });
                });
        }
        for (id, action) in actions {
            self.toasts.retain(|t| t.id != id);
            match action {
                Some(ToastAction::UndoHistory(e)) => {
                    self.history.restore(e);
                    self.save_history();
                    self.toast(ToastKind::Success, "Analyse restaurée dans l'historique.");
                }
                Some(ToastAction::OpenFolder(p)) if Self::open_folder(&p).is_err() => {
                    self.toast(ToastKind::Warn, "Impossible d'ouvrir le dossier.");
                }
                Some(ToastAction::OpenFolder(_)) => {}
                None => {}
            }
        }
    }
}

impl ViewportState {
    /// Options de rendu pour l'export (même état que le viewport).
    pub fn opts_for(&self, model: &LoadedModel) -> render::RenderOpts {
        let a = &model.analysis;
        render::RenderOpts {
            mode: self.mode,
            grid: self.grid,
            axes: self.axes,
            dims: self.dims,
            light_az: self.light_az,
            intensity: self.intensity,
            dim_labels: Some([
                format!("L {}", report::dim_display(&a.dims[0], a.unit)),
                format!("l {}", report::dim_display(&a.dims[1], a.unit)),
                format!("H {}", report::dim_display(&a.dims[2], a.unit)),
            ]),
        }
    }
}

impl eframe::App for AnalyzerApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.clock = ctx.input(|i| i.time);
        self.poll_job();
        self.handle_input(ctx);
        self.sidebar(ctx);
        self.topbar(ctx);

        let fade_id = Id::new(("pagefade", self.page as u8));
        if self.fade_reset {
            ctx.animate_value_with_time(fade_id, 0.0, 0.0);
            self.fade_reset = false;
        }
        let dur = if self.settings.animations { 0.22 } else { 0.0 };
        let t = ctx.animate_value_with_time(fade_id, 1.0, dur);

        egui::CentralPanel::default()
            .frame(Frame::none().fill(BG).inner_margin(Margin::same(24.0)))
            .show(ctx, |ui| {
                ui.set_opacity(t.clamp(0.0, 1.0));
                ui.add_space((1.0 - t) * 8.0);
                match self.page {
                    Page::Home => views::home::show(self, ui),
                    Page::Import => views::import::show(self, ui),
                    Page::Viewer => views::viewer::show(self, ui),
                    Page::Analysis => views::analysis::show(self, ui),
                    Page::History => views::history::show(self, ui),
                    Page::Settings => views::settings::show(self, ui),
                }
            });

        self.toasts_ui(ctx);

        let animating =
            t < 0.999 || (self.page == Page::Analysis && self.clock - self.measure_anim < 0.8);
        if self.page == Page::Viewer
            || self.page == Page::Home
            || self.job.is_some()
            || !self.toasts.is_empty()
            || animating
        {
            ctx.request_repaint();
        }
    }
}

/// Utilitaire partagé par les vues : date conviviale.
pub fn friendly_date(ts: i64) -> String {
    use chrono::{Local, TimeZone};
    let Some(dt) = Local.timestamp_opt(ts, 0).single() else {
        return "—".into();
    };
    let today = Local::now().date_naive();
    let d = dt.date_naive();
    if d == today {
        format!("Aujourd'hui {}", dt.format("%H:%M"))
    } else if today.pred_opt() == Some(d) {
        format!("Hier {}", dt.format("%H:%M"))
    } else {
        dt.format("%d/%m/%Y").to_string()
    }
}

pub fn scroll(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, add);
}
