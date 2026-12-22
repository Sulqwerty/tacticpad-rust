#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{Engine as _, engine::general_purpose::STANDARD};
use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use image::GenericImageView;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, time::Duration, time::Instant};

const STARTERS: usize = 11;
const RESERVES: usize = 7;

fn main() -> eframe::Result<()> {
    let icon_image = image::load_from_memory(include_bytes!("../assets/tacticpad-icon.png"))
        .expect("embedded application icon is a valid PNG")
        .into_rgba8();
    let (icon_width, icon_height) = icon_image.dimensions();
    let icon = egui::IconData {
        rgba: icon_image.into_raw(),
        width: icon_width,
        height: icon_height,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1500.0, 930.0])
            .with_min_inner_size([1120.0, 720.0])
            .with_icon(icon),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "TacticPad Rust",
        options,
        Box::new(|cc| {
            configure_theme(&cc.egui_ctx);
            Ok(Box::new(TacticPadApp::default()))
        }),
    )
}

fn configure_theme(ctx: &egui::Context) {
    let plum = Color32::from_rgb(37, 18, 53);
    let panel = Color32::from_rgb(31, 25, 39);
    let control = Color32::from_rgb(54, 43, 63);
    let edge = Color32::from_rgb(92, 73, 104);
    let text = Color32::from_rgb(245, 241, 248);
    let magenta = Color32::from_rgb(205, 0, 164);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = plum;
    visuals.window_fill = panel;
    visuals.faint_bg_color = Color32::from_rgb(45, 34, 53);
    visuals.extreme_bg_color = Color32::from_rgb(24, 20, 30);
    visuals.hyperlink_color = Color32::from_rgb(239, 90, 202);
    visuals.selection.bg_fill = magenta;
    visuals.selection.stroke = Stroke::new(1.0, Color32::from_rgb(255, 105, 220));

    visuals.widgets.noninteractive.bg_fill = panel;
    visuals.widgets.noninteractive.weak_bg_fill = panel;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, edge);
    visuals.widgets.inactive.bg_fill = control;
    visuals.widgets.inactive.weak_bg_fill = control;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, edge);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(82, 56, 93);
    visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, Color32::from_rgb(193, 111, 188));
    visuals.widgets.active.bg_fill = Color32::from_rgb(116, 28, 103);
    visuals.widgets.active.weak_bg_fill = visuals.widgets.active.bg_fill;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, Color32::from_rgb(255, 105, 220));
    visuals.widgets.open.bg_fill = Color32::from_rgb(61, 44, 70);
    visuals.widgets.open.weak_bg_fill = visuals.widgets.open.bg_fill;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, text);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, edge);

    ctx.set_visuals(visuals);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_style_of(egui::Theme::Dark, style);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Select,
    Arrow,
    Pen,
    Text,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    fn from_screen(rect: Rect, pos: Pos2) -> Self {
        Self {
            x: ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0),
            y: ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0),
        }
    }

    fn to_screen(self, rect: Rect) -> Pos2 {
        Pos2::new(
            rect.left() + self.x.clamp(0.0, 1.0) * rect.width(),
            rect.top() + self.y.clamp(0.0, 1.0) * rect.height(),
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Player {
    name: String,
    number: u8,
    position: Point,
    #[serde(default)]
    card: CardStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum CardStatus {
    #[default]
    None,
    Yellow,
    Red,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum TokenShape {
    #[default]
    Circle,
    Jersey,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Team {
    name: String,
    coach: String,
    formation: String,
    color: [u8; 4],
    #[serde(default = "default_number_color")]
    number_color: [u8; 4],
    /// Base64-encoded PNG or JPEG bytes, embedded so a project stays portable.
    logo: Option<String>,
    players: Vec<Player>,
    reserves: Vec<Player>,
}

impl Team {
    fn new(side: usize) -> Self {
        let tag = if side == 0 { "A" } else { "B" };
        let color = if side == 0 {
            [52, 152, 219, 255]
        } else {
            [231, 76, 60, 255]
        };
        Self {
            name: format!("Team {tag}"),
            coach: String::new(),
            formation: "4-3-3".to_owned(),
            color,
            number_color: default_number_color(),
            logo: None,
            players: (0..STARTERS)
                .map(|index| Player {
                    name: format!("Player {}", index + 1),
                    number: (index + 1) as u8,
                    position: default_position(side, index),
                    card: CardStatus::None,
                })
                .collect(),
            reserves: (0..RESERVES)
                .map(|index| Player {
                    name: format!("Reserve {}", index + 1),
                    number: (index + 12) as u8,
                    position: Point { x: 0.5, y: 0.5 },
                    card: CardStatus::None,
                })
                .collect(),
        }
    }

    fn empty(side: usize) -> Self {
        let mut team = Self::new(side);
        team.name.clear();
        team.coach.clear();
        team.formation.clear();
        team.logo = None;
        for player in &mut team.players {
            player.name.clear();
        }
        for player in &mut team.reserves {
            player.name.clear();
        }
        team
    }
}

fn default_position(side: usize, index: usize) -> Point {
    const HOME: [(f32, f32); STARTERS] = [
        (0.08, 0.50),
        (0.25, 0.18),
        (0.25, 0.39),
        (0.25, 0.61),
        (0.25, 0.82),
        (0.45, 0.22),
        (0.45, 0.50),
        (0.45, 0.78),
        (0.68, 0.22),
        (0.68, 0.50),
        (0.68, 0.78),
    ];
    let (x, y) = HOME[index.min(STARTERS - 1)];
    Point {
        x: if side == 0 { x } else { 1.0 - x },
        y,
    }
}

fn default_number_color() -> [u8; 4] {
    Color32::WHITE.to_array()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MatchInfo {
    date: String,
    time: String,
    stadium: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum MarkKind {
    Arrow,
    Pen,
    Text,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Mark {
    kind: MarkKind,
    points: Vec<Point>,
    text: String,
    color: [u8; 4],
    width: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Project {
    format_version: u32,
    match_info: MatchInfo,
    teams: [Team; 2],
    #[serde(default)]
    token_shape: TokenShape,
    field_color: [u8; 4],
    mark_color: [u8; 4],
    marks: Vec<Mark>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: 1,
            match_info: MatchInfo {
                date: String::new(),
                time: String::new(),
                stadium: String::new(),
            },
            teams: [Team::new(0), Team::new(1)],
            token_shape: TokenShape::Circle,
            field_color: [0, 129, 68, 255],
            mark_color: [248, 250, 252, 255],
            marks: Vec::new(),
        }
    }
}

fn positions_from_project(project: &Project) -> [Vec<Point>; 2] {
    std::array::from_fn(|side| {
        project.teams[side]
            .players
            .iter()
            .map(|player| player.position)
            .collect()
    })
}

#[derive(Clone, Copy)]
enum PendingDialog {
    ClearTeam(usize),
    ClearMarks,
}

#[derive(Clone, Copy)]
enum TeamAction {
    None,
    Apply,
    Demo,
    Clear,
    Logo,
    Substitute(usize, usize),
}

#[derive(Default)]
struct PlayerRowEvents {
    double_clicked: Option<usize>,
    card_changed: bool,
}

struct TacticPadApp {
    project: Project,
    team_drafts: [Team; 2],
    tool: Tool,
    selected_player: Option<(usize, usize)>,
    dragged_player: Option<(usize, usize)>,
    selected_mark: Option<usize>,
    drawing_mark: Option<usize>,
    position_checkpoint: [Vec<Point>; 2],
    pending_dialog: Option<PendingDialog>,
    about_open: bool,
    field_fullscreen: bool,
    current_path: Option<PathBuf>,
    dirty: bool,
    status: String,
    logo_textures: [Option<egui::TextureHandle>; 2],
    logo_cache_keys: [Option<String>; 2],
    substitute_out: [usize; 2],
    substitute_in: [usize; 2],
    undo_marks: Vec<Vec<Mark>>,
    redo_marks: Vec<Vec<Mark>>,
    substitution_notice: Option<(String, Instant)>,
}

impl Default for TacticPadApp {
    fn default() -> Self {
        let project = Project::default();
        let position_checkpoint = positions_from_project(&project);
        Self {
            team_drafts: project.teams.clone(),
            project,
            tool: Tool::Select,
            selected_player: None,
            dragged_player: None,
            selected_mark: None,
            drawing_mark: None,
            position_checkpoint,
            pending_dialog: None,
            about_open: false,
            field_fullscreen: false,
            current_path: None,
            dirty: false,
            status: "Ready — no trial or account required".to_owned(),
            logo_textures: std::array::from_fn(|_| None),
            logo_cache_keys: std::array::from_fn(|_| None),
            substitute_out: [0; 2],
            substitute_in: [0; 2],
            undo_marks: Vec::new(),
            redo_marks: Vec::new(),
            substitution_notice: None,
        }
    }
}

impl TacticPadApp {
    fn set_dirty(&mut self, message: impl Into<String>) {
        self.dirty = true;
        self.status = message.into();
    }

    fn set_field_fullscreen(&mut self, ctx: &egui::Context, enabled: bool) {
        self.field_fullscreen = enabled;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(enabled));
    }

    fn record_drawing_change(&mut self) {
        self.undo_marks.push(self.project.marks.clone());
        if self.undo_marks.len() > 100 {
            self.undo_marks.remove(0);
        }
        self.redo_marks.clear();
    }

    fn undo_drawing(&mut self) {
        if let Some(previous) = self.undo_marks.pop() {
            self.redo_marks
                .push(std::mem::replace(&mut self.project.marks, previous));
            self.selected_mark = None;
            self.drawing_mark = None;
            self.set_dirty("Drawing undone");
        }
    }

    fn redo_drawing(&mut self) {
        if let Some(next) = self.redo_marks.pop() {
            self.undo_marks
                .push(std::mem::replace(&mut self.project.marks, next));
            self.selected_mark = None;
            self.drawing_mark = None;
            self.set_dirty("Drawing redone");
        }
    }

    fn substitute_player(&mut self, side: usize, starter_index: usize, reserve_index: usize) {
        let team = &mut self.team_drafts[side];
        if starter_index >= team.players.len() || reserve_index >= team.reserves.len() {
            return;
        }
        let outgoing = team.players[starter_index].clone();
        let mut incoming = team.reserves[reserve_index].clone();
        let notice = format!(
            "{}\nOUT  #{}  {}\nIN     #{}  {}",
            team_label(side),
            outgoing.number,
            outgoing.name,
            incoming.number,
            incoming.name
        );
        incoming.position = outgoing.position;
        team.players[starter_index] = incoming;
        team.reserves[reserve_index] = outgoing;
        self.apply_team(side);
        self.status = format!("{} substitution applied", team_label(side));
        self.substitution_notice = Some((notice, Instant::now()));
    }

    fn save_project(&mut self) {
        // Team editors are staged until Apply; Save also commits those drafts so
        // a saved file always includes the visible roster and logo edits.
        self.apply_team(0);
        self.apply_team(1);
        let path = self.current_path.clone().or_else(|| {
            rfd::FileDialog::new()
                .set_file_name("match.tacticpad.json")
                .add_filter("TacticPad project", &["json"])
                .save_file()
        });
        let Some(path) = path else {
            return;
        };
        match serde_json::to_vec_pretty(&self.project)
            .map_err(|error| error.to_string())
            .and_then(|bytes| fs::write(&path, bytes).map_err(|error| error.to_string()))
        {
            Ok(()) => {
                self.current_path = Some(path);
                self.dirty = false;
                self.status = "Project saved".to_owned();
            }
            Err(error) => self.status = format!("Could not save project: {error}"),
        }
    }

    fn open_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("TacticPad project", &["json"])
            .pick_file()
        else {
            return;
        };
        match fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<Project>(&bytes).map_err(|error| error.to_string())
            }) {
            Ok(mut project) if project.format_version == 1 => {
                for team in &mut project.teams {
                    team.players.resize_with(STARTERS, || Player {
                        name: String::new(),
                        number: 0,
                        position: Point { x: 0.5, y: 0.5 },
                        card: CardStatus::None,
                    });
                    team.reserves.resize_with(RESERVES, || Player {
                        name: String::new(),
                        number: 0,
                        position: Point { x: 0.5, y: 0.5 },
                        card: CardStatus::None,
                    });
                }
                self.position_checkpoint = positions_from_project(&project);
                self.team_drafts = project.teams.clone();
                self.project = project;
                self.undo_marks.clear();
                self.redo_marks.clear();
                self.selected_mark = None;
                self.current_path = Some(path);
                self.dirty = false;
                self.status = "Project opened".to_owned();
                self.logo_cache_keys = std::array::from_fn(|_| None);
            }
            Ok(_) => self.status = "This project version is not supported".to_owned(),
            Err(error) => self.status = format!("Could not open project: {error}"),
        }
    }

    fn apply_team(&mut self, side: usize) {
        let current = &self.project.teams[side];
        let draft = &self.team_drafts[side];
        let mut applied = draft.clone();
        for (index, player) in applied.players.iter_mut().enumerate() {
            if let Some(previous) = current.players.get(index) {
                player.position = previous.position;
            }
        }
        self.project.teams[side] = applied;
        self.set_dirty(format!("{} applied to the board", team_label(side)));
    }

    fn apply_all_teams(&mut self) {
        self.apply_team(0);
        self.apply_team(1);
        self.status = "Team A and Team B applied to the board".to_owned();
    }

    fn load_logo(&mut self, side: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        match fs::read(path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                image::load_from_memory(&bytes)
                    .map(|_| bytes)
                    .map_err(|error| error.to_string())
            }) {
            Ok(bytes) => {
                let logo = STANDARD.encode(bytes);
                self.team_drafts[side].logo = Some(logo.clone());
                self.project.teams[side].logo = Some(logo);
                self.logo_cache_keys[side] = None;
                self.dirty = true;
                self.status = "Logo loaded and displayed".to_owned();
            }
            Err(error) => self.status = format!("Could not load logo: {error}"),
        }
    }

    fn refresh_logo_textures(&mut self, ctx: &egui::Context) {
        for side in 0..2 {
            let Some(encoded) = self.project.teams[side].logo.as_ref() else {
                self.logo_textures[side] = None;
                self.logo_cache_keys[side] = None;
                continue;
            };
            if self.logo_cache_keys[side].as_ref() == Some(encoded) {
                continue;
            }
            self.logo_textures[side] = STANDARD
                .decode(encoded)
                .ok()
                .and_then(|bytes| image::load_from_memory(&bytes).ok())
                .map(|image| {
                    let size = image.dimensions();
                    let rgba = image.to_rgba8();
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [size.0 as usize, size.1 as usize],
                        rgba.as_raw(),
                    );
                    ctx.load_texture(
                        format!("team-logo-{side}"),
                        color_image,
                        egui::TextureOptions::LINEAR,
                    )
                });
            self.logo_cache_keys[side] = Some(encoded.clone());
        }
    }

    fn reset_positions(&mut self) {
        for side in 0..2 {
            for (index, player) in self.project.teams[side].players.iter_mut().enumerate() {
                if let Some(position) = self.position_checkpoint[side].get(index) {
                    player.position = *position;
                }
            }
            for (index, player) in self.team_drafts[side].players.iter_mut().enumerate() {
                if let Some(position) = self.position_checkpoint[side].get(index) {
                    player.position = *position;
                }
            }
        }
        self.set_dirty("Player positions restored from memory");
    }

    fn set_position_checkpoint(&mut self) {
        self.position_checkpoint = positions_from_project(&self.project);
        self.status = "All player positions set in memory".to_owned();
    }

    fn reset_to_default_positions(&mut self) {
        for side in 0..2 {
            for (index, player) in self.project.teams[side].players.iter_mut().enumerate() {
                player.position = default_position(side, index);
            }
            for (index, player) in self.team_drafts[side].players.iter_mut().enumerate() {
                player.position = default_position(side, index);
            }
        }
        self.set_dirty("All players reset to the default layout; saved checkpoint kept");
    }

    fn demo_team(&mut self, side: usize) {
        let mut team = Team::new(side);
        let (name, coach, starters, reserves) = if side == 0 {
            (
                "Riverside FC",
                "Morgan Lee",
                [
                    "Alex Morgan",
                    "Jamie Park",
                    "Taylor Reed",
                    "Casey Cole",
                    "Jordan Kim",
                    "Riley Fox",
                    "Sam Ellis",
                    "Drew Lane",
                    "Avery King",
                    "Cameron Hart",
                    "Quinn Blake",
                ],
                [
                    "Robin Cruz",
                    "Parker Wells",
                    "Skyler Dean",
                    "Reese Bell",
                    "Finley Gray",
                    "Emery Ray",
                    "Rowan Vale",
                ],
            )
        } else {
            (
                "Harbor United",
                "Alex Rivera",
                [
                    "Noah Smith",
                    "Ethan Brooks",
                    "Milo Turner",
                    "Luca Bennett",
                    "Owen Price",
                    "Leo Hughes",
                    "Kai Foster",
                    "Theo Ward",
                    "Arlo James",
                    "Ezra Scott",
                    "Finn Perry",
                ],
                [
                    "Jude Cooper",
                    "Max Bailey",
                    "Eli Murphy",
                    "Asher Kelly",
                    "Ira Long",
                    "Mason Wood",
                    "Ari Bell",
                ],
            )
        };
        team.name = name.to_owned();
        team.coach = coach.to_owned();
        for (player, name) in team.players.iter_mut().zip(starters) {
            player.name = name.to_owned();
        }
        for (player, name) in team.reserves.iter_mut().zip(reserves) {
            player.name = name.to_owned();
        }
        self.team_drafts[side] = team;
        self.apply_team(side);
        self.logo_cache_keys[side] = None;
        self.logo_textures[side] = None;
        self.status = format!("{} demo roster loaded", team_label(side));
    }

    fn clear_team(&mut self, side: usize) {
        self.team_drafts[side] = Team::empty(side);
        self.apply_team(side);
        self.logo_textures[side] = None;
        self.logo_cache_keys[side] = None;
        self.status = format!("{} cleared", team_label(side));
    }

    fn show_team_panel(&mut self, ui: &mut egui::Ui, side: usize) {
        let mut action = TeamAction::None;
        let mut draft_changed = false;
        let mut substitute_out = self.substitute_out[side];
        let mut substitute_in = self.substitute_in[side];
        let selected_starter = self
            .selected_player
            .filter(|(selected_side, _)| *selected_side == side)
            .map(|(_, index)| index);
        let mut selected_starter_from_row = None;
        let logo_texture = self.logo_textures[side].clone();
        let team = &mut self.team_drafts[side];
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading(team_label(side));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt(("token-number-color", side))
                        .width(108.0)
                        .selected_text(if team.number_color == Color32::BLACK.to_array() {
                            "Number: Black"
                        } else {
                            "Number: White"
                        })
                        .show_ui(ui, |ui| {
                            draft_changed |= ui
                                .selectable_value(
                                    &mut team.number_color,
                                    Color32::WHITE.to_array(),
                                    "White",
                                )
                                .changed();
                            draft_changed |= ui
                                .selectable_value(
                                    &mut team.number_color,
                                    Color32::BLACK.to_array(),
                                    "Black",
                                )
                                .changed();
                        });
                    let mut color = Color32::from_rgba_unmultiplied(
                        team.color[0],
                        team.color[1],
                        team.color[2],
                        team.color[3],
                    );
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        team.color = color.to_array();
                        draft_changed = true;
                    }
                });
            });
            egui::ScrollArea::vertical()
                .id_salt(("team-panel-scroll", side))
                .show(ui, |ui| {
                    ui.label("Team name");
                    draft_changed |= ui.text_edit_singleline(&mut team.name).changed();
                    ui.label("Coach");
                    draft_changed |= ui.text_edit_singleline(&mut team.coach).changed();
                    ui.label("Formation (label only)");
                    draft_changed |= ui.text_edit_singleline(&mut team.formation).changed();
                    ui.horizontal(|ui| {
                        if ui.button("Choose logo…").clicked() {
                            action = TeamAction::Logo;
                        }
                        if team.logo.is_some() {
                            ui.label("Logo selected");
                        }
                    });
                    if let Some(texture) = logo_texture.as_ref() {
                        ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::new(56.0, 56.0)));
                    }

                    ui.add_space(8.0);
                    ui.heading("Starting players");
                    ui.small("Red card sends the player off the field.");
                    let mut starter_events = PlayerRowEvents::default();
                    draft_changed |= show_player_rows(
                        ui,
                        side,
                        &mut team.players,
                        STARTERS,
                        selected_starter,
                        true,
                        &mut starter_events,
                    );
                    if let Some(index) = starter_events.double_clicked {
                        substitute_out = index;
                        selected_starter_from_row = Some(index);
                    }
                    if starter_events.card_changed {
                        action = TeamAction::Apply;
                    }

                    ui.add_space(6.0);
                    ui.strong("Substitution");
                    egui::ComboBox::from_id_salt(("sub-out", side))
                        .width(244.0)
                        .selected_text(format!(
                            "Out: #{} {}",
                            team.players
                                .get(substitute_out)
                                .map_or(0, |player| player.number),
                            team.players
                                .get(substitute_out)
                                .map_or("Player".to_owned(), |player| player.name.clone())
                        ))
                        .show_ui(ui, |ui| {
                            for (index, player) in team.players.iter().enumerate() {
                                ui.selectable_value(
                                    &mut substitute_out,
                                    index,
                                    format!("#{} {}", player.number, player.name),
                                );
                            }
                        });
                    egui::ComboBox::from_id_salt(("sub-in", side))
                        .width(244.0)
                        .selected_text(format!(
                            "In: #{} {}",
                            team.reserves
                                .get(substitute_in)
                                .map_or(0, |player| player.number),
                            team.reserves
                                .get(substitute_in)
                                .map_or("Reserve".to_owned(), |player| player.name.clone())
                        ))
                        .show_ui(ui, |ui| {
                            for (index, player) in team.reserves.iter().enumerate() {
                                ui.selectable_value(
                                    &mut substitute_in,
                                    index,
                                    format!("#{} {}", player.number, player.name),
                                );
                            }
                        });
                    if ui.button("Make substitution").clicked() {
                        action = TeamAction::Substitute(substitute_out, substitute_in);
                    }

                    egui::CollapsingHeader::new("Reserves (7)")
                        .id_salt(("reserves", side))
                        .default_open(true)
                        .show(ui, |ui| {
                            let mut reserve_events = PlayerRowEvents::default();
                            draft_changed |= show_player_rows(
                                ui,
                                side,
                                &mut team.reserves,
                                RESERVES,
                                None,
                                false,
                                &mut reserve_events,
                            );
                            if let Some(index) = reserve_events.double_clicked {
                                substitute_in = index;
                            }
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Demo team").clicked() {
                            action = TeamAction::Demo;
                        }
                        ui.add_space(12.0);
                        if ui.button("Clear team").clicked() {
                            action = TeamAction::Clear;
                        }
                    });
                });
        });

        if draft_changed {
            self.dirty = true;
            self.status = "Team edits pending — apply the team or save the project".to_owned();
        }
        if let Some(index) = selected_starter_from_row {
            self.selected_player = Some((side, index));
        }
        self.substitute_out[side] = substitute_out;
        self.substitute_in[side] = substitute_in;
        match action {
            TeamAction::None => {}
            TeamAction::Apply => self.apply_team(side),
            TeamAction::Demo => self.demo_team(side),
            TeamAction::Clear => self.pending_dialog = Some(PendingDialog::ClearTeam(side)),
            TeamAction::Logo => self.load_logo(side),
            TeamAction::Substitute(out, incoming) => self.substitute_player(side, out, incoming),
        }
    }

    fn show_match_info(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        egui::Frame::new()
            .fill(Color32::from_rgb(32, 25, 40))
            .stroke(Stroke::new(1.0, Color32::from_rgb(76, 58, 86)))
            .corner_radius(9.0)
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Match");
                    changed |= ui
                        .add_sized(
                            [116.0, 24.0],
                            egui::TextEdit::singleline(&mut self.project.match_info.date)
                                .hint_text("Date"),
                        )
                        .changed();
                    changed |= ui
                        .add_sized(
                            [116.0, 24.0],
                            egui::TextEdit::singleline(&mut self.project.match_info.time)
                                .hint_text("Time (e.g. 19:00 WITA)"),
                        )
                        .changed();
                    changed |= ui
                        .add_sized(
                            [190.0, 24.0],
                            egui::TextEdit::singleline(&mut self.project.match_info.stadium)
                                .hint_text("Stadium"),
                        )
                        .changed();
                    if ui.button("Save").clicked() {
                        self.save_project();
                    }
                    if ui.button("Open").clicked() {
                        self.open_project();
                    }
                    if ui.button("Apply teams").clicked() {
                        self.apply_all_teams();
                    }
                    if ui.button("Clear drawings").clicked() {
                        self.pending_dialog = Some(PendingDialog::ClearMarks);
                    }
                    if ui.button("About").clicked() {
                        self.about_open = true;
                    }
                });
            });
        if changed {
            self.dirty = true;
            self.status = "Match details changed".to_owned();
        }
    }

    fn show_header(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(Color32::from_rgb(48, 21, 46))
            .stroke(Stroke::new(1.0, Color32::from_rgb(111, 47, 100)))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("TACTICPAD");
                    ui.label("Match planning board");
                    ui.separator();
                    for (tool, label) in [
                        (Tool::Select, "Select / move"),
                        (Tool::Arrow, "Arrow"),
                        (Tool::Pen, "Draw"),
                        (Tool::Text, "Text"),
                    ] {
                        ui.selectable_value(&mut self.tool, tool, label);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            !self.undo_marks.is_empty(),
                            egui::Button::new("Undo drawing"),
                        )
                        .clicked()
                    {
                        self.undo_drawing();
                    }
                    if ui
                        .add_enabled(
                            !self.redo_marks.is_empty(),
                            egui::Button::new("Redo drawing"),
                        )
                        .clicked()
                    {
                        self.redo_drawing();
                    }
                    ui.separator();
                    if ui.button("Set position").clicked() {
                        self.set_position_checkpoint();
                    }
                    if ui.button("Reset positions").clicked() {
                        self.reset_positions();
                    }
                    if ui.button("Default positions").clicked() {
                        self.reset_to_default_positions();
                    }
                });
            });
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.pending_dialog else {
            return;
        };
        egui::Window::new(match dialog {
            PendingDialog::ClearTeam(_) => "Clear team?",
            PendingDialog::ClearMarks => "Clear drawings?",
        })
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(match dialog {
                PendingDialog::ClearTeam(_) => "This clears the team's names, numbers, and logo.",
                PendingDialog::ClearMarks => {
                    "This removes every arrow, line, and text note from the board."
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    self.pending_dialog = None;
                }
                if ui.button("Clear").clicked() {
                    match dialog {
                        PendingDialog::ClearTeam(side) => self.clear_team(side),
                        PendingDialog::ClearMarks => {
                            self.record_drawing_change();
                            self.project.marks.clear();
                            self.selected_mark = None;
                            self.set_dirty("Drawings cleared");
                        }
                    }
                    self.pending_dialog = None;
                }
            });
        });
    }

    fn show_about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        egui::Window::new("About TacticPad Rust")
            .open(&mut self.about_open)
            .collapsible(false)
            .resizable(true)
            .default_size([560.0, 620.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("TacticPad Rust");
                    ui.label("A standalone football tactics board for planning lineups and match-day tactics. Projects are stored as local JSON files; no trial or account is required.");

                    ui.separator();
                    ui.heading("Teams and players");
                    ui.label("Edit team name, coach, formation, team color, logo, player names, and shirt numbers in each team panel. Choose Number: White or Number: Black to change that team's token numbers and outlines.");
                    ui.label("Use Apply teams to apply edits from both team panels. Demo team loads sample data. Clear team removes that team's details and players.");
                    ui.label("The Card selector marks a starter with None, Yellow, or Red. Yellow adds a card marker to the token. Red sends the player off and removes the token from the field; the player remains in the roster and can be selected as Out for a substitution.");

                    ui.separator();
                    ui.heading("Substitutions");
                    ui.label("Choose a player in Out and a reserve in In, then select Make substitution. Double-click a starter name to select Out, or double-click a reserve name to select In. The incoming player takes the outgoing player's field position.");

                    ui.separator();
                    ui.heading("Field and drawing tools");
                    ui.label("Select / move: click a token to select it and drag it to move. The matching starter name is highlighted in its team panel. Double-click the field to return to Select / move.");
                    ui.label("Arrow draws a directional arrow. Draw makes a freehand line. Text adds an editable note. Undo drawing and Redo drawing undo or restore drawing changes. Clear drawings removes all marks and notes.");
                    ui.label("Drawing color changes new marks. Field color changes the pitch. Token shape switches all players between Circle and Jersey. Fullscreen field or F11 opens the pitch in full-screen view; press F11 to return.");

                    ui.separator();
                    ui.heading("Position controls");
                    ui.label("Set position stores all current player positions in memory. Reset positions restores that checkpoint. Default positions returns tokens to the app's starting layout without replacing the checkpoint.");

                    ui.separator();
                    ui.heading("Match and project files");
                    ui.label("Enter the match date, time (including WITA if desired), and stadium. Save writes a local JSON project. Open loads a saved project.");
                });
            });
    }

    fn show_board(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Drawing color");
            let mut mark_color = Color32::from_rgba_unmultiplied(
                self.project.mark_color[0],
                self.project.mark_color[1],
                self.project.mark_color[2],
                self.project.mark_color[3],
            );
            if ui.color_edit_button_srgba(&mut mark_color).changed() {
                self.project.mark_color = mark_color.to_array();
                self.set_dirty("Drawing color changed");
            }
            ui.add_space(20.0);
            ui.label("Field color");
            let mut field_color = Color32::from_rgba_unmultiplied(
                self.project.field_color[0],
                self.project.field_color[1],
                self.project.field_color[2],
                self.project.field_color[3],
            );
            if ui.color_edit_button_srgba(&mut field_color).changed() {
                self.project.field_color = field_color.to_array();
                self.set_dirty("Field color changed");
            }
            ui.add_space(18.0);
            ui.label("Token shape");
            let mut token_shape = self.project.token_shape;
            egui::ComboBox::from_id_salt("token-shape")
                .width(88.0)
                .selected_text(match token_shape {
                    TokenShape::Circle => "Circle",
                    TokenShape::Jersey => "Jersey",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut token_shape, TokenShape::Circle, "Circle");
                    ui.selectable_value(&mut token_shape, TokenShape::Jersey, "Jersey");
                });
            if token_shape != self.project.token_shape {
                self.project.token_shape = token_shape;
                self.set_dirty("Token shape changed");
            }
            ui.add_space(12.0);
            let fullscreen_label = if self.field_fullscreen {
                "Exit fullscreen"
            } else {
                "Fullscreen field"
            };
            if ui.button(fullscreen_label).clicked() {
                let ctx = ui.ctx().clone();
                self.set_field_fullscreen(&ctx, !self.field_fullscreen);
            }
        });

        let mut delete_selected_note = false;
        if let Some(index) = self.selected_mark
            && let Some(mark) = self.project.marks.get_mut(index)
            && matches!(mark.kind, MarkKind::Text)
        {
            ui.horizontal(|ui| {
                ui.label("Selected note");
                if ui.text_edit_singleline(&mut mark.text).changed() {
                    self.dirty = true;
                }
                if ui.button("Delete note").clicked() {
                    delete_selected_note = true;
                }
            });
        }
        if delete_selected_note {
            if let Some(index) = self.selected_mark.take() {
                self.record_drawing_change();
                self.project.marks.remove(index);
            }
            self.dirty = true;
        }

        let available = ui.available_size();
        let desired_width = available.x.max(300.0);
        let desired_height = (desired_width / 1.72).min((available.y - 10.0).max(250.0));
        let (response, painter) = ui.allocate_painter(
            Vec2::new(desired_width, desired_height),
            Sense::click_and_drag(),
        );
        let rect = response.rect.shrink(8.0);
        draw_field(&painter, rect, self.project.field_color);
        draw_marks(&painter, rect, &self.project.marks);

        for side in 0..2 {
            let team = &self.project.teams[side];
            let color = Color32::from_rgba_unmultiplied(
                team.color[0],
                team.color[1],
                team.color[2],
                team.color[3],
            );
            let number_color = Color32::from_rgba_unmultiplied(
                team.number_color[0],
                team.number_color[1],
                team.number_color[2],
                team.number_color[3],
            );
            for (index, player) in team.players.iter().enumerate() {
                if player.card == CardStatus::Red {
                    continue;
                }
                let center = player.position.to_screen(rect);
                let radius = 16.0;
                draw_player_token(
                    &painter,
                    center,
                    color,
                    number_color,
                    player.number,
                    self.project.token_shape,
                    self.selected_player == Some((side, index)),
                );
                if player.card == CardStatus::Yellow {
                    let badge_center = if self.project.token_shape == TokenShape::Jersey {
                        Pos2::new(center.x + 14.0, center.y - 12.0)
                    } else {
                        Pos2::new(center.x + radius * 0.72, center.y - radius * 0.68)
                    };
                    let card_rect = Rect::from_center_size(badge_center, Vec2::new(9.0, 13.0));
                    painter.rect_filled(card_rect, 1.0, Color32::YELLOW);
                    painter.rect_stroke(
                        card_rect,
                        1.0,
                        Stroke::new(1.0, Color32::BLACK),
                        StrokeKind::Inside,
                    );
                }
                painter.text(
                    Pos2::new(
                        center.x,
                        center.y
                            + if self.project.token_shape == TokenShape::Jersey {
                                24.0
                            } else {
                                radius + 8.0
                            },
                    ),
                    Align2::CENTER_TOP,
                    short_name(&player.name),
                    FontId::proportional(10.0),
                    Color32::WHITE,
                );
            }
            let heading_x = if side == 0 {
                rect.left() + 8.0
            } else {
                rect.right() - 8.0
            };
            painter.text(
                Pos2::new(heading_x, rect.top() + 5.0),
                if side == 0 {
                    Align2::LEFT_TOP
                } else {
                    Align2::RIGHT_TOP
                },
                format!("{} · {}", team.name, team.formation),
                FontId::proportional(14.0),
                Color32::WHITE,
            );
        }

        if response.drag_started()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let point = Point::from_screen(rect, pos);
            match self.tool {
                Tool::Select => {
                    self.dragged_player = nearest_player(&self.project, rect, pos);
                    if let Some(selected) = self.dragged_player {
                        self.selected_player = Some(selected);
                    }
                }
                Tool::Arrow | Tool::Pen => {
                    self.record_drawing_change();
                    let kind = if self.tool == Tool::Arrow {
                        MarkKind::Arrow
                    } else {
                        MarkKind::Pen
                    };
                    self.project.marks.push(Mark {
                        kind,
                        points: vec![point, point],
                        text: String::new(),
                        color: self.project.mark_color,
                        width: 3.0,
                    });
                    self.drawing_mark = Some(self.project.marks.len() - 1);
                    self.dirty = true;
                }
                Tool::Text => {}
            }
        }

        if response.dragged()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let point = Point::from_screen(rect, pos);
            if let Some((side, index)) = self.dragged_player
                && let Some(player) = self.project.teams[side].players.get_mut(index)
            {
                player.position = point;
                self.dirty = true;
            }
            if let Some(index) = self.drawing_mark
                && let Some(mark) = self.project.marks.get_mut(index)
            {
                if matches!(mark.kind, MarkKind::Pen) {
                    if mark.points.last().is_none_or(|last| {
                        (last.x - point.x).abs() + (last.y - point.y).abs() > 0.004
                    }) {
                        mark.points.push(point);
                    }
                } else if mark.points.len() >= 2 {
                    mark.points[1] = point;
                }
            }
        }

        if response.drag_stopped() {
            self.dragged_player = None;
            self.drawing_mark = None;
        }

        if response.double_clicked() {
            self.tool = Tool::Select;
            self.status = "Tool set to Select / move".to_owned();
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let point = Point::from_screen(rect, pos);
            match self.tool {
                Tool::Select => self.selected_player = nearest_player(&self.project, rect, pos),
                Tool::Text => {
                    self.record_drawing_change();
                    self.project.marks.push(Mark {
                        kind: MarkKind::Text,
                        points: vec![point],
                        text: "New note".to_owned(),
                        color: self.project.mark_color,
                        width: 1.0,
                    });
                    self.selected_mark = Some(self.project.marks.len() - 1);
                    self.dirty = true;
                }
                Tool::Arrow | Tool::Pen => {}
            }
        }

        if let Some((notice, created_at)) = &self.substitution_notice {
            let elapsed = created_at.elapsed();
            let lifetime = Duration::from_secs(6);
            if elapsed < lifetime {
                ui.ctx().request_repaint_after(lifetime - elapsed);
                let notice_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.center().y),
                    Vec2::new((rect.width() - 24.0).clamp(240.0, 600.0), 108.0),
                );
                painter.rect_filled(
                    notice_rect,
                    12.0,
                    Color32::from_rgba_unmultiplied(12, 22, 32, 245),
                );
                painter.rect_stroke(
                    notice_rect,
                    12.0,
                    Stroke::new(3.0, Color32::YELLOW),
                    StrokeKind::Inside,
                );
                painter.text(
                    Pos2::new(notice_rect.center().x, notice_rect.top() + 24.0),
                    Align2::CENTER_CENTER,
                    "SUBSTITUTION",
                    FontId::proportional(19.0),
                    Color32::YELLOW,
                );
                painter.text(
                    Pos2::new(notice_rect.center().x, notice_rect.top() + 69.0),
                    Align2::CENTER_CENTER,
                    notice,
                    FontId::proportional(15.0),
                    Color32::WHITE,
                );
            }
        }
    }
}

