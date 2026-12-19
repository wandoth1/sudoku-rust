use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, FontId, Frame, IconData, Key, LayerId, Margin, Order, Pos2, Rect,
    RichText, Rounding, Sense, Stroke, Vec2,
};

use sudoku_rust::game::{CompletedUnits, Game, GameStatus};
use sudoku_rust::generator::Difficulty;
use sudoku_rust::i18n::{format_status, Language};
use sudoku_rust::rng::Rng;
use sudoku_rust::stats::StatsStore;

const ALL_DIFFICULTIES: [Difficulty; 4] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Dark,
    Light,
    Sepia,
    Emerald,
}

impl Theme {
    fn code(&self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::Sepia => "sepia",
            Theme::Emerald => "emerald",
        }
    }

    fn from_code(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "light" => Theme::Light,
            "sepia" => Theme::Sepia,
            "emerald" => Theme::Emerald,
            _ => Theme::Dark,
        }
    }

    fn next(&self) -> Self {
        match self {
            Theme::Dark => Theme::Emerald,
            Theme::Emerald => Theme::Light,
            Theme::Light => Theme::Sepia,
            Theme::Sepia => Theme::Dark,
        }
    }

    fn palette(&self) -> Palette {
        match self {
            Theme::Dark => Palette {
                window_bg: Color32::from_rgb(15, 20, 32),
                card_bg: Color32::from_rgb(24, 31, 46),
                card_border: Color32::from_rgb(45, 58, 82),
                board_bg: Color32::from_rgb(22, 28, 42),
                board_alt_bg: Color32::from_rgb(28, 36, 54),
                peer_bg: Color32::from_rgb(34, 46, 68),
                same_digit_bg: Color32::from_rgb(43, 68, 102),
                cursor_bg: Color32::from_rgb(52, 88, 140),
                cursor_border: Color32::from_rgb(96, 165, 250),
                error_bg: Color32::from_rgb(92, 33, 46),
                error_text: Color32::from_rgb(255, 118, 132),
                thin_line: Color32::from_rgb(52, 65, 90),
                thick_line: Color32::from_rgb(144, 168, 206),
                fixed_text: Color32::from_rgb(236, 242, 252),
                user_text: Color32::from_rgb(96, 202, 255),
                note_text: Color32::from_rgb(154, 170, 196),
                accent: Color32::from_rgb(59, 130, 246),
                accent_text: Color32::WHITE,
                glow_accent: Color32::from_rgba_unmultiplied(59, 130, 246, 36),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 100),
                shimmer_rgb: (52, 211, 153),
                badge_bg: Color32::from_rgb(34, 48, 72),
                muted_text: Color32::from_rgb(148, 163, 184),
                text: Color32::from_rgb(226, 232, 240),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
                overlay_bg: Color32::from_rgba_premultiplied(15, 20, 32, 246),
                button_bg: Color32::from_rgb(36, 46, 66),
                button_disabled_text: Color32::from_rgb(90, 104, 128),
            },
            Theme::Emerald => Palette {
                window_bg: Color32::from_rgb(12, 26, 24),
                card_bg: Color32::from_rgb(19, 39, 36),
                card_border: Color32::from_rgb(39, 76, 69),
                board_bg: Color32::from_rgb(17, 34, 32),
                board_alt_bg: Color32::from_rgb(23, 45, 41),
                peer_bg: Color32::from_rgb(28, 56, 51),
                same_digit_bg: Color32::from_rgb(35, 80, 72),
                cursor_bg: Color32::from_rgb(38, 102, 89),
                cursor_border: Color32::from_rgb(52, 211, 153),
                error_bg: Color32::from_rgb(94, 34, 44),
                error_text: Color32::from_rgb(255, 128, 138),
                thin_line: Color32::from_rgb(44, 78, 72),
                thick_line: Color32::from_rgb(112, 196, 174),
                fixed_text: Color32::from_rgb(232, 248, 244),
                user_text: Color32::from_rgb(110, 231, 183),
                note_text: Color32::from_rgb(142, 184, 174),
                accent: Color32::from_rgb(16, 185, 129),
                accent_text: Color32::from_rgb(10, 24, 21),
                glow_accent: Color32::from_rgba_unmultiplied(16, 185, 129, 40),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
                shimmer_rgb: (251, 191, 36),
                badge_bg: Color32::from_rgb(27, 56, 50),
                muted_text: Color32::from_rgb(140, 178, 168),
                text: Color32::from_rgb(220, 242, 236),
                success: Color32::from_rgb(52, 211, 153),
                warning: Color32::from_rgb(251, 191, 36),
                overlay_bg: Color32::from_rgba_premultiplied(12, 26, 24, 246),
                button_bg: Color32::from_rgb(28, 56, 51),
                button_disabled_text: Color32::from_rgb(80, 118, 108),
            },
            Theme::Light => Palette {
                window_bg: Color32::from_rgb(238, 243, 250),
                card_bg: Color32::WHITE,
                card_border: Color32::from_rgb(203, 213, 225),
                board_bg: Color32::WHITE,
                board_alt_bg: Color32::from_rgb(245, 248, 253),
                peer_bg: Color32::from_rgb(224, 236, 250),
                same_digit_bg: Color32::from_rgb(196, 222, 252),
                cursor_bg: Color32::from_rgb(168, 206, 252),
                cursor_border: Color32::from_rgb(37, 99, 235),
                error_bg: Color32::from_rgb(254, 226, 226),
                error_text: Color32::from_rgb(220, 38, 38),
                thin_line: Color32::from_rgb(203, 213, 225),
                thick_line: Color32::from_rgb(51, 65, 85),
                fixed_text: Color32::from_rgb(15, 23, 42),
                user_text: Color32::from_rgb(29, 78, 216),
                note_text: Color32::from_rgb(100, 116, 139),
                accent: Color32::from_rgb(37, 99, 235),
                accent_text: Color32::WHITE,
                glow_accent: Color32::from_rgba_unmultiplied(37, 99, 235, 26),
                shadow_color: Color32::from_rgba_unmultiplied(15, 23, 42, 34),
                shimmer_rgb: (16, 185, 129),
                badge_bg: Color32::from_rgb(226, 236, 250),
                muted_text: Color32::from_rgb(100, 116, 139),
                text: Color32::from_rgb(30, 41, 59),
                success: Color32::from_rgb(5, 150, 105),
                warning: Color32::from_rgb(217, 119, 6),
                overlay_bg: Color32::from_rgba_premultiplied(238, 243, 250, 248),
                button_bg: Color32::from_rgb(232, 238, 247),
                button_disabled_text: Color32::from_rgb(160, 174, 192),
            },
            Theme::Sepia => Palette {
                window_bg: Color32::from_rgb(242, 233, 215),
                card_bg: Color32::from_rgb(251, 245, 234),
                card_border: Color32::from_rgb(212, 193, 164),
                board_bg: Color32::from_rgb(253, 249, 240),
                board_alt_bg: Color32::from_rgb(247, 239, 224),
                peer_bg: Color32::from_rgb(236, 223, 198),
                same_digit_bg: Color32::from_rgb(225, 204, 168),
                cursor_bg: Color32::from_rgb(214, 185, 136),
                cursor_border: Color32::from_rgb(154, 84, 30),
                error_bg: Color32::from_rgb(248, 210, 200),
                error_text: Color32::from_rgb(176, 42, 30),
                thin_line: Color32::from_rgb(208, 188, 158),
                thick_line: Color32::from_rgb(92, 66, 44),
                fixed_text: Color32::from_rgb(56, 39, 24),
                user_text: Color32::from_rgb(154, 66, 16),
                note_text: Color32::from_rgb(138, 113, 86),
                accent: Color32::from_rgb(161, 82, 28),
                accent_text: Color32::WHITE,
                glow_accent: Color32::from_rgba_unmultiplied(161, 82, 28, 30),
                shadow_color: Color32::from_rgba_unmultiplied(56, 39, 24, 38),
                shimmer_rgb: (28, 148, 92),
                badge_bg: Color32::from_rgb(234, 220, 196),
                muted_text: Color32::from_rgb(122, 98, 72),
                text: Color32::from_rgb(66, 48, 31),
                success: Color32::from_rgb(28, 118, 72),
                warning: Color32::from_rgb(180, 102, 18),
                overlay_bg: Color32::from_rgba_premultiplied(242, 233, 215, 248),
                button_bg: Color32::from_rgb(234, 221, 199),
                button_disabled_text: Color32::from_rgb(168, 148, 122),
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Color32,
    card_bg: Color32,
    card_border: Color32,
    board_bg: Color32,
    board_alt_bg: Color32,
    peer_bg: Color32,
    same_digit_bg: Color32,
    cursor_bg: Color32,
    cursor_border: Color32,
    error_bg: Color32,
    error_text: Color32,
    thin_line: Color32,
    thick_line: Color32,
    fixed_text: Color32,
    user_text: Color32,
    note_text: Color32,
    accent: Color32,
    accent_text: Color32,
    glow_accent: Color32,
    shadow_color: Color32,
    shimmer_rgb: (u8, u8, u8),
    badge_bg: Color32,
    muted_text: Color32,
    text: Color32,
    success: Color32,
    warning: Color32,
    overlay_bg: Color32,
    button_bg: Color32,
    button_disabled_text: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmAction {
    NewDifficulty(Difficulty),
    NewGame,
    Restart,
    RevealSolution,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HelpTab {
    Rules,
    Controls,
    Tips,
}

#[derive(Clone, Copy, Debug)]
struct ConfettiPiece {
    x_frac: f32,
    y_start: f32,
    vx: f32,
    vy: f32,
    size: f32,
    color: Color32,
    phase: f32,
}

fn build_confetti(seed: u64) -> Vec<ConfettiPiece> {
    let colors = [
        Color32::from_rgb(59, 130, 246),
        Color32::from_rgb(52, 211, 153),
        Color32::from_rgb(251, 191, 36),
        Color32::from_rgb(244, 114, 182),
        Color32::from_rgb(167, 139, 250),
        Color32::from_rgb(56, 189, 248),
    ];
    let mut rng = Rng::from_seed(seed ^ 0xC0FF_EE42);
    let mut pieces = Vec::with_capacity(84);
    for i in 0..84 {
        let x_frac = (rng.next_u64() % 1000) as f32 / 1000.0;
        let y_start = -((rng.next_u64() % 260) as f32);
        let vx = ((rng.next_u64() % 140) as f32 - 70.0) * 0.65;
        let vy = 115.0 + (rng.next_u64() % 120) as f32;
        let size = 6.0 + (rng.next_u64() % 6) as f32;
        let phase = (rng.next_u64() % 628) as f32 / 100.0;
        pieces.push(ConfettiPiece {
            x_frac,
            y_start,
            vx,
            vy,
            size,
            color: colors[i % colors.len()],
            phase,
        });
    }
    pieces
}

pub fn build_window_icon() -> IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let border = x < 2 || x >= size - 2 || y < 2 || y >= size - 2;
            let major = (x == 11 || x == 20) || (y == 11 || y == 20);
            let cell_r = y / 10;
            let cell_c = x / 10;

            let color = if border {
                [59, 130, 246, 255]
            } else if major {
                [148, 163, 184, 255]
            } else if (cell_r + cell_c) % 2 == 0 {
                [26, 33, 48, 255]
            } else {
                [36, 46, 66, 255]
            };
            rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }
    IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn format_secs(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn difficulty_stars(diff: Difficulty) -> &'static str {
    match diff {
        Difficulty::Easy => "★",
        Difficulty::Medium => "★★",
        Difficulty::Hard => "★★★",
        Difficulty::Expert => "★★★★",
    }
}

pub struct SudokuApp {
    game: Game,
    theme: Theme,
    lang: Language,
    stats: StatsStore,
    confirm_action: Option<ConfirmAction>,
    show_help_modal: bool,
    help_tab: HelpTab,
    show_victory_modal: bool,
    victory_recorded: bool,
    new_best_record: bool,
    last_seen_edit_seq: u64,
    pulse_anim: Option<((usize, usize), Instant)>,
    unit_anim: Option<(CompletedUnits, Instant)>,
    confetti: Option<(Vec<ConfettiPiece>, Instant)>,
}

impl Default for SudokuApp {
    fn default() -> Self {
        Self::new()
    }
}

impl SudokuApp {
    pub fn new() -> Self {
        let stats = StatsStore::load_from_path(&StatsStore::default_path());
        let lang = Language::from_code(&stats.pref_language).unwrap_or(Language::Es);
        let theme = Theme::from_code(&stats.pref_theme);
        let seed = Rng::from_time().next_u64();
        Self {
            game: Game::new(Difficulty::Medium, seed),
            theme,
            lang,
            stats,
            confirm_action: None,
            show_help_modal: false,
            help_tab: HelpTab::Rules,
            show_victory_modal: false,
            victory_recorded: false,
            new_best_record: false,
            last_seen_edit_seq: 0,
            pulse_anim: None,
            unit_anim: None,
            confetti: None,
        }
    }

    fn save_preferences(&mut self) {
        self.stats.pref_language = self.lang.code().to_string();
        self.stats.pref_theme = self.theme.code().to_string();
        let _ = self.stats.save_to_path(&StatsStore::default_path());
    }

    fn sync_edit_animations(&mut self) {
        if self.game.edit_seq != self.last_seen_edit_seq {
            self.last_seen_edit_seq = self.game.edit_seq;
            if let Some(cell) = self.game.last_placed_cell {
                self.pulse_anim = Some((cell, Instant::now()));
            }
            if let Some(units) = self.game.last_completed_units {
                self.unit_anim = Some((units, Instant::now()));
            }
        }
    }

    fn start_new_game(&mut self, difficulty: Difficulty, count_as_abandon: bool) {
        if count_as_abandon && self.game.has_progress() {
            self.stats.record_abandon(self.game.difficulty);
            let _ = self.stats.save_to_path(&StatsStore::default_path());
        }
        let auto_check = self.game.auto_check;
        let auto_clean_notes = self.game.auto_clean_notes;
        let seed = Rng::from_time().next_u64();
        let mut next = Game::new(difficulty, seed);
        next.auto_check = auto_check;
        next.auto_clean_notes = auto_clean_notes;
        self.game = next;
        self.confirm_action = None;
        self.show_victory_modal = false;
        self.victory_recorded = false;
        self.new_best_record = false;
        self.last_seen_edit_seq = 0;
        self.pulse_anim = None;
        self.unit_anim = None;
        self.confetti = None;
    }

    fn request_action(&mut self, action: ConfirmAction) {
        let needs_confirm = match action {
            ConfirmAction::NewDifficulty(d) => d != self.game.difficulty && self.game.has_progress(),
            ConfirmAction::NewGame => self.game.has_progress(),
            ConfirmAction::Restart => self.game.has_progress(),
            ConfirmAction::RevealSolution => self.game.status == GameStatus::Playing,
        };
        if needs_confirm {
            self.confirm_action = Some(action);
        } else {
            self.execute_action(action);
        }
    }

    fn execute_action(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::NewDifficulty(d) => self.start_new_game(d, true),
            ConfirmAction::NewGame => self.start_new_game(self.game.difficulty, true),
            ConfirmAction::Restart => {
                self.game.restart();
                self.show_victory_modal = false;
                self.victory_recorded = false;
                self.new_best_record = false;
                self.pulse_anim = None;
                self.unit_anim = None;
                self.confetti = None;
            }
            ConfirmAction::RevealSolution => {
                if self.game.has_progress() {
                    self.stats.record_abandon(self.game.difficulty);
                    let _ = self.stats.save_to_path(&StatsStore::default_path());
                }
                self.game.reveal_solution();
                self.show_victory_modal = false;
            }
        }
        self.confirm_action = None;
    }

    fn check_victory_recording(&mut self) {
        if self.game.status == GameStatus::Won && !self.victory_recorded {
            self.victory_recorded = true;
            let secs = self.game.elapsed().as_secs();
            self.new_best_record = self.stats.record_win(self.game.difficulty, secs);
            let _ = self.stats.save_to_path(&StatsStore::default_path());
            self.show_victory_modal = true;
            self.confetti = Some((build_confetti(self.game.seed), Instant::now()));
        }
    }

    fn apply_theme_visuals(&self, ctx: &egui::Context, p: &Palette) {
        let mut visuals = match self.theme {
            Theme::Dark | Theme::Emerald => egui::Visuals::dark(),
            Theme::Light | Theme::Sepia => egui::Visuals::light(),
        };
        visuals.panel_fill = p.window_bg;
        visuals.window_fill = p.card_bg;
        visuals.window_stroke = Stroke::new(1.0_f32, p.card_border);
        visuals.widgets.inactive.bg_fill = p.button_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.rounding = Rounding::same(6.0);
        visuals.widgets.hovered.bg_fill = p.same_digit_bg;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.hovered.rounding = Rounding::same(6.0);
        visuals.widgets.active.bg_fill = p.accent;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
        visuals.widgets.active.rounding = Rounding::same(6.0);
        visuals.override_text_color = Some(p.text);
        ctx.set_visuals(visuals);
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let f1_pressed = ctx.input(|i| i.key_pressed(Key::F1));
        if f1_pressed {
            self.show_help_modal = !self.show_help_modal;
            return;
        }
        if self.show_help_modal {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.show_help_modal = false;
            }
            return;
        }
        if self.confirm_action.is_some() || self.show_victory_modal {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.confirm_action = None;
                self.show_victory_modal = false;
            }
            return;
        }

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;

            if i.key_pressed(Key::P) {
                self.game.toggle_pause();
                return;
            }
            if self.game.paused || self.game.status != GameStatus::Playing {
                return;
            }

            if ctrl && i.key_pressed(Key::Z) {
                self.game.undo();
                return;
            }
            if ctrl && i.key_pressed(Key::Y) {
                self.game.redo();
                return;
            }

            if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::W) {
                self.game.move_cursor(-1, 0);
            }
            if i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::S) {
                self.game.move_cursor(1, 0);
            }
            if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::A) {
                self.game.move_cursor(0, -1);
            }
            if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::D) {
                self.game.move_cursor(0, 1);
            }

            let digits = [
                (Key::Num1, 1),
                (Key::Num2, 2),
                (Key::Num3, 3),
                (Key::Num4, 4),
                (Key::Num5, 5),
                (Key::Num6, 6),
                (Key::Num7, 7),
                (Key::Num8, 8),
                (Key::Num9, 9),
            ];
            for (key, val) in digits {
                if i.key_pressed(key) {
                    self.game.place_digit(val);
                }
            }

            if i.key_pressed(Key::Num0)
                || i.key_pressed(Key::Backspace)
                || i.key_pressed(Key::Delete)
            {
                self.game.clear_cell();
            }
            if i.key_pressed(Key::M) {
                self.game.toggle_notes_mode();
            }
            if i.key_pressed(Key::H) {
                self.game.hint();
            }
            if i.key_pressed(Key::U) {
                self.game.undo();
            }
            if i.key_pressed(Key::C) {
                self.game.check_board();
            }
        });

        self.sync_edit_animations();
        self.check_victory_recording();
    }

    fn draw_logo_badge(&self, ui: &mut egui::Ui, p: &Palette) {
        let size = 34.0_f32;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 8.0_f32, p.accent);
        let pad = 6.0_f32;
        let inner = rect.shrink(pad);
        let step = inner.width() / 3.0;
        for r in 0..3 {
            for c in 0..3 {
                let cell = Rect::from_min_size(
                    Pos2::new(inner.min.x + c as f32 * step, inner.min.y + r as f32 * step),
                    Vec2::splat(step - 1.5),
                );
                let fill = if (r + c) % 2 == 0 {
                    p.accent_text
                } else {
                    Color32::from_rgba_unmultiplied(
                        p.accent_text.r(),
                        p.accent_text.g(),
                        p.accent_text.b(),
                        120,
                    )
                };
                painter.rect_filled(cell, 1.5_f32, fill);
            }
        }
    }

    fn draw_header(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: &Palette) {
        let l = self.lang;
        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.card_border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                // Fila superior: Logo + título + selector idioma + Guía + Tema
                ui.horizontal(|ui| {
                    self.draw_logo_badge(ui, p);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("SUDOKU")
                                .size(21.0)
                                .strong()
                                .color(p.accent),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} #{}",
                                l.seed_label(),
                                self.game.seed % 1_000_000
                            ))
                            .size(10.5)
                            .color(p.muted_text),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Selector de idioma (ES | EN | FR | PT)
                        for &candidate in Language::ALL.iter().rev() {
                            let active = self.lang == candidate;
                            let fill = if active { p.accent } else { p.badge_bg };
                            let fg = if active { p.accent_text } else { p.muted_text };
                            let btn = egui::Button::new(
                                RichText::new(candidate.code())
                                    .size(11.5)
                                    .strong()
                                    .color(fg),
                            )
                            .fill(fill)
                            .rounding(Rounding::same(5.0))
                            .min_size(Vec2::new(32.0, 26.0));
                            if ui
                                .add(btn)
                                .on_hover_text(candidate.native_name())
                                .clicked()
                                && !active
                            {
                                self.lang = candidate;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Title(
                                    candidate.window_title().to_string(),
                                ));
                                self.save_preferences();
                            }
                        }

                        ui.add_space(8.0);

                        // Selector de tema
                        let theme_label = format!(
                            "{}: {}",
                            l.theme_prefix(),
                            l.theme_name(self.theme.code())
                        );
                        let theme_btn = egui::Button::new(
                            RichText::new(theme_label).size(12.0).color(p.text),
                        )
                        .fill(p.button_bg)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(112.0, 26.0));
                        if ui.add(theme_btn).clicked() {
                            self.theme = self.theme.next();
                            self.save_preferences();
                        }

                        ui.add_space(6.0);

                        // Botón Cómo jugar (F1)
                        let help_btn = egui::Button::new(
                            RichText::new(l.how_to_play_btn())
                                .size(12.0)
                                .strong()
                                .color(p.accent),
                        )
                        .fill(p.badge_bg)
                        .stroke(Stroke::new(1.0_f32, p.accent))
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(114.0, 26.0));
                        if ui.add(help_btn).clicked() {
                            self.show_help_modal = true;
                        }
                    });
                });

                ui.add_space(8.0);

                // Fila inferior: Selector de dificultad + Reiniciar + Nueva partida
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(l.difficulty_label())
                            .size(12.5)
                            .color(p.muted_text),
                    );
                    for diff in ALL_DIFFICULTIES {
                        let active = self.game.difficulty == diff;
                        let fill = if active { p.accent } else { p.button_bg };
                        let text_color = if active { p.accent_text } else { p.text };
                        let label = format!("{} {}", difficulty_stars(diff), l.difficulty_name(diff));
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(12.5)
                                .strong()
                                .color(text_color),
                        )
                        .fill(fill)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(82.0, 28.0));
                        if ui.add(btn).clicked() && !active {
                            self.request_action(ConfirmAction::NewDifficulty(diff));
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let new_btn = egui::Button::new(
                            RichText::new(l.new_game_btn())
                                .size(12.5)
                                .strong()
                                .color(p.accent_text),
                        )
                        .fill(p.accent)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(112.0, 28.0));
                        if ui.add(new_btn).clicked() {
                            self.request_action(ConfirmAction::NewGame);
                        }

                        let restart_btn = egui::Button::new(
                            RichText::new(l.restart_btn()).size(12.5).color(p.text),
                        )
                        .fill(p.button_bg)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(82.0, 28.0));
                        if ui.add(restart_btn).clicked() {
                            self.request_action(ConfirmAction::Restart);
                        }
                    });
                });
            });
    }

    fn draw_board(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let l = self.lang;
        let avail_h = ui.available_height() - 28.0;
        let avail_w = ui.available_width() - 28.0;
        let board_size = avail_h.min(avail_w).clamp(396.0, 522.0);
        let label_margin = 22.0_f32;
        let total_size = board_size + label_margin;

        let (outer_rect, _outer_resp) =
            ui.allocate_exact_size(Vec2::splat(total_size), Sense::hover());
        let board_rect = Rect::from_min_size(
            Pos2::new(
                outer_rect.min.x + label_margin,
                outer_rect.min.y + label_margin,
            ),
            Vec2::splat(board_size),
        );
        let cell_size = board_size / 9.0;

        let painter = ui.painter_at(outer_rect.expand(14.0));

        // Sombra suave y halo de acento alrededor del tablero
        let shadow_rect = board_rect.translate(Vec2::new(0.0, 5.0)).expand(3.0);
        painter.rect_filled(shadow_rect, 10.0_f32, p.shadow_color);
        painter.rect_filled(board_rect.expand(4.0), 8.0_f32, p.glow_accent);

        // Etiquetas de filas y columnas
        let label_font = FontId::proportional(13.0);
        for i in 0..9 {
            let col_center = Pos2::new(
                board_rect.min.x + (i as f32 + 0.5) * cell_size,
                board_rect.min.y - 12.0,
            );
            painter.text(
                col_center,
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                label_font.clone(),
                p.muted_text,
            );

            let row_center = Pos2::new(
                board_rect.min.x - 12.0,
                board_rect.min.y + (i as f32 + 0.5) * cell_size,
            );
            painter.text(
                row_center,
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                label_font.clone(),
                p.muted_text,
            );
        }

        // Fondo base del tablero
        painter.rect_filled(board_rect, 0.0_f32, p.board_bg);

        if self.game.paused {
            painter.rect_filled(board_rect, 0.0_f32, p.overlay_bg);
            painter.rect_stroke(board_rect, 0.0_f32, Stroke::new(3.0_f32, p.thick_line));
            painter.text(
                board_rect.center() - Vec2::new(0.0, 26.0),
                Align2::CENTER_CENTER,
                l.paused_overlay_title(),
                FontId::proportional(24.0),
                p.text,
            );
            let btn_rect = Rect::from_center_size(
                board_rect.center() + Vec2::new(0.0, 22.0),
                Vec2::new(172.0, 40.0),
            );
            let resp = ui.interact(btn_rect, ui.id().with("resume_overlay"), Sense::click());
            let fill = if resp.hovered() {
                p.cursor_border
            } else {
                p.accent
            };
            painter.rect_filled(btn_rect, 8.0_f32, fill);
            painter.text(
                btn_rect.center(),
                Align2::CENTER_CENTER,
                l.resume_btn(),
                FontId::proportional(14.0),
                p.accent_text,
            );
            if resp.clicked() {
                self.game.set_paused(false);
            }
            return;
        }

        let conflicts = self.game.puzzle.conflicts();
        let (cr, cc) = self.game.cursor;
        let selected_val = self.game.puzzle.get(cr, cc);
        let cursor_box = (cr / 3, cc / 3);

        // Evaluar animaciones activas
        let unit_shimmer = self.unit_anim.and_then(|(units, started)| {
            let t = started.elapsed().as_secs_f32() / 0.7;
            if t < 1.0 {
                Some((units, 1.0 - t))
            } else {
                None
            }
        });
        if unit_shimmer.is_none() {
            self.unit_anim = None;
        }

        let pulse = self.pulse_anim.and_then(|(cell, started)| {
            let t = started.elapsed().as_secs_f32() / 0.35;
            if t < 1.0 {
                Some((cell, t))
            } else {
                None
            }
        });
        if pulse.is_none() {
            self.pulse_anim = None;
        }

        let digit_font = FontId::proportional((cell_size * 0.56).round());
        let note_font = FontId::proportional((cell_size * 0.24).round());

        // Celdas y contenido
        for (r, conflict_row) in conflicts.iter().enumerate() {
            for (c, &is_conflict) in conflict_row.iter().enumerate() {
                let cell_rect = Rect::from_min_size(
                    Pos2::new(
                        board_rect.min.x + c as f32 * cell_size,
                        board_rect.min.y + r as f32 * cell_size,
                    ),
                    Vec2::splat(cell_size),
                );
                let val = self.game.puzzle.get(r, c);
                let is_fixed = self.game.fixed[r][c];
                let is_cursor = (r, c) == (cr, cc);
                let is_peer = r == cr || c == cc || (r / 3, c / 3) == cursor_box;
                let same_digit = selected_val != 0 && val == selected_val && !is_cursor;
                let is_error = is_conflict || (self.game.auto_check && self.game.is_wrong_cell(r, c));
                let alt_box = (r / 3 + c / 3) % 2 == 1;

                let fill = if is_error && !is_fixed {
                    p.error_bg
                } else if is_cursor {
                    p.cursor_bg
                } else if same_digit {
                    p.same_digit_bg
                } else if is_peer {
                    p.peer_bg
                } else if is_error {
                    p.error_bg
                } else if alt_box {
                    p.board_alt_bg
                } else {
                    p.board_bg
                };

                painter.rect_filled(cell_rect, 0.0_f32, fill);

                // Destello al completar fila, columna o caja 3x3
                if let Some((units, strength)) = unit_shimmer {
                    let hit = units.row == Some(r)
                        || units.col == Some(c)
                        || units.box_coords == Some((r / 3, c / 3));
                    if hit {
                        let alpha = (strength * 115.0) as u8;
                        let (sr, sg, sb) = p.shimmer_rgb;
                        painter.rect_filled(
                            cell_rect,
                            0.0_f32,
                            Color32::from_rgba_unmultiplied(sr, sg, sb, alpha),
                        );
                    }
                }

                if val != 0 {
                    let text_color = if is_error && !is_fixed {
                        p.error_text
                    } else if is_fixed {
                        p.fixed_text
                    } else {
                        p.user_text
                    };
                    painter.text(
                        cell_rect.center(),
                        Align2::CENTER_CENTER,
                        val.to_string(),
                        digit_font.clone(),
                        text_color,
                    );
                } else {
                    let mask = self.game.notes[r][c];
                    if mask != 0 {
                        let sub = cell_size / 3.0;
                        for d in 1..=9u8 {
                            if (mask & (1u16 << d)) != 0 {
                                let nr = (d - 1) / 3;
                                let nc = (d - 1) % 3;
                                let pos = Pos2::new(
                                    cell_rect.min.x + (nc as f32 + 0.5) * sub,
                                    cell_rect.min.y + (nr as f32 + 0.5) * sub,
                                );
                                let color = if selected_val != 0 && d == selected_val {
                                    p.accent
                                } else {
                                    p.note_text
                                };
                                painter.text(
                                    pos,
                                    Align2::CENTER_CENTER,
                                    d.to_string(),
                                    note_font.clone(),
                                    color,
                                );
                            }
                        }
                    }
                }
            }
        }

        // Líneas de cuadrícula (finas y gruesas)
        for i in 1..9 {
            let x = board_rect.min.x + i as f32 * cell_size;
            let y = board_rect.min.y + i as f32 * cell_size;
            let (width, color) = if i % 3 == 0 {
                (2.6_f32, p.thick_line)
            } else {
                (1.0_f32, p.thin_line)
            };
            let stroke = Stroke::new(width, color);
            painter.line_segment(
                [Pos2::new(x, board_rect.min.y), Pos2::new(x, board_rect.max.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(board_rect.min.x, y), Pos2::new(board_rect.max.x, y)],
                stroke,
            );
        }

        // Borde exterior grueso
        painter.rect_stroke(board_rect, 0.0_f32, Stroke::new(3.0_f32, p.thick_line));

        // Pulso animado en la última celda colocada
        if let Some(((pr, pc), t)) = pulse {
            let pulse_rect = Rect::from_min_size(
                Pos2::new(
                    board_rect.min.x + pc as f32 * cell_size,
                    board_rect.min.y + pr as f32 * cell_size,
                ),
                Vec2::splat(cell_size),
            )
            .shrink((1.0 - t) * 5.0);
            let alpha = ((1.0 - t) * 230.0) as u8;
            let color = Color32::from_rgba_unmultiplied(
                p.cursor_border.r(),
                p.cursor_border.g(),
                p.cursor_border.b(),
                alpha,
            );
            painter.rect_stroke(pulse_rect, 4.0_f32, Stroke::new(3.0_f32, color));
        }

        // Borde interior destacado para el cursor activo
        let cursor_rect = Rect::from_min_size(
            Pos2::new(
                board_rect.min.x + cc as f32 * cell_size,
                board_rect.min.y + cr as f32 * cell_size,
            ),
            Vec2::splat(cell_size),
        )
        .shrink(1.5);
        painter.rect_stroke(cursor_rect, 0.0_f32, Stroke::new(2.4_f32, p.cursor_border));

        // Interacción de ratón sobre el tablero
        let board_resp = ui.interact(board_rect, ui.id().with("sudoku_board"), Sense::click());
        if let Some(pos) = board_resp.interact_pointer_pos() {
            let col =
                (((pos.x - board_rect.min.x) / cell_size).floor() as isize).clamp(0, 8) as usize;
            let row =
                (((pos.y - board_rect.min.y) / cell_size).floor() as isize).clamp(0, 8) as usize;
            if board_resp.clicked() {
                self.game.cursor = (row, col);
            } else if board_resp.secondary_clicked() {
                self.game.cursor = (row, col);
                self.game.clear_cell();
            }
        }
    }

    fn draw_sidebar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let l = self.lang;
        let card = |ui: &mut egui::Ui, add_contents: &mut dyn FnMut(&mut egui::Ui)| {
            Frame::none()
                .fill(p.card_bg)
                .stroke(Stroke::new(1.0_f32, p.card_border))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::symmetric(14.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add_contents(ui);
                });
        };

        // Tarjeta de tiempo y estadísticas
        card(ui, &mut |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(l.time_header())
                            .size(10.5)
                            .color(p.muted_text),
                    );
                    ui.label(
                        RichText::new(format_duration(self.game.elapsed()))
                            .size(26.0)
                            .strong()
                            .color(p.text),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.game.paused {
                        l.resume_btn()
                    } else {
                        l.pause_btn()
                    };
                    let btn = egui::Button::new(RichText::new(label).size(12.5).color(p.text))
                        .fill(p.button_bg)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(108.0, 32.0));
                    if ui
                        .add_enabled(self.game.status == GameStatus::Playing, btn)
                        .clicked()
                    {
                        self.game.toggle_pause();
                    }
                });
            });

            ui.add_space(6.0);
            let filled = self.game.filled_count();
            let progress = filled as f32 / 81.0;
            ui.add(
                egui::ProgressBar::new(progress)
                    .text(l.cells_progress(filled))
                    .fill(p.accent),
            );

            ui.add_space(8.0);
            let diff_stats = self.stats.get(self.game.difficulty);
            let best_str = diff_stats
                .best_time_secs
                .map(format_secs)
                .unwrap_or_else(|| String::from("—"));

            egui::Grid::new("stats_grid")
                .num_columns(5)
                .spacing([10.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new(l.stat_moves()).size(10.5).color(p.muted_text));
                    ui.label(RichText::new(l.stat_errors()).size(10.5).color(p.muted_text));
                    ui.label(RichText::new(l.stat_hints()).size(10.5).color(p.muted_text));
                    ui.label(RichText::new(l.stat_best()).size(10.5).color(p.muted_text));
                    ui.label(RichText::new(l.stat_streak()).size(10.5).color(p.muted_text));
                    ui.end_row();

                    ui.label(
                        RichText::new(self.game.moves_count.to_string())
                            .size(13.5)
                            .strong()
                            .color(p.text),
                    );
                    let err_color = if self.game.mistakes_count > 0 {
                        p.error_text
                    } else {
                        p.text
                    };
                    ui.label(
                        RichText::new(self.game.mistakes_count.to_string())
                            .size(13.5)
                            .strong()
                            .color(err_color),
                    );
                    ui.label(
                        RichText::new(self.game.hints_used.to_string())
                            .size(13.5)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(best_str)
                            .size(13.5)
                            .strong()
                            .color(p.success),
                    );
                    ui.label(
                        RichText::new(format!("★ {}", diff_stats.current_streak))
                            .size(13.5)
                            .strong()
                            .color(p.warning),
                    );
                    ui.end_row();
                });
        });

        ui.add_space(10.0);

        // Herramientas de juego
        card(ui, &mut |ui| {
            let btn_w = (ui.available_width() - 8.0) / 2.0;
            let btn_size = Vec2::new(btn_w, 34.0);
            let playing = self.game.status == GameStatus::Playing && !self.game.paused;

            ui.horizontal(|ui| {
                let undo_color = if self.game.can_undo() {
                    p.text
                } else {
                    p.button_disabled_text
                };
                if ui
                    .add_enabled(
                        self.game.can_undo(),
                        egui::Button::new(RichText::new(l.undo_btn()).size(12.5).color(undo_color))
                            .fill(p.button_bg)
                            .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.undo();
                }

                let redo_color = if self.game.can_redo() {
                    p.text
                } else {
                    p.button_disabled_text
                };
                if ui
                    .add_enabled(
                        self.game.can_redo(),
                        egui::Button::new(RichText::new(l.redo_btn()).size(12.5).color(redo_color))
                            .fill(p.button_bg)
                            .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.redo();
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(RichText::new(l.clear_btn()).size(12.5).color(p.text))
                            .fill(p.button_bg)
                            .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.clear_cell();
                }

                let (notes_fill, notes_fg) = if self.game.notes_mode {
                    (p.accent, p.accent_text)
                } else {
                    (p.button_bg, p.text)
                };
                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(
                            RichText::new(l.notes_btn(self.game.notes_mode))
                                .size(12.5)
                                .strong()
                                .color(notes_fg),
                        )
                        .fill(notes_fill)
                        .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.toggle_notes_mode();
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(RichText::new(l.hint_btn()).size(12.5).color(p.warning))
                            .fill(p.button_bg)
                            .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.hint();
                    self.sync_edit_animations();
                    self.check_victory_recording();
                }

                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(
                            RichText::new(l.auto_notes_btn()).size(12.5).color(p.text),
                        )
                        .fill(p.button_bg)
                        .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.fill_all_notes();
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(RichText::new(l.check_btn()).size(12.5).color(p.text))
                            .fill(p.button_bg)
                            .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.game.check_board();
                }

                if ui
                    .add_enabled(
                        self.game.status == GameStatus::Playing,
                        egui::Button::new(
                            RichText::new(l.solve_btn())
                                .size(12.5)
                                .color(p.error_text),
                        )
                        .fill(p.button_bg)
                        .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.request_action(ConfirmAction::RevealSolution);
                }
            });
        });

        ui.add_space(10.0);

        // Teclado numérico 3x3
        card(ui, &mut |ui| {
            let cell_w = (ui.available_width() - 16.0) / 3.0;
            let cell_h = 46.0_f32;
            let playing = self.game.status == GameStatus::Playing && !self.game.paused;

            for row in 0..3 {
                ui.horizontal(|ui| {
                    for col in 0..3 {
                        let digit = (row * 3 + col + 1) as u8;
                        let rem = self.game.remaining_for_digit(digit);
                        let done = rem == 0;
                        let sub = if done {
                            String::from("✓")
                        } else {
                            format!("×{rem}")
                        };
                        let text_color = if done {
                            p.button_disabled_text
                        } else if self.game.notes_mode {
                            p.warning
                        } else {
                            p.text
                        };

                        let btn = egui::Button::new(
                            RichText::new(format!("{digit}\n{sub}"))
                                .size(15.0)
                                .strong()
                                .color(text_color),
                        )
                        .fill(if done { p.badge_bg } else { p.button_bg })
                        .rounding(Rounding::same(8.0))
                        .min_size(Vec2::new(cell_w, cell_h));

                        if ui.add_enabled(playing, btn).clicked() {
                            self.game.place_digit(digit);
                            self.sync_edit_animations();
                            self.check_victory_recording();
                        }
                    }
                });
                if row < 2 {
                    ui.add_space(4.0);
                }
            }
        });

        ui.add_space(10.0);

        // Opciones
        card(ui, &mut |ui| {
            ui.checkbox(
                &mut self.game.auto_check,
                RichText::new(l.opt_auto_check()).size(12.5).color(p.text),
            );
            ui.checkbox(
                &mut self.game.auto_clean_notes,
                RichText::new(l.opt_auto_clean()).size(12.5).color(p.text),
            );
        });
    }

    fn draw_help_diagram(&self, ui: &mut egui::Ui, p: &Palette) {
        let cell = 24.0_f32;
        let size = cell * 9.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let painter = ui.painter_at(rect.expand(2.0));

        let row_color = Color32::from_rgba_unmultiplied(59, 130, 246, 110);
        let col_color = Color32::from_rgba_unmultiplied(245, 158, 11, 110);
        let box_color = Color32::from_rgba_unmultiplied(16, 185, 129, 115);

        painter.rect_filled(rect, 4.0_f32, p.board_bg);

        for r in 0..9 {
            for c in 0..9 {
                let cr = Rect::from_min_size(
                    Pos2::new(rect.min.x + c as f32 * cell, rect.min.y + r as f32 * cell),
                    Vec2::splat(cell),
                );
                let in_row = r == 1;
                let in_col = c == 4;
                let in_box = (3..6).contains(&r) && c >= 6;
                if in_row {
                    painter.rect_filled(cr, 0.0_f32, row_color);
                } else if in_col {
                    painter.rect_filled(cr, 0.0_f32, col_color);
                } else if in_box {
                    painter.rect_filled(cr, 0.0_f32, box_color);
                } else if (r / 3 + c / 3) % 2 == 1 {
                    painter.rect_filled(cr, 0.0_f32, p.board_alt_bg);
                }
            }
        }

        // Líneas
        for i in 1..9 {
            let x = rect.min.x + i as f32 * cell;
            let y = rect.min.y + i as f32 * cell;
            let (w, col) = if i % 3 == 0 {
                (2.0_f32, p.thick_line)
            } else {
                (0.8_f32, p.thin_line)
            };
            let st = Stroke::new(w, col);
            painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], st);
            painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], st);
        }
        painter.rect_stroke(rect, 0.0_f32, Stroke::new(2.2_f32, p.thick_line));

        // Dígitos 1..9 de ejemplo en fila 1, columna 4 y caja derecha-media
        let font = FontId::proportional(11.5);
        for i in 0..9 {
            let d = (i + 1).to_string();
            painter.text(
                Pos2::new(rect.min.x + (i as f32 + 0.5) * cell, rect.min.y + 1.5 * cell),
                Align2::CENTER_CENTER,
                &d,
                font.clone(),
                p.text,
            );
            if i != 1 {
                let col_d = ((i + 3) % 9 + 1).to_string();
                painter.text(
                    Pos2::new(rect.min.x + 4.5 * cell, rect.min.y + (i as f32 + 0.5) * cell),
                    Align2::CENTER_CENTER,
                    col_d,
                    font.clone(),
                    p.text,
                );
            }
            let br = 3 + (i / 3);
            let bc = 6 + (i % 3);
            painter.text(
                Pos2::new(
                    rect.min.x + (bc as f32 + 0.5) * cell,
                    rect.min.y + (br as f32 + 0.5) * cell,
                ),
                Align2::CENTER_CENTER,
                &d,
                font.clone(),
                p.text,
            );
        }
    }

    fn draw_help_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.show_help_modal {
            return;
        }
        let l = self.lang;
        egui::Window::new(l.help_modal_title())
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(480.0);

                // Pestañas
                ui.horizontal(|ui| {
                    let tabs = [
                        (HelpTab::Rules, l.help_tab_rules()),
                        (HelpTab::Controls, l.help_tab_controls()),
                        (HelpTab::Tips, l.help_tab_tips()),
                    ];
                    for (tab, label) in tabs {
                        let active = self.help_tab == tab;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(13.0)
                                .strong()
                                .color(if active { p.accent_text } else { p.text }),
                        )
                        .fill(if active { p.accent } else { p.button_bg })
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(110.0, 30.0));
                        if ui.add(btn).clicked() {
                            self.help_tab = tab;
                        }
                    }
                });

                ui.add_space(10.0);

                match self.help_tab {
                    HelpTab::Rules => {
                        ui.label(RichText::new(l.help_rules_intro()).size(13.0).color(p.text));
                        ui.add_space(8.0);
                        ui.horizontal_top(|ui| {
                            self.draw_help_diagram(ui, p);
                            ui.add_space(14.0);
                            ui.vertical(|ui| {
                                ui.add_space(16.0);
                                ui.horizontal(|ui| {
                                    ui.colored_label(Color32::from_rgb(59, 130, 246), "■");
                                    ui.label(
                                        RichText::new(l.help_rule_row()).size(12.5).color(p.text),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.colored_label(Color32::from_rgb(245, 158, 11), "■");
                                    ui.label(
                                        RichText::new(l.help_rule_col()).size(12.5).color(p.text),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.colored_label(Color32::from_rgb(16, 185, 129), "■");
                                    ui.label(
                                        RichText::new(l.help_rule_box()).size(12.5).color(p.text),
                                    );
                                });
                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new(l.help_rules_footer())
                                        .size(11.5)
                                        .color(p.muted_text),
                                );
                            });
                        });
                    }
                    HelpTab::Controls => {
                        Frame::none()
                            .fill(p.board_bg)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(14.0, 12.0))
                            .show(ui, |ui| {
                                egui::Grid::new("help_controls_grid")
                                    .num_columns(2)
                                    .spacing([28.0, 7.0])
                                    .striped(true)
                                    .show(ui, |ui| {
                                        for (key, desc) in l.help_controls_rows() {
                                            ui.label(
                                                RichText::new(key)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(p.accent),
                                            );
                                            ui.label(
                                                RichText::new(desc).size(12.5).color(p.text),
                                            );
                                            ui.end_row();
                                        }
                                    });
                            });
                    }
                    HelpTab::Tips => {
                        for (title, body) in l.help_tips() {
                            Frame::none()
                                .fill(p.board_bg)
                                .stroke(Stroke::new(1.0_f32, p.card_border))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(title)
                                            .size(12.5)
                                            .strong()
                                            .color(p.warning),
                                    );
                                    ui.label(RichText::new(body).size(12.0).color(p.muted_text));
                                });
                            ui.add_space(5.0);
                        }
                    }
                }

                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(l.help_close_btn())
                                    .strong()
                                    .color(p.accent_text),
                            )
                            .fill(p.accent)
                            .rounding(Rounding::same(6.0))
                            .min_size(Vec2::new(148.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.show_help_modal = false;
                    }
                });
            });
    }

    fn draw_confirm_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(action) = self.confirm_action else {
            return;
        };
        let l = self.lang;

        let (title, body, confirm_label) = match action {
            ConfirmAction::NewDifficulty(d) => l.confirm_new_difficulty(d),
            ConfirmAction::NewGame => {
                let (t, b, c) = l.confirm_new_game();
                (t, b.to_string(), c)
            }
            ConfirmAction::Restart => {
                let (t, b, c) = l.confirm_restart();
                (t, b.to_string(), c)
            }
            ConfirmAction::RevealSolution => {
                let (t, b, c) = l.confirm_reveal();
                (t, b.to_string(), c)
            }
        };

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                ui.label(RichText::new(body).size(13.5).color(p.text));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(confirm_label)
                                    .strong()
                                    .color(p.accent_text),
                            )
                            .fill(p.accent)
                            .min_size(Vec2::new(124.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.execute_action(action);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(l.cancel_btn()).color(p.text))
                                .fill(p.button_bg)
                                .min_size(Vec2::new(100.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.confirm_action = None;
                    }
                });
            });
    }

    fn draw_confetti(&mut self, ctx: &egui::Context) {
        let Some((ref pieces, started)) = self.confetti else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f32();
        if elapsed > 6.5 {
            self.confetti = None;
            return;
        }
        let screen = ctx.screen_rect();
        let fade = if elapsed > 5.0 {
            1.0 - (elapsed - 5.0) / 1.5
        } else {
            1.0
        };
        let painter = ctx.layer_painter(LayerId::new(Order::Middle, egui::Id::new("confetti")));
        for piece in pieces {
            let x = screen.min.x
                + piece.x_frac * screen.width()
                + (elapsed * 2.4 + piece.phase).sin() * 24.0
                + piece.vx * elapsed * 0.25;
            let y = screen.min.y + piece.y_start + piece.vy * elapsed;
            if y >= screen.min.y - 20.0 && y <= screen.max.y + 20.0 {
                let color = Color32::from_rgba_unmultiplied(
                    piece.color.r(),
                    piece.color.g(),
                    piece.color.b(),
                    (220.0 * fade) as u8,
                );
                let rect = Rect::from_center_size(
                    Pos2::new(x, y),
                    Vec2::new(piece.size, piece.size * 0.55),
                );
                painter.rect_filled(rect, 1.5_f32, color);
            }
        }
    }

    fn draw_victory_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.show_victory_modal {
            return;
        }
        let l = self.lang;

        egui::Window::new(l.victory_title())
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(370.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(l.victory_heading())
                            .size(24.0)
                            .strong()
                            .color(p.success),
                    );
                    if self.new_best_record {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(l.victory_new_best())
                                .size(14.0)
                                .strong()
                                .color(p.warning),
                        );
                    }
                    ui.add_space(10.0);
                });

                egui::Grid::new("victory_stats")
                    .num_columns(2)
                    .spacing([24.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(l.difficulty_label()).color(p.muted_text));
                        ui.label(
                            RichText::new(l.difficulty_name(self.game.difficulty))
                                .strong()
                                .color(p.text),
                        );
                        ui.end_row();

                        ui.label(RichText::new(l.time_header()).color(p.muted_text));
                        ui.label(
                            RichText::new(format_duration(self.game.elapsed()))
                                .strong()
                                .color(p.text),
                        );
                        ui.end_row();

                        ui.label(RichText::new(l.victory_score()).color(p.muted_text));
                        ui.label(
                            RichText::new(self.game.score().to_string())
                                .strong()
                                .color(p.accent),
                        );
                        ui.end_row();

                        ui.label(RichText::new(l.stat_errors()).color(p.muted_text));
                        ui.label(
                            RichText::new(self.game.mistakes_count.to_string())
                                .strong()
                                .color(p.text),
                        );
                        ui.end_row();

                        ui.label(RichText::new(l.stat_hints()).color(p.muted_text));
                        ui.label(
                            RichText::new(self.game.hints_used.to_string())
                                .strong()
                                .color(p.text),
                        );
                        ui.end_row();
                    });

                ui.add_space(14.0);
                ui.label(
                    RichText::new(l.victory_play_again())
                        .size(12.5)
                        .color(p.muted_text),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for diff in ALL_DIFFICULTIES {
                        let btn = egui::Button::new(
                            RichText::new(l.difficulty_name(diff))
                                .size(12.0)
                                .strong()
                                .color(p.accent_text),
                        )
                        .fill(p.accent)
                        .min_size(Vec2::new(76.0, 30.0));
                        if ui.add(btn).clicked() {
                            self.start_new_game(diff, false);
                        }
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(l.victory_view_board()).color(p.text),
                            )
                            .fill(p.button_bg)
                            .min_size(Vec2::new(112.0, 30.0)),
                        )
                        .clicked()
                    {
                        self.show_victory_modal = false;
                    }
                });
            });
    }
}