impl eframe::App for TacticPadApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            self.set_field_fullscreen(&ctx, !self.field_fullscreen);
        }
        self.refresh_logo_textures(&ctx);
        if self.field_fullscreen {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.heading("TACTICPAD · FIELD VIEW");
                    ui.separator();
                    for (tool, label) in [
                        (Tool::Select, "Select / move"),
                        (Tool::Arrow, "Arrow"),
                        (Tool::Pen, "Draw"),
                        (Tool::Text, "Text"),
                    ] {
                        ui.selectable_value(&mut self.tool, tool, label);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            !self.undo_marks.is_empty(),
                            egui::Button::new("Undo drawing"),
                        )
                        .clicked()
                    {
                        self.undo_drawing();
                    }
                    if ui
                        .add_enabled(
                            !self.redo_marks.is_empty(),
                            egui::Button::new("Redo drawing"),
                        )
                        .clicked()
                    {
                        self.redo_drawing();
                    }
                    ui.label("Press F11 to return");
                });
                self.show_board(ui);
            });
        } else {
            ui.vertical(|ui| {
                self.show_header(ui);
                self.show_match_info(ui);
                ui.separator();
                let height = ui.available_height();
                let total_width = ui.available_width();
                let team_width = 288.0;
                let panel_gap = 12.0;
                let center_width = (total_width - 2.0 * team_width - 2.0 * panel_gap).max(320.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.allocate_ui_with_layout(
                        Vec2::new(team_width, height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(36, 27, 44))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(79, 59, 91)))
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_width(270.0);
                                    self.show_team_panel(ui, 0);
                                });
                        },
                    );
                    ui.add_space(panel_gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(center_width, height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| self.show_board(ui),
                    );
                    ui.add_space(panel_gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(team_width, height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(36, 27, 44))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(79, 59, 91)))
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_width(270.0);
                                    self.show_team_panel(ui, 1);
                                });
                        },
                    );
                });

                ui.separator();
                egui::Frame::new()
                    .fill(Color32::from_rgb(29, 22, 36))
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(&self.status);
                            if self.dirty {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.colored_label(
                                            Color32::from_rgb(255, 92, 205),
                                            "Unsaved changes",
                                        );
                                    },
                                );
                            }
                        });
                    });
            });
        }
        self.show_dialog(&ctx);
        self.show_about_window(&ctx);
    }
}

fn team_label(side: usize) -> &'static str {
    if side == 0 { "Team A" } else { "Team B" }
}

fn draw_player_token(
    painter: &egui::Painter,
    center: Pos2,
    fill: Color32,
    number_color: Color32,
    number: u8,
    shape: TokenShape,
    selected: bool,
) {
    match shape {
        TokenShape::Circle => {
            let radius = 16.0;
            painter.circle_filled(center, radius, fill);
            painter.circle_stroke(center, radius, Stroke::new(1.7, number_color));
            if selected {
                painter.circle_stroke(center, radius + 4.0, Stroke::new(2.0, Color32::YELLOW));
            }
            painter.text(
                center,
                Align2::CENTER_CENTER,
                number.to_string(),
                FontId::proportional(12.0),
                number_color,
            );
        }
        TokenShape::Jersey => {
            let at = |x: f32, y: f32| Pos2::new(center.x + x * 1.2, center.y + y * 1.2);
            let sleeve_fill = |points: Vec<Pos2>| {
                painter.add(Shape::convex_polygon(points, fill, Stroke::NONE));
            };
            sleeve_fill(vec![
                at(-7.0, -10.0),
                at(-14.0, -6.0),
                at(-11.0, 2.0),
                at(-7.0, 0.0),
            ]);
            sleeve_fill(vec![
                at(7.0, -10.0),
                at(14.0, -6.0),
                at(11.0, 2.0),
                at(7.0, 0.0),
            ]);
            painter.add(Shape::convex_polygon(
                vec![
                    at(-8.0, -10.0),
                    at(8.0, -10.0),
                    at(7.0, 12.0),
                    at(-7.0, 12.0),
                ],
                fill,
                Stroke::NONE,
            ));
            let outline = vec![
                at(-4.0, -11.0),
                at(-8.0, -11.0),
                at(-14.0, -6.0),
                at(-11.0, 2.0),
                at(-7.0, 0.0),
                at(-7.0, 12.0),
                at(7.0, 12.0),
                at(7.0, 0.0),
                at(11.0, 2.0),
                at(14.0, -6.0),
                at(8.0, -11.0),
                at(4.0, -11.0),
                at(2.0, -8.0),
                at(-2.0, -8.0),
            ];
            painter.add(Shape::closed_line(
                outline.clone(),
                Stroke::new(1.7, number_color),
            ));
            if selected {
                let selected_outline = outline
                    .into_iter()
                    .map(|point| {
                        Pos2::new(
                            center.x + (point.x - center.x) * 1.2,
                            center.y + (point.y - center.y) * 1.2,
                        )
                    })
                    .collect();
                painter.add(Shape::closed_line(
                    selected_outline,
                    Stroke::new(2.0, Color32::YELLOW),
                ));
            }
            painter.text(
                at(0.0, 1.0),
                Align2::CENTER_CENTER,
                number.to_string(),
                FontId::proportional(12.0),
                number_color,
            );
        }
    }
}