impl eframe::App for SudokuApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = self.theme.palette();
        self.apply_theme_visuals(ctx, &p);
        self.handle_keyboard(ctx);

        let animating =
            self.pulse_anim.is_some() || self.unit_anim.is_some() || self.confetti.is_some();
        if animating {
            ctx.request_repaint();
        } else if self.game.status == GameStatus::Playing && !self.game.paused {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        let status_text = format_status(self.lang, &self.game.status_event);

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::none()
                    .fill(p.card_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .inner_margin(Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let msg_color = match self.game.status {
                        GameStatus::Won => p.success,
                        GameStatus::SolvedByComputer => p.warning,
                        GameStatus::Playing => p.text,
                    };
                    ui.label(
                        RichText::new(status_text)
                            .size(12.5)
                            .strong()
                            .color(msg_color),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(self.lang.shortcuts_bar())
                                .size(11.0)
                                .color(p.muted_text),
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.window_bg)
                    .inner_margin(Margin::symmetric(16.0, 12.0)),
            )
            .show(ctx, |ui| {
                self.draw_header(ctx, ui, &p);
                ui.add_space(12.0);

                ui.horizontal_top(|ui| {
                    ui.allocate_ui(Vec2::new(550.0, ui.available_height()), |ui| {
                        self.draw_board(ui, &p);
                    });
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        self.draw_sidebar(ui, &p);
                    });
                });
            });

        self.draw_confetti(ctx);
        self.draw_help_modal(ctx, &p);
        self.draw_confirm_modal(ctx, &p);
        self.draw_victory_modal(ctx, &p);
    }
}