fn show_player_rows(
    ui: &mut egui::Ui,
    side: usize,
    players: &mut [Player],
    count: usize,
    selected_index: Option<usize>,
    allow_card_edit: bool,
    events: &mut PlayerRowEvents,
) -> bool {
    let mut changed = false;
    egui::Grid::new(format!("roster-{side}-{count}"))
        .num_columns(if allow_card_edit { 4 } else { 3 })
        .striped(true)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.strong("No.");
            ui.strong("#");
            ui.strong("Player");
            if allow_card_edit {
                ui.strong("Card");
            }
            ui.end_row();
            for (index, player) in players.iter_mut().take(count).enumerate() {
                ui.label(format!("{}", index + 1));
                changed |= ui
                    .add_sized(
                        [32.0, 20.0],
                        egui::DragValue::new(&mut player.number).range(0..=99),
                    )
                    .changed();
                let mut name_edit = egui::TextEdit::singleline(&mut player.name).hint_text("Name");
                if selected_index == Some(index) {
                    name_edit = name_edit
                        .background_color(Color32::from_rgb(105, 78, 0))
                        .text_color(Color32::YELLOW);
                }
                let response = ui.add_sized([110.0, 22.0], name_edit);
                changed |= response.changed();
                if response.double_clicked() {
                    events.double_clicked = Some(index);
                }
                if allow_card_edit {
                    let card_response = egui::ComboBox::from_id_salt(("player-card", side, index))
                        .width(68.0)
                        .selected_text(match player.card {
                            CardStatus::None => "None",
                            CardStatus::Yellow => "Yellow",
                            CardStatus::Red => "Red",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut player.card, CardStatus::None, "None");
                            ui.selectable_value(&mut player.card, CardStatus::Yellow, "Yellow");
                            ui.selectable_value(&mut player.card, CardStatus::Red, "Red");
                        });
                    let card_was_changed = card_response.response.changed();
                    changed |= card_was_changed;
                    events.card_changed |= card_was_changed;
                }
                ui.end_row();
            }
        });
    changed
}

fn nearest_player(project: &Project, board: Rect, pos: Pos2) -> Option<(usize, usize)> {
    let mut closest = None;
    let mut best_distance = 25.0_f32.powi(2);
    for (side, team) in project.teams.iter().enumerate() {
        for (index, player) in team.players.iter().enumerate() {
            if player.card == CardStatus::Red {
                continue;
            }
            let distance = player.position.to_screen(board).distance_sq(pos);
            if distance < best_distance {
                best_distance = distance;
                closest = Some((side, index));
            }
        }
    }
    closest
}

fn draw_field(painter: &egui::Painter, rect: Rect, color: [u8; 4]) {
    let field_color = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]);
    let white = Color32::from_white_alpha(220);
    let line = Stroke::new(2.0, white);
    painter.rect_filled(rect, 8.0, field_color);
    painter.rect_stroke(rect, 8.0, line, StrokeKind::Inside);
    let middle_x = rect.center().x;
    painter.line_segment(
        [
            Pos2::new(middle_x, rect.top()),
            Pos2::new(middle_x, rect.bottom()),
        ],
        line,
    );
    painter.circle_stroke(rect.center(), rect.height() * 0.15, line);
    painter.circle_filled(rect.center(), 3.0, white);

    let box_width = rect.width() * 0.16;
    let box_height = rect.height() * 0.58;
    for left in [true, false] {
        let x = if left {
            rect.left()
        } else {
            rect.right() - box_width
        };
        let penalty = Rect::from_min_size(
            Pos2::new(x, rect.center().y - box_height / 2.0),
            Vec2::new(box_width, box_height),
        );
        painter.rect_stroke(penalty, 0.0, line, StrokeKind::Inside);
        let goal_width = box_width * 0.44;
        let goal_height = box_height * 0.52;
        let goal_x = if left {
            rect.left()
        } else {
            rect.right() - goal_width
        };
        painter.rect_stroke(
            Rect::from_min_size(
                Pos2::new(goal_x, rect.center().y - goal_height / 2.0),
                Vec2::new(goal_width, goal_height),
            ),
            0.0,
            line,
            StrokeKind::Inside,
        );
        let spot_x = if left {
            rect.left() + box_width * 0.72
        } else {
            rect.right() - box_width * 0.72
        };
        painter.circle_filled(Pos2::new(spot_x, rect.center().y), 2.5, white);
    }
}

fn draw_marks(painter: &egui::Painter, rect: Rect, marks: &[Mark]) {
    for mark in marks {
        let color = Color32::from_rgba_unmultiplied(
            mark.color[0],
            mark.color[1],
            mark.color[2],
            mark.color[3],
        );
        let stroke = Stroke::new(mark.width, color);
        match mark.kind {
            MarkKind::Arrow if mark.points.len() >= 2 => painter.arrow(
                mark.points[0].to_screen(rect),
                mark.points[1].to_screen(rect) - mark.points[0].to_screen(rect),
                stroke,
            ),
            MarkKind::Pen => {
                let points: Vec<Pos2> = mark
                    .points
                    .iter()
                    .map(|point| point.to_screen(rect))
                    .collect();
                if points.len() == 1 {
                    painter.circle_filled(points[0], mark.width / 2.0, color);
                } else if points.len() >= 2 {
                    painter.add(Shape::line(points, stroke));
                }
            }
            MarkKind::Text if !mark.points.is_empty() => {
                painter.text(
                    mark.points[0].to_screen(rect),
                    Align2::CENTER_CENTER,
                    &mark.text,
                    FontId::proportional(16.0),
                    color,
                );
            }
            _ => {}
        }
    }
}

fn short_name(name: &str) -> String {
    const MAX: usize = 15;
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= MAX {
        name.to_owned()
    } else {
        format!("{}…", chars.iter().take(MAX).collect::<String>())
    }
}
