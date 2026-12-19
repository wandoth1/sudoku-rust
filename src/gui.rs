use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, Event, FontId, Frame, IconData, Id, Key, LayerId, Margin, Modal, Order,
    Pos2, Rect, RichText, Rounding, Sense, Shape, Stroke, Vec2,
};

use sudoku_rust::audio::{AudioEngine, MusicTrack, SfxKind};
use sudoku_rust::game::{CompletedUnits, Game, GameStatus, StatusEvent};
use sudoku_rust::generator::Difficulty;
use sudoku_rust::i18n::{
    format_status, format_tutor_suggestion, format_tutorial_feedback, Language,
};
use sudoku_rust::rng::Rng;
use sudoku_rust::stats::StatsStore;
use sudoku_rust::tutor::{self, HintReason, TutorSuggestion};
use sudoku_rust::tutorial::{TutorialFeedback, TutorialSession};

const ALL_DIFFICULTIES: [Difficulty; 4] = [
    Difficulty::Easy,
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Sakura,
    Kyoto,
    Dark,
    Emerald,
    Light,
    Sepia,
}

impl Theme {
    const ALL: [Theme; 6] = [
        Theme::Sakura,
        Theme::Kyoto,
        Theme::Dark,
        Theme::Emerald,
        Theme::Light,
        Theme::Sepia,
    ];

    fn code(&self) -> &'static str {
        match self {
            Theme::Sakura => "sakura",
            Theme::Kyoto => "kyoto",
            Theme::Dark => "dark",
            Theme::Emerald => "emerald",
            Theme::Light => "light",
            Theme::Sepia => "sepia",
        }
    }

    fn from_code(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "kyoto" => Theme::Kyoto,
            "dark" => Theme::Dark,
            "emerald" => Theme::Emerald,
            "light" => Theme::Light,
            "sepia" => Theme::Sepia,
            _ => Theme::Sakura,
        }
    }

    fn is_japanese(&self) -> bool {
        matches!(self, Theme::Sakura | Theme::Kyoto)
    }

    fn is_dark(&self) -> bool {
        matches!(self, Theme::Kyoto | Theme::Dark | Theme::Emerald)
    }

    fn palette(&self) -> Palette {
        match self {
            Theme::Sakura => Palette {
                window_bg: Color32::from_rgb(252, 243, 245),
                card_bg: Color32::from_rgba_unmultiplied(255, 250, 250, 236),
                card_border: Color32::from_rgb(228, 190, 198),
                board_bg: Color32::from_rgb(255, 252, 252),
                board_alt_bg: Color32::from_rgb(250, 233, 238),
                peer_bg: Color32::from_rgb(247, 217, 227),
                same_digit_bg: Color32::from_rgb(242, 198, 213),
                cursor_bg: Color32::from_rgb(243, 191, 208),
                cursor_border: Color32::from_rgb(200, 40, 56),
                error_bg: Color32::from_rgb(252, 205, 205),
                error_text: Color32::from_rgb(176, 20, 36),
                thin_line: Color32::from_rgb(226, 186, 196),
                thick_line: Color32::from_rgb(122, 42, 54),
                fixed_text: Color32::from_rgb(43, 27, 36),
                user_text: Color32::from_rgb(30, 58, 138),
                note_text: Color32::from_rgb(122, 76, 92),
                accent: Color32::from_rgb(200, 40, 56),
                accent_text: Color32::WHITE,
                gold_accent: Color32::from_rgb(212, 155, 53),
                card_top_bar: Color32::from_rgb(200, 40, 56),
                glow_accent: Color32::from_rgba_unmultiplied(212, 155, 53, 52),
                shadow_color: Color32::from_rgba_unmultiplied(92, 26, 40, 46),
                shimmer_rgb: (212, 155, 53),
                badge_bg: Color32::from_rgb(249, 228, 234),
                muted_text: Color32::from_rgb(130, 88, 98),
                text: Color32::from_rgb(48, 28, 36),
                success: Color32::from_rgb(28, 128, 86),
                warning: Color32::from_rgb(188, 122, 24),
                overlay_bg: Color32::from_rgba_premultiplied(252, 240, 243, 248),
                button_bg: Color32::from_rgb(248, 232, 236),
                button_disabled_text: Color32::from_rgb(188, 154, 164),
            },
            Theme::Kyoto => Palette {
                window_bg: Color32::from_rgb(18, 17, 38),
                card_bg: Color32::from_rgba_unmultiplied(26, 22, 46, 236),
                card_border: Color32::from_rgb(92, 62, 96),
                board_bg: Color32::from_rgb(24, 20, 44),
                board_alt_bg: Color32::from_rgb(34, 28, 60),
                peer_bg: Color32::from_rgb(46, 36, 77),
                same_digit_bg: Color32::from_rgb(68, 42, 86),
                cursor_bg: Color32::from_rgb(98, 40, 68),
                cursor_border: Color32::from_rgb(244, 190, 88),
                error_bg: Color32::from_rgb(104, 30, 48),
                error_text: Color32::from_rgb(255, 132, 148),
                thin_line: Color32::from_rgb(70, 54, 92),
                thick_line: Color32::from_rgb(244, 190, 88),
                fixed_text: Color32::from_rgb(247, 238, 242),
                user_text: Color32::from_rgb(255, 166, 201),
                note_text: Color32::from_rgb(186, 156, 188),
                accent: Color32::from_rgb(230, 57, 86),
                accent_text: Color32::WHITE,
                gold_accent: Color32::from_rgb(244, 190, 88),
                card_top_bar: Color32::from_rgb(244, 190, 88),
                glow_accent: Color32::from_rgba_unmultiplied(230, 57, 86, 52),
                shadow_color: Color32::from_rgba_unmultiplied(0, 0, 0, 128),
                shimmer_rgb: (244, 190, 88),
                badge_bg: Color32::from_rgb(46, 32, 64),
                muted_text: Color32::from_rgb(184, 162, 194),
                text: Color32::from_rgb(242, 232, 244),
                success: Color32::from_rgb(74, 222, 174),
                warning: Color32::from_rgb(244, 190, 88),
                overlay_bg: Color32::from_rgba_premultiplied(18, 17, 38, 246),
                button_bg: Color32::from_rgb(44, 34, 68),
                button_disabled_text: Color32::from_rgb(108, 92, 128),
            },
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
                gold_accent: Color32::from_rgb(96, 165, 250),
                card_top_bar: Color32::from_rgb(59, 130, 246),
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
                gold_accent: Color32::from_rgb(251, 191, 36),
                card_top_bar: Color32::from_rgb(16, 185, 129),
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
                gold_accent: Color32::from_rgb(37, 99, 235),
                card_top_bar: Color32::from_rgb(37, 99, 235),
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
                user_text: Color32::from_rgb(31, 78, 121),
                note_text: Color32::from_rgb(122, 98, 72),
                accent: Color32::from_rgb(161, 82, 28),
                accent_text: Color32::WHITE,
                gold_accent: Color32::from_rgb(180, 128, 42),
                card_top_bar: Color32::from_rgb(161, 82, 28),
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
    gold_accent: Color32,
    card_top_bar: Color32,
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

#[derive(Clone, Copy, Debug)]
struct SakuraPetal {
    x_frac: f32,
    y_offset: f32,
    speed_y: f32,
    sway_amp: f32,
    sway_freq: f32,
    rot_speed: f32,
    size: f32,
    phase: f32,
    tint: u8,
}

fn build_sakura_petals() -> Vec<SakuraPetal> {
    let mut rng = Rng::from_seed(0x5A4B_5552_4120_2026);
    let mut petals = Vec::with_capacity(32);
    for _ in 0..32 {
        petals.push(SakuraPetal {
            x_frac: (rng.next_u64() % 1000) as f32 / 1000.0,
            y_offset: (rng.next_u64() % 1000) as f32 / 1000.0,
            speed_y: 0.032 + (rng.next_u64() % 28) as f32 * 0.001,
            sway_amp: 14.0 + (rng.next_u64() % 22) as f32,
            sway_freq: 0.7 + (rng.next_u64() % 12) as f32 * 0.08,
            rot_speed: 0.8 + (rng.next_u64() % 16) as f32 * 0.1,
            size: 5.0 + (rng.next_u64() % 5) as f32,
            phase: (rng.next_u64() % 628) as f32 / 100.0,
            tint: (rng.next_u64() % 3) as u8,
        });
    }
    petals
}

fn build_confetti(seed: u64) -> Vec<ConfettiPiece> {
    let colors = [
        Color32::from_rgb(230, 57, 86),
        Color32::from_rgb(244, 190, 88),
        Color32::from_rgb(255, 166, 201),
        Color32::from_rgb(52, 211, 153),
        Color32::from_rgb(96, 165, 250),
        Color32::from_rgb(248, 224, 232),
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

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8;
    let g = (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8;
    let bl = (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8;
    Color32::from_rgb(r, g, bl)
}

/// Icono de ventana estilo sello japonés (Hanko) con puerta Torii y detalles de sakura.
pub fn build_window_icon() -> IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let gold_rim = x < 2 || x >= size - 2 || y < 2 || y >= size - 2;
            let top_beam = (8..=10).contains(&y) && (5..=26).contains(&x);
            let mid_beam = (14..=15).contains(&y) && (8..=23).contains(&x);
            let pillars = ((10..=25).contains(&y)) && (x == 10 || x == 11 || x == 20 || x == 21);
            let corner_sakura = (x <= 5 && y <= 5) || (x >= 26 && y >= 26);

            let color = if gold_rim {
                [244, 190, 88, 255]
            } else if top_beam || mid_beam || pillars {
                [255, 248, 244, 255]
            } else if corner_sakura {
                [255, 192, 212, 255]
            } else {
                [198, 38, 56, 255]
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

#[derive(Clone, Copy, Debug)]
struct ResponsiveLayout {
    board_size: f32,
    label_margin: f32,
    left_col_w: f32,
    sidebar_w: f32,
    gap: f32,
    side_pad: f32,
    scale: f32,
}

fn compute_layout(avail_w: f32, avail_h: f32, tutor_visible: bool) -> ResponsiveLayout {
    let tutor_h = if tutor_visible { 46.0 } else { 0.0 };
    let music_h = 74.0;
    let label_margin = (avail_h * 0.032).clamp(20.0, 30.0);
    let gap = (avail_w * 0.015).clamp(12.0, 28.0);
    let sidebar_w = (avail_w * 0.32).clamp(315.0, 520.0);

    let max_board_h = (avail_h - music_h - tutor_h - label_margin - 20.0).max(320.0);
    let max_board_w = (avail_w - sidebar_w - gap - label_margin - 18.0).max(320.0);
    let board_size = max_board_h.min(max_board_w).clamp(320.0, 1080.0);

    let left_col_w = board_size + label_margin + 18.0;
    let content_w = left_col_w + gap + sidebar_w;
    let side_pad = ((avail_w - content_w) * 0.5).max(0.0);
    let scale = (board_size / 480.0).clamp(0.92, 1.55);

    ResponsiveLayout {
        board_size,
        label_margin,
        left_col_w,
        sidebar_w,
        gap,
        side_pad,
        scale,
    }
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
    stats_save_blocked: bool,
    show_stats_warning: bool,
    confirm_action: Option<ConfirmAction>,
    show_help_modal: bool,
    help_tab: HelpTab,
    show_academy_modal: bool,
    modal_auto_paused: bool,
    tutorial: TutorialSession,
    active_tutor: Option<TutorSuggestion>,
    audio: AudioEngine,
    music_track: MusicTrack,
    music_enabled: bool,
    music_volume: u8,
    sfx_enabled: bool,
    show_victory_modal: bool,
    victory_recorded: bool,
    new_best_record: bool,
    victory_unranked_reason: Option<u8>, // 1 = assisted, 2 = already counted/revealed
    last_seen_edit_seq: u64,
    last_seen_board_rev: u64,
    last_seen_sfx_seq: u64,
    pulse_anim: Option<((usize, usize), Instant)>,
    unit_anim: Option<(CompletedUnits, Instant)>,
    confetti: Option<(Vec<ConfettiPiece>, Instant)>,
    petals: Vec<SakuraPetal>,
    started_at: Instant,
}

impl Default for SudokuApp {
    fn default() -> Self {
        Self::new()
    }
}

impl SudokuApp {
    pub fn new() -> Self {
        let (stats, stats_save_blocked) = match StatsStore::load_checked(&StatsStore::default_path()) {
            Ok(s) => (s, false),
            Err(_) => (StatsStore::default(), true),
        };
        let lang = Language::from_code(&stats.pref_language).unwrap_or(Language::Es);
        let theme = Theme::from_code(&stats.pref_theme);
        let difficulty = Difficulty::parse(&stats.pref_difficulty).unwrap_or(Difficulty::Medium);
        let music_track = MusicTrack::from_code(&stats.pref_music_track);
        let music_enabled = stats.pref_music_enabled;
        let music_volume = stats.pref_music_volume.min(100);
        let sfx_enabled = stats.pref_sfx_enabled;
        let audio = AudioEngine::new(
            music_track,
            music_enabled,
            music_volume as f32 / 100.0,
            sfx_enabled,
        );
        let seed = Rng::from_time().next_u64();
        let mut game = Game::new(difficulty, seed);
        game.auto_check = stats.pref_auto_check;
        game.auto_clean_notes = stats.pref_auto_clean_notes;
        Self {
            game,
            theme,
            lang,
            stats,
            stats_save_blocked,
            show_stats_warning: stats_save_blocked,
            confirm_action: None,
            show_help_modal: false,
            help_tab: HelpTab::Rules,
            show_academy_modal: false,
            modal_auto_paused: false,
            tutorial: TutorialSession::new(),
            active_tutor: None,
            audio,
            music_track,
            music_enabled,
            music_volume,
            sfx_enabled,
            show_victory_modal: false,
            victory_recorded: false,
            new_best_record: false,
            victory_unranked_reason: None,
            last_seen_edit_seq: 0,
            last_seen_board_rev: 0,
            last_seen_sfx_seq: 0,
            pulse_anim: None,
            unit_anim: None,
            confetti: None,
            petals: build_sakura_petals(),
            started_at: Instant::now(),
        }
    }

    fn save_preferences(&mut self) {
        if self.stats_save_blocked {
            return;
        }
        self.stats.pref_language = self.lang.code().to_string();
        self.stats.pref_theme = self.theme.code().to_string();
        self.stats.pref_music_track = self.music_track.code().to_string();
        self.stats.pref_music_enabled = self.music_enabled;
        self.stats.pref_music_volume = self.music_volume;
        self.stats.pref_sfx_enabled = self.sfx_enabled;
        self.stats.pref_auto_check = self.game.auto_check;
        self.stats.pref_auto_clean_notes = self.game.auto_clean_notes;
        self.stats.pref_difficulty = match self.game.difficulty {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
            Difficulty::Expert => "expert",
        }
        .to_string();
        let _ = self.stats.save_to_path(&StatsStore::default_path());
    }

    fn toggle_music(&mut self) {
        self.music_enabled = !self.music_enabled;
        self.audio.set_enabled(self.music_enabled);
        self.save_preferences();
    }

    fn set_music_track(&mut self, track: MusicTrack) {
        self.music_track = track;
        self.audio.set_track(track);
        self.save_preferences();
    }

    fn play_event_sfx(&self) {
        match self.game.status_event {
            StatusEvent::PlacedDigit { .. } | StatusEvent::HintPlaced { .. } => {
                self.audio.play_sfx(SfxKind::PlaceDigit);
            }
            StatusEvent::NoteToggled { .. } => self.audio.play_sfx(SfxKind::NoteToggle),
            StatusEvent::ConflictDetailed { .. }
            | StatusEvent::WrongDeadEnd { .. }
            | StatusEvent::WrongBreaksSolution { .. } => {
                self.audio.play_sfx(SfxKind::Error);
            }
            StatusEvent::UnitCompleted { .. } => self.audio.play_sfx(SfxKind::UnitComplete),
            StatusEvent::Won => self.audio.play_sfx(SfxKind::Victory),
            _ => {}
        }
    }

    fn sync_edit_animations(&mut self) {
        if self.game.board_rev != self.last_seen_board_rev {
            self.last_seen_board_rev = self.game.board_rev;
            self.active_tutor = None;
        }
        if self.game.sfx_seq != self.last_seen_sfx_seq {
            self.last_seen_sfx_seq = self.game.sfx_seq;
            self.play_event_sfx();
        }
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

    fn trigger_tutor(&mut self) {
        if self.game.status != GameStatus::Playing || self.game.paused {
            return;
        }
        let suggestion = tutor::suggest_next_move(
            &self.game.puzzle,
            &self.game.solution,
            &self.game.fixed,
        );
        if let Some(sug) = suggestion {
            self.game.cursor = (sug.row, sug.col);
        }
        self.active_tutor = suggestion;
    }

    fn apply_tutor(&mut self) {
        let Some(sug) = self.active_tutor.take() else {
            return;
        };
        if self.game.status != GameStatus::Playing || self.game.paused {
            return;
        }
        self.game.apply_tutor_placement(sug.row, sug.col, sug.digit);
        self.sync_edit_animations();
        self.check_victory_recording();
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
        self.victory_unranked_reason = None;
        self.last_seen_edit_seq = 0;
        self.last_seen_board_rev = 0;
        self.last_seen_sfx_seq = 0;
        self.pulse_anim = None;
        self.unit_anim = None;
        self.confetti = None;
        self.active_tutor = None;
        self.modal_auto_paused = false;
        self.save_preferences();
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
                self.active_tutor = None;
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
            if self.game.qualifies_for_record() {
                self.game.win_recorded_for_seed = true;
                self.victory_unranked_reason = None;
                let secs = self.game.elapsed().as_secs();
                self.new_best_record = self.stats.record_win(self.game.difficulty, secs);
                if !self.stats_save_blocked {
                    let _ = self.stats.save_to_path(&StatsStore::default_path());
                }
            } else if self.game.assisted {
                self.new_best_record = false;
                self.victory_unranked_reason = Some(1);
            } else {
                self.new_best_record = false;
                self.victory_unranked_reason = Some(2);
            }
            self.show_victory_modal = true;
            self.confetti = Some((build_confetti(self.game.seed), Instant::now()));
        }
    }

    fn apply_theme_visuals(&self, ctx: &egui::Context, p: &Palette) {
        let mut visuals = if self.theme.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = p.window_bg;
        visuals.window_fill = p.card_bg;
        visuals.extreme_bg_color = p.board_bg;
        visuals.faint_bg_color = p.board_alt_bg;
        visuals.window_stroke = Stroke::new(1.2_f32, p.card_border);
        visuals.widgets.noninteractive.bg_fill = p.card_bg;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.bg_fill = p.button_bg;
        visuals.widgets.inactive.weak_bg_fill = p.button_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.rounding = Rounding::same(6.0);
        visuals.widgets.hovered.bg_fill = p.same_digit_bg;
        visuals.widgets.hovered.weak_bg_fill = p.same_digit_bg;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.hovered.rounding = Rounding::same(6.0);
        visuals.widgets.active.bg_fill = p.accent;
        visuals.widgets.active.weak_bg_fill = p.accent;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
        visuals.widgets.active.rounding = Rounding::same(6.0);
        visuals.selection.bg_fill = p.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_text);
        visuals.override_text_color = Some(p.text);
        ctx.set_visuals(visuals);
    }

    fn sync_modal_pause(&mut self) {
        let modal_open =
            self.show_academy_modal || self.show_help_modal || self.confirm_action.is_some();
        if modal_open && self.game.status == GameStatus::Playing && !self.game.paused {
            self.game.set_paused(true);
            self.modal_auto_paused = true;
        } else if !modal_open && self.modal_auto_paused {
            self.modal_auto_paused = false;
            self.game.set_paused(false);
        }
    }

    fn opaque_modal_frame(&self, p: &Palette) -> Frame {
        let solid_bg = Color32::from_rgb(p.card_bg.r(), p.card_bg.g(), p.card_bg.b());
        Frame::none()
            .fill(solid_bg)
            .stroke(Stroke::new(1.6_f32, p.card_border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::same(18.0))
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        // Evita que escribir en campos de texto (p.ej. volumen) dispare jugadas (A3)
        if ctx.wants_keyboard_input() {
            return;
        }

        let events: Vec<(Key, Option<Key>, bool, egui::Modifiers)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Key {
                        key,
                        physical_key,
                        pressed: true,
                        repeat,
                        modifiers,
                    } => Some((*key, *physical_key, *repeat, *modifiers)),
                    _ => None,
                })
                .collect()
        });

        for (key, physical_key, repeat, modifiers) in events {
            if key == Key::F3 && !repeat {
                self.toggle_music();
                continue;
            }
            if key == Key::F1 && !repeat {
                self.show_academy_modal = false;
                self.show_help_modal = !self.show_help_modal;
                continue;
            }
            if key == Key::F2 && !repeat {
                self.show_help_modal = false;
                self.show_academy_modal = !self.show_academy_modal;
                continue;
            }

            if self.show_academy_modal {
                if key == Key::Escape && !repeat {
                    self.show_academy_modal = false;
                } else if !repeat {
                    let phys = physical_key.unwrap_or(key);
                    let digit = match phys {
                        Key::Num1 => Some(1),
                        Key::Num2 => Some(2),
                        Key::Num3 => Some(3),
                        Key::Num4 => Some(4),
                        Key::Num5 => Some(5),
                        Key::Num6 => Some(6),
                        Key::Num7 => Some(7),
                        Key::Num8 => Some(8),
                        Key::Num9 => Some(9),
                        _ => None,
                    };
                    if let Some(d) = digit {
                        self.handle_academy_digit(d);
                    }
                }
                continue;
            }

            if self.show_help_modal {
                if key == Key::Escape && !repeat {
                    self.show_help_modal = false;
                }
                continue;
            }

            if self.confirm_action.is_some() || self.show_victory_modal {
                if key == Key::Escape && !repeat {
                    self.confirm_action = None;
                    self.show_victory_modal = false;
                }
                continue;
            }

            if key == Key::P && !repeat {
                self.game.toggle_pause();
                continue;
            }
            if self.game.paused || self.game.status != GameStatus::Playing {
                continue;
            }

            let ctrl = modifiers.ctrl || modifiers.command;
            if ctrl && key == Key::Z && !repeat {
                self.game.undo();
                continue;
            }
            if ctrl && key == Key::Y && !repeat {
                self.game.redo();
                continue;
            }

            // Movimiento permite repetición mantenida
            match key {
                Key::ArrowUp | Key::W => {
                    self.game.move_cursor(-1, 0);
                    continue;
                }
                Key::ArrowDown | Key::S => {
                    self.game.move_cursor(1, 0);
                    continue;
                }
                Key::ArrowLeft | Key::A => {
                    self.game.move_cursor(0, -1);
                    continue;
                }
                Key::ArrowRight | Key::D => {
                    self.game.move_cursor(0, 1);
                    continue;
                }
                _ => {}
            }

            // Acciones de partida ignoran repetición mantenida (M2)
            if repeat {
                continue;
            }

            // Dígitos usando physical_key para compatibilidad con AZERTY (M18)
            let phys = physical_key.unwrap_or(key);
            match phys {
                Key::Num1 => self.game.place_digit(1),
                Key::Num2 => self.game.place_digit(2),
                Key::Num3 => self.game.place_digit(3),
                Key::Num4 => self.game.place_digit(4),
                Key::Num5 => self.game.place_digit(5),
                Key::Num6 => self.game.place_digit(6),
                Key::Num7 => self.game.place_digit(7),
                Key::Num8 => self.game.place_digit(8),
                Key::Num9 => self.game.place_digit(9),
                Key::Num0 | Key::Backspace | Key::Delete => self.game.clear_cell(),
                _ => match key {
                    Key::M => self.game.toggle_notes_mode(),
                    Key::H => self.game.hint(),
                    Key::U => self.game.undo(),
                    Key::C => {
                        self.game.check_board();
                    }
                    Key::T => self.trigger_tutor(),
                    _ => {}
                },
            }
        }

        self.sync_edit_animations();
        self.check_victory_recording();
    }

    fn handle_academy_digit(&mut self, d: u8) {
        if self.tutorial.try_place(d) {
            self.audio.play_sfx(SfxKind::UnitComplete);
            self.stats.mark_lesson_done(self.tutorial.lesson_index());
            if !self.stats_save_blocked {
                let _ = self.stats.save_to_path(&StatsStore::default_path());
            }
        } else if matches!(
            self.tutorial.feedback,
            TutorialFeedback::WrongConflict { .. }
                | TutorialFeedback::WrongNotSolution { .. }
                | TutorialFeedback::WrongCellFixed
                | TutorialFeedback::WrongCellEmpty
        ) {
            self.audio.play_sfx(SfxKind::Error);
        } else if matches!(self.tutorial.feedback, TutorialFeedback::GoodStep { .. }) {
            self.audio.play_sfx(SfxKind::PlaceDigit);
        }
    }

    fn draw_blossom(&self, painter: &egui::Painter, center: Pos2, radius: f32, dark: bool) {
        let petal_color = if dark {
            Color32::from_rgba_unmultiplied(255, 168, 200, 185)
        } else {
            Color32::from_rgba_unmultiplied(248, 152, 178, 195)
        };
        for i in 0..5 {
            let angle = (i as f32) * std::f32::consts::TAU / 5.0 - 0.3;
            let pos = Pos2::new(
                center.x + angle.cos() * radius * 0.72,
                center.y + angle.sin() * radius * 0.72,
            );
            painter.circle_filled(pos, radius * 0.46, petal_color);
        }
        let center_dot = if dark {
            Color32::from_rgb(244, 190, 88)
        } else {
            Color32::from_rgb(218, 146, 52)
        };
        painter.circle_filled(center, radius * 0.24, center_dot);
    }

    /// Fondo ilustrado vectorial japonés: cielo degradado, sol/luna, monte Fuji,
    /// olas Seigaiha, puerta Torii, ramas de cerezo y pétalos de sakura animados.
    fn draw_japanese_backdrop(&self, painter: &egui::Painter, rect: Rect) {
        let is_kyoto = self.theme == Theme::Kyoto;
        let w = rect.width();
        let h = rect.height();

        // 1. Degradado atmosférico del cielo
        let sky_top = if is_kyoto {
            Color32::from_rgb(16, 15, 38)
        } else {
            Color32::from_rgb(252, 224, 232)
        };
        let sky_bottom = if is_kyoto {
            Color32::from_rgb(56, 30, 62)
        } else {
            Color32::from_rgb(255, 248, 242)
        };
        let bands = 16usize;
        let band_h = h / bands as f32;
        for i in 0..bands {
            let t = i as f32 / (bands - 1) as f32;
            let band = Rect::from_min_size(
                Pos2::new(rect.min.x, rect.min.y + i as f32 * band_h),
                Vec2::new(w, band_h + 1.5),
            );
            painter.rect_filled(band, 0.0_f32, lerp_color(sky_top, sky_bottom, t));
        }

        // 2. Sol naciente (Sakura) o Luna llena (Kioto) con halo
        let orb_center = Pos2::new(rect.min.x + w * 0.78, rect.min.y + h * 0.24);
        let orb_r = (w.min(h) * 0.14).clamp(62.0, 110.0);
        if is_kyoto {
            painter.circle_filled(
                orb_center,
                orb_r * 1.48,
                Color32::from_rgba_unmultiplied(244, 190, 88, 22),
            );
            painter.circle_filled(
                orb_center,
                orb_r * 1.22,
                Color32::from_rgba_unmultiplied(244, 190, 88, 36),
            );
            painter.circle_filled(
                orb_center,
                orb_r,
                Color32::from_rgba_unmultiplied(246, 214, 128, 175),
            );
        } else {
            painter.circle_filled(
                orb_center,
                orb_r * 1.38,
                Color32::from_rgba_unmultiplied(228, 72, 88, 20),
            );
            painter.circle_filled(
                orb_center,
                orb_r,
                Color32::from_rgba_unmultiplied(224, 68, 84, 118),
            );
        }

        // 3. Silueta del monte Fuji con cima nevada
        let base_y = rect.max.y;
        let peak_y = rect.min.y + h * 0.56;
        let fuji_cx = rect.min.x + w * 0.34;
        let fuji_half_base = w * 0.36;
        let fuji_half_top = w * 0.045;
        let fuji_color = if is_kyoto {
            Color32::from_rgba_unmultiplied(38, 32, 68, 185)
        } else {
            Color32::from_rgba_unmultiplied(152, 134, 158, 92)
        };
        let fuji_points = vec![
            Pos2::new(fuji_cx - fuji_half_base, base_y),
            Pos2::new(fuji_cx - fuji_half_top, peak_y),
            Pos2::new(fuji_cx + fuji_half_top, peak_y),
            Pos2::new(fuji_cx + fuji_half_base, base_y),
        ];
        painter.add(Shape::convex_polygon(
            fuji_points,
            fuji_color,
            Stroke::NONE,
        ));

        let snow_y = peak_y + (base_y - peak_y) * 0.28;
        let snow_w = fuji_half_top + (fuji_half_base - fuji_half_top) * 0.28;
        let snow_color = if is_kyoto {
            Color32::from_rgba_unmultiplied(238, 224, 236, 130)
        } else {
            Color32::from_rgba_unmultiplied(255, 250, 252, 175)
        };
        // Cima nevada dividida en formas convexas limpias
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(fuji_cx - fuji_half_top, peak_y),
                Pos2::new(fuji_cx + fuji_half_top, peak_y),
                Pos2::new(fuji_cx + snow_w * 0.65, snow_y - 4.0),
                Pos2::new(fuji_cx - snow_w * 0.65, snow_y - 4.0),
            ],
            snow_color,
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(fuji_cx - snow_w * 0.65, snow_y - 4.0),
                Pos2::new(fuji_cx - snow_w * 0.25, snow_y - 4.0),
                Pos2::new(fuji_cx - snow_w * 0.95, snow_y + 2.0),
            ],
            snow_color,
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(fuji_cx + snow_w * 0.25, snow_y - 4.0),
                Pos2::new(fuji_cx + snow_w * 0.65, snow_y - 4.0),
                Pos2::new(fuji_cx + snow_w * 0.95, snow_y + 2.0),
            ],
            snow_color,
            Stroke::NONE,
        ));

        // 4. Olas tradicionales Seigaiha en el horizonte inferior
        let wave_color = if is_kyoto {
            Color32::from_rgba_unmultiplied(244, 190, 88, 28)
        } else {
            Color32::from_rgba_unmultiplied(200, 40, 56, 26)
        };
        let wave_r = 38.0_f32;
        let cols = (w / (wave_r * 1.6)).ceil() as usize + 2;
        for row in 0..2 {
            let cy = base_y - row as f32 * 20.0 + 10.0;
            let shift = if row % 2 == 1 { wave_r * 0.8 } else { 0.0 };
            for col in 0..cols {
                let cx = rect.min.x + col as f32 * wave_r * 1.6 - shift;
                for ring in [wave_r, wave_r * 0.68] {
                    let pts: Vec<Pos2> = (0..=14)
                        .map(|s| {
                            let a = std::f32::consts::PI + (s as f32 / 14.0) * std::f32::consts::PI;
                            Pos2::new(cx + a.cos() * ring, cy + a.sin() * ring)
                        })
                        .collect();
                    painter.add(Shape::line(pts, Stroke::new(1.2_f32, wave_color)));
                }
            }
        }

        // 5. Silueta de puerta Torii bermellón en el horizonte inferior derecho
        let torii_x = rect.min.x + w * 0.86;
        let torii_base = base_y - 6.0;
        let torii_h = (h * 0.24).clamp(110.0, 180.0);
        let torii_w = torii_h * 0.82;
        let torii_color = if is_kyoto {
            Color32::from_rgba_unmultiplied(214, 48, 72, 145)
        } else {
            Color32::from_rgba_unmultiplied(196, 36, 52, 128)
        };
        // Pilares (hashira)
        let pillar_w = torii_w * 0.085;
        for side in [-1.0_f32, 1.0_f32] {
            let px = torii_x + side * torii_w * 0.30;
            let p_rect = Rect::from_min_max(
                Pos2::new(px - pillar_w * 0.5, torii_base - torii_h * 0.86),
                Pos2::new(px + pillar_w * 0.5, torii_base),
            );
            painter.rect_filled(p_rect, 2.0_f32, torii_color);
        }
        // Viga inferior (nuki)
        let nuki_y = torii_base - torii_h * 0.68;
        painter.rect_filled(
            Rect::from_center_size(
                Pos2::new(torii_x, nuki_y),
                Vec2::new(torii_w * 0.88, pillar_w * 0.85),
            ),
            2.0_f32,
            torii_color,
        );
        // Viga superior curvada (kasagi) dividida en 3 quads convexos
        let kasagi_y = torii_base - torii_h * 0.88;
        painter.rect_filled(
            Rect::from_center_size(
                Pos2::new(torii_x, kasagi_y + 2.5),
                Vec2::new(torii_w * 0.54, 9.0),
            ),
            1.5_f32,
            torii_color,
        );
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(torii_x - torii_w * 0.58, kasagi_y - 10.0),
                Pos2::new(torii_x - torii_w * 0.25, kasagi_y - 2.0),
                Pos2::new(torii_x - torii_w * 0.25, kasagi_y + 7.0),
                Pos2::new(torii_x - torii_w * 0.52, kasagi_y - 1.0),
            ],
            torii_color,
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(torii_x + torii_w * 0.25, kasagi_y - 2.0),
                Pos2::new(torii_x + torii_w * 0.58, kasagi_y - 10.0),
                Pos2::new(torii_x + torii_w * 0.52, kasagi_y - 1.0),
                Pos2::new(torii_x + torii_w * 0.25, kasagi_y + 7.0),
            ],
            torii_color,
            Stroke::NONE,
        ));
        // Placa central (gakuzuka)
        painter.rect_filled(
            Rect::from_center_size(
                Pos2::new(torii_x, (kasagi_y + nuki_y) * 0.5 + 2.0),
                Vec2::new(pillar_w * 1.15, (nuki_y - kasagi_y) * 0.72),
            ),
            1.5_f32,
            torii_color,
        );

        // 6. Ramas de cerezo con flores en las esquinas superiores
        let branch_color = if is_kyoto {
            Color32::from_rgba_unmultiplied(64, 38, 62, 195)
        } else {
            Color32::from_rgba_unmultiplied(88, 48, 56, 150)
        };
        let left_branch = vec![
            Pos2::new(rect.min.x - 10.0, rect.min.y + 8.0),
            Pos2::new(rect.min.x + 80.0, rect.min.y + 38.0),
            Pos2::new(rect.min.x + 155.0, rect.min.y + 34.0),
            Pos2::new(rect.min.x + 218.0, rect.min.y + 62.0),
        ];
        painter.add(Shape::line(left_branch, Stroke::new(4.5_f32, branch_color)));
        for (bx, by, r) in [
            (62.0_f32, 32.0_f32, 11.0_f32),
            (108.0_f32, 42.0_f32, 9.5_f32),
            (152.0_f32, 32.0_f32, 12.0_f32),
            (194.0_f32, 52.0_f32, 10.0_f32),
            (226.0_f32, 65.0_f32, 8.5_f32),
        ] {
            self.draw_blossom(
                painter,
                Pos2::new(rect.min.x + bx, rect.min.y + by),
                r,
                is_kyoto,
            );
        }

        let right_branch = vec![
            Pos2::new(rect.max.x + 10.0, rect.min.y + 18.0),
            Pos2::new(rect.max.x - 90.0, rect.min.y + 44.0),
            Pos2::new(rect.max.x - 168.0, rect.min.y + 72.0),
        ];
        painter.add(Shape::line(right_branch, Stroke::new(4.2_f32, branch_color)));
        for (bx, by, r) in [
            (58.0_f32, 36.0_f32, 10.5_f32),
            (108.0_f32, 48.0_f32, 12.0_f32),
            (156.0_f32, 66.0_f32, 9.5_f32),
            (182.0_f32, 78.0_f32, 8.0_f32),
        ] {
            self.draw_blossom(
                painter,
                Pos2::new(rect.max.x - bx, rect.min.y + by),
                r,
                is_kyoto,
            );
        }

        // 7. Pétalos de sakura flotando suavemente
        let t = self.started_at.elapsed().as_secs_f32();
        for petal in &self.petals {
            let y_norm = (petal.y_offset + t * petal.speed_y) % 1.12 - 0.06;
            let py = rect.min.y + y_norm * h;
            let px = rect.min.x
                + petal.x_frac * w
                + (t * petal.sway_freq + petal.phase).sin() * petal.sway_amp;
            let angle = t * petal.rot_speed + petal.phase;
            let (sin_a, cos_a) = angle.sin_cos();
            let s = petal.size;
            let pts = [
                Vec2::new(0.0, -s),
                Vec2::new(s * 0.62, 0.0),
                Vec2::new(0.0, s * 0.88),
                Vec2::new(-s * 0.62, 0.0),
            ];
            let poly: Vec<Pos2> = pts
                .iter()
                .map(|v| {
                    Pos2::new(
                        px + v.x * cos_a - v.y * sin_a,
                        py + v.x * sin_a + v.y * cos_a,
                    )
                })
                .collect();

            let color = match (is_kyoto, petal.tint) {
                (true, 0) => Color32::from_rgba_unmultiplied(255, 178, 206, 155),
                (true, 1) => Color32::from_rgba_unmultiplied(248, 146, 184, 135),
                (true, _) => Color32::from_rgba_unmultiplied(255, 226, 236, 140),
                (false, 0) => Color32::from_rgba_unmultiplied(244, 142, 168, 165),
                (false, 1) => Color32::from_rgba_unmultiplied(252, 182, 200, 175),
                (false, _) => Color32::from_rgba_unmultiplied(234, 108, 136, 140),
            };
            painter.add(Shape::convex_polygon(poly, color, Stroke::NONE));
        }
    }

    fn draw_logo_badge(&self, ui: &mut egui::Ui, p: &Palette) {
        let size = 36.0_f32;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let painter = ui.painter_at(rect);

        if self.theme.is_japanese() {
            // Sello Hanko bermellón con borde dorado y puerta Torii
            painter.rect_filled(rect, 7.0_f32, p.accent);
            painter.rect_stroke(rect.shrink(1.5), 6.0_f32, Stroke::new(1.6_f32, p.gold_accent));

            let white = Color32::from_rgb(255, 248, 244);
            let cx = rect.center().x;
            // Viga superior
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(cx, rect.min.y + 11.0), Vec2::new(22.0, 3.2)),
                1.0_f32,
                white,
            );
            // Viga media
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(cx, rect.min.y + 16.5), Vec2::new(16.0, 2.2)),
                0.8_f32,
                white,
            );
            // Dos pilares
            for dx in [-5.8_f32, 5.8_f32] {
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx + dx, rect.min.y + 20.5), Vec2::new(2.8, 15.0)),
                    0.8_f32,
                    white,
                );
            }
            return;
        }

        // Logo geométrico estándar 3x3
        painter.rect_filled(rect, 8.0_f32, p.accent);
        let inner = rect.shrink(6.0_f32);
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
        let header_resp = Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.2_f32, p.card_border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                // Fila superior: Logo + título + selector idioma + Guía + ComboBox de 6 temas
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

                        // Selector directo de 6 temas
                        let current_theme_name = l.theme_name(self.theme.code());
                        let prev_theme = self.theme;
                        egui::ComboBox::from_id_salt("theme_selector")
                            .width(152.0)
                            .selected_text(
                                RichText::new(format!("{}: {}", l.theme_prefix(), current_theme_name))
                                    .size(11.5)
                                    .color(p.text),
                            )
                            .show_ui(ui, |ui| {
                                for t in Theme::ALL {
                                    ui.selectable_value(
                                        &mut self.theme,
                                        t,
                                        l.theme_name(t.code()),
                                    );
                                }
                            });
                        if self.theme != prev_theme {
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
                        .min_size(Vec2::new(108.0, 26.0));
                        if ui.add(help_btn).clicked() {
                            self.show_academy_modal = false;
                            self.show_help_modal = true;
                        }

                        ui.add_space(6.0);

                        // Botón Academia / Aprender (F2)
                        let done = self.stats.completed_lessons_count();
                        let learn_label = if done >= 5 {
                            format!("{} ✔", l.learn_btn())
                        } else if done > 0 {
                            format!("{} ({done}/5)", l.learn_btn())
                        } else {
                            l.learn_btn().to_string()
                        };
                        let learn_btn = egui::Button::new(
                            RichText::new(learn_label)
                                .size(12.0)
                                .strong()
                                .color(p.warning),
                        )
                        .fill(p.badge_bg)
                        .stroke(Stroke::new(1.2_f32, p.gold_accent))
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(112.0, 26.0));
                        if ui.add(learn_btn).on_hover_text("F2").clicked() {
                            self.show_help_modal = false;
                            self.show_academy_modal = true;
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
                        let label =
                            format!("{} {}", difficulty_stars(diff), l.difficulty_name(diff));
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

        // Franja superior de laca dorada/bermellón en temas japoneses
        if self.theme.is_japanese() {
            let r = header_resp.response.rect;
            let bar = Rect::from_min_max(
                Pos2::new(r.min.x + 12.0, r.min.y),
                Pos2::new(r.max.x - 12.0, r.min.y + 3.0),
            );
            ui.painter().rect_filled(bar, 1.5_f32, p.card_top_bar);
        }
    }

    fn draw_board(&mut self, ui: &mut egui::Ui, p: &Palette, layout: ResponsiveLayout) {
        let l = self.lang;
        let board_size = layout.board_size;
        let label_margin = layout.label_margin;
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

        let painter = ui.painter_at(outer_rect.expand(16.0));

        // Sombra suave y halo de acento alrededor del tablero
        let shadow_rect = board_rect.translate(Vec2::new(0.0, 6.0)).expand(5.0);
        painter.rect_filled(shadow_rect, 10.0_f32, p.shadow_color);
        painter.rect_filled(board_rect.expand(6.0), 8.0_f32, p.glow_accent);

        // Etiquetas de filas y columnas escaladas
        let label_font = FontId::proportional((12.5 * layout.scale).clamp(12.0, 18.0));
        let lbl_off = (label_margin * 0.55).max(11.0);
        for i in 0..9 {
            let col_center = Pos2::new(
                board_rect.min.x + (i as f32 + 0.5) * cell_size,
                board_rect.min.y - lbl_off,
            );
            painter.text(
                col_center,
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                label_font.clone(),
                p.muted_text,
            );

            let row_center = Pos2::new(
                board_rect.min.x - lbl_off,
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

                // Resaltado de la unidad explicada por el Modo Tutor
                if let Some(sug) = self.active_tutor {
                    let in_tutor_unit = match sug.reason {
                        HintReason::LastInRow { row } | HintReason::HiddenSingleRow { row } => {
                            r == row
                        }
                        HintReason::LastInCol { col } | HintReason::HiddenSingleCol { col } => {
                            c == col
                        }
                        HintReason::LastInBox { box_r, box_c }
                        | HintReason::HiddenSingleBox { box_r, box_c } => {
                            r / 3 == box_r && c / 3 == box_c
                        }
                        HintReason::NakedSingle => {
                            r == sug.row
                                || c == sug.col
                                || (r / 3, c / 3) == (sug.row / 3, sug.col / 3)
                        }
                        HintReason::PointingPair { box_r, box_c, .. } => {
                            (r / 3 == box_r && c / 3 == box_c) || r == sug.row || c == sug.col
                        }
                        HintReason::NakedPair { .. } => r == sug.row || c == sug.col,
                        HintReason::FixMistake | HintReason::AdvancedStep => {
                            r == sug.row && c == sug.col
                        }
                    };
                    if in_tutor_unit {
                        painter.rect_filled(
                            cell_rect,
                            0.0_f32,
                            Color32::from_rgba_unmultiplied(
                                p.gold_accent.r(),
                                p.gold_accent.g(),
                                p.gold_accent.b(),
                                56,
                            ),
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

        // Líneas de cuadrícula (finas y gruesas) escaladas
        let s = layout.scale;
        for i in 1..9 {
            let x = board_rect.min.x + i as f32 * cell_size;
            let y = board_rect.min.y + i as f32 * cell_size;
            let (width, color) = if i % 3 == 0 {
                (2.6_f32 * s, p.thick_line)
            } else {
                (1.0_f32 * s, p.thin_line)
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

        // Borde exterior (lacado bermellón + oro Kintsugi en temas japoneses)
        painter.rect_stroke(board_rect, 0.0_f32, Stroke::new(3.0_f32 * s, p.thick_line));
        if self.theme.is_japanese() {
            let lacquer_rect = board_rect.expand(4.5 * s);
            painter.rect_stroke(lacquer_rect, 3.0_f32, Stroke::new(2.2_f32 * s, p.accent));
            let gold_rect = board_rect.expand(7.5 * s);
            let gs = Stroke::new(2.2_f32 * s, p.gold_accent);
            let arm = 16.0_f32 * s;
            // 4 esquinas ornamentales doradas en L
            let corners = [
                (gold_rect.left_top(), 1.0_f32, 1.0_f32),
                (gold_rect.right_top(), -1.0_f32, 1.0_f32),
                (gold_rect.left_bottom(), 1.0_f32, -1.0_f32),
                (gold_rect.right_bottom(), -1.0_f32, -1.0_f32),
            ];
            for (pt, dx, dy) in corners {
                painter.line_segment([pt, Pos2::new(pt.x + dx * arm, pt.y)], gs);
                painter.line_segment([pt, Pos2::new(pt.x, pt.y + dy * arm)], gs);
            }
        }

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

        // Borde rojo en la celda con la que choca el último error
        if let Some((err_r, err_c)) = self.game.last_conflict_cell {
            let err_rect = Rect::from_min_size(
                Pos2::new(
                    board_rect.min.x + err_c as f32 * cell_size,
                    board_rect.min.y + err_r as f32 * cell_size,
                ),
                Vec2::splat(cell_size),
            )
            .shrink(2.5);
            painter.rect_stroke(err_rect, 2.0_f32, Stroke::new(2.8_f32, p.error_text));
        }

        // Borde dorado en la celda sugerida por el Modo Tutor
        if let Some(sug) = self.active_tutor {
            let tutor_rect = Rect::from_min_size(
                Pos2::new(
                    board_rect.min.x + sug.col as f32 * cell_size,
                    board_rect.min.y + sug.row as f32 * cell_size,
                ),
                Vec2::splat(cell_size),
            )
            .shrink(3.0);
            painter.rect_stroke(tutor_rect, 2.0_f32, Stroke::new(2.8_f32, p.gold_accent));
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

    fn draw_sidebar(&mut self, ui: &mut egui::Ui, p: &Palette, layout: ResponsiveLayout) {
        let l = self.lang;
        let s = layout.scale;
        let card_gap = (7.0 * s).clamp(5.0, 12.0);
        let pad_x = (13.0 * s).clamp(11.0, 18.0);
        let pad_y = (10.0 * s).clamp(8.0, 15.0);
        let card = |ui: &mut egui::Ui, add_contents: &mut dyn FnMut(&mut egui::Ui)| {
            Frame::none()
                .fill(p.card_bg)
                .stroke(Stroke::new(1.1_f32, p.card_border))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::symmetric(pad_x, pad_y))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        add_contents(ui);
                    });
                });
        };

        // Tarjeta de tiempo y estadísticas
        card(ui, &mut |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(l.time_header())
                            .size((10.5 * s).clamp(10.0, 13.0))
                            .color(p.muted_text),
                    );
                    ui.label(
                        RichText::new(format_duration(self.game.elapsed()))
                            .size((24.0 * s).clamp(22.0, 36.0))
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
                    .text(RichText::new(l.cells_progress(filled)).color(p.accent_text).strong())
                    .fill(p.accent),
            );

            ui.add_space(8.0);
            let diff_stats = self.stats.get(self.game.difficulty);
            let best_str = diff_stats
                .best_time_secs
                .map(format_secs)
                .unwrap_or_else(|| String::from("—"));

            let stat_lbl = (10.5 * s).clamp(10.0, 13.5);
            let stat_val = (13.0 * s).clamp(12.5, 18.0);
            egui::Grid::new("stats_grid")
                .num_columns(5)
                .spacing([10.0 * s, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new(l.stat_moves()).size(stat_lbl).color(p.muted_text));
                    ui.label(RichText::new(l.stat_errors()).size(stat_lbl).color(p.muted_text));
                    ui.label(RichText::new(l.stat_hints()).size(stat_lbl).color(p.muted_text));
                    ui.label(RichText::new(l.stat_best()).size(stat_lbl).color(p.muted_text));
                    ui.label(RichText::new(l.stat_streak()).size(stat_lbl).color(p.muted_text));
                    ui.end_row();

                    ui.label(
                        RichText::new(self.game.moves_count.to_string())
                            .size(stat_val)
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
                            .size(stat_val)
                            .strong()
                            .color(err_color),
                    );
                    ui.label(
                        RichText::new(self.game.hints_used.to_string())
                            .size(stat_val)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(best_str)
                            .size(stat_val)
                            .strong()
                            .color(p.success),
                    );
                    ui.label(
                        RichText::new(format!("★ {}", diff_stats.current_streak))
                            .size(stat_val)
                            .strong()
                            .color(p.warning),
                    );
                    ui.end_row();
                });
        });

        ui.add_space(card_gap);

        // Herramientas de juego
        card(ui, &mut |ui| {
            let btn_w = (ui.available_width() - 8.0) / 2.0;
            let btn_size = Vec2::new(btn_w, (30.0 * s).clamp(28.0, 44.0));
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
                        playing,
                        egui::Button::new(
                            RichText::new(l.tutor_btn())
                                .size(12.5)
                                .strong()
                                .color(p.gold_accent),
                        )
                        .fill(p.badge_bg)
                        .stroke(Stroke::new(1.0_f32, p.gold_accent))
                        .min_size(btn_size),
                    )
                    .clicked()
                {
                    self.trigger_tutor();
                }
            });

            ui.add_space(4.0);
            if ui
                .add_enabled(
                    self.game.status == GameStatus::Playing,
                    egui::Button::new(
                        RichText::new(l.solve_btn())
                            .size(12.0)
                            .color(p.error_text),
                    )
                    .fill(p.button_bg)
                    .min_size(Vec2::new(ui.available_width(), 28.0)),
                )
                .clicked()
            {
                self.request_action(ConfirmAction::RevealSolution);
            }
        });

        ui.add_space(card_gap);

        // Teclado numérico 3x3 (siempre visible y escalable, A8)
        card(ui, &mut |ui| {
            let cell_w = (ui.available_width() - 16.0) / 3.0;
            let cell_h = (38.0 * s).clamp(36.0, 62.0);
            let num_font = (15.0 * s).clamp(14.0, 22.0);
            let playing = self.game.status == GameStatus::Playing && !self.game.paused;

            for row in 0..3 {
                ui.horizontal(|ui| {
                    for col in 0..3 {
                        let digit = (row * 3 + col + 1) as u8;
                        let rem = self.game.remaining_for_digit(digit);
                        let done = rem == 0;
                        let sub = if done {
                            String::from("✔")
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
                                .size(num_font)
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

        ui.add_space(card_gap);

        // Opciones
        card(ui, &mut |ui| {
            let opt_font = (12.0 * s).clamp(11.5, 14.5);
            let ac = ui.checkbox(
                &mut self.game.auto_check,
                RichText::new(l.opt_auto_check()).size(opt_font).color(p.text),
            );
            let an = ui.checkbox(
                &mut self.game.auto_clean_notes,
                RichText::new(l.opt_auto_clean()).size(opt_font).color(p.text),
            );
            if ac.changed() || an.changed() {
                self.save_preferences();
            }
        });
    }

    fn draw_tutor_banner(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if self.game.paused {
            return;
        }
        let Some(sug) = self.active_tutor else {
            return;
        };
        let l = self.lang;
        Frame::none()
            .fill(p.badge_bg)
            .stroke(Stroke::new(1.5_f32, p.gold_accent))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(12.0, 7.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(l.tutor_card_title())
                            .size(11.5)
                            .strong()
                            .color(p.gold_accent),
                    );
                    ui.label(
                        RichText::new(format_tutor_suggestion(l, &sug))
                            .size(11.5)
                            .color(p.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("✖").size(11.0).color(p.muted_text),
                                )
                                .fill(p.button_bg)
                                .min_size(Vec2::new(22.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.active_tutor = None;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(l.tutor_apply_btn())
                                        .size(11.0)
                                        .strong()
                                        .color(p.accent_text),
                                )
                                .fill(p.accent)
                                .min_size(Vec2::new(62.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.apply_tutor();
                        }
                    });
                });
            });
        ui.add_space(6.0);
    }

    fn draw_music_bar(&mut self, ui: &mut egui::Ui, p: &Palette, layout: ResponsiveLayout) {
        let l = self.lang;
        let meter = self.audio.meter_level();
        let t_vis = self.started_at.elapsed().as_secs_f32();

        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.1_f32, p.card_border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Fila 1: Etiqueta + visualizador + ON/OFF + anterior/selector/siguiente
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("✨ {}", l.music_title()))
                            .size(12.5)
                            .strong()
                            .color(p.accent),
                    );

                    // Visualizador animado de 5 barras
                    let (vis_rect, _) =
                        ui.allocate_exact_size(Vec2::new(34.0, 16.0), Sense::hover());
                    let vis_painter = ui.painter_at(vis_rect);
                    for b in 0..5 {
                        let wave = if self.music_enabled {
                            ((t_vis * (4.0 + b as f32 * 1.1) + b as f32 * 1.4).sin() * 0.5 + 0.5)
                                * (0.35 + meter * 1.8).min(1.0)
                        } else {
                            0.12
                        };
                        let bh = (wave * 14.0).max(2.0);
                        let bar = Rect::from_min_max(
                            Pos2::new(vis_rect.min.x + b as f32 * 6.5, vis_rect.max.y - bh),
                            Pos2::new(vis_rect.min.x + b as f32 * 6.5 + 4.0, vis_rect.max.y),
                        );
                        let col = if self.music_enabled {
                            if b % 2 == 0 {
                                p.accent
                            } else {
                                p.gold_accent
                            }
                        } else {
                            p.button_disabled_text
                        };
                        vis_painter.rect_filled(bar, 1.5_f32, col);
                    }

                    // Botón claro Música: ON / OFF
                    let (status_fill, status_fg) = if self.music_enabled {
                        (p.accent, p.accent_text)
                    } else {
                        (p.button_bg, p.muted_text)
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(l.music_status_btn(self.music_enabled))
                                    .size(11.5)
                                    .strong()
                                    .color(status_fg),
                            )
                            .fill(status_fill)
                            .rounding(Rounding::same(6.0))
                            .min_size(Vec2::new(82.0, 24.0)),
                        )
                        .on_hover_text("F3")
                        .clicked()
                    {
                        self.toggle_music();
                    }

                    if ui
                        .add(
                            egui::Button::new(RichText::new("◀").size(11.0).color(p.text))
                                .fill(p.button_bg)
                                .min_size(Vec2::new(24.0, 24.0)),
                        )
                        .clicked()
                    {
                        self.music_enabled = true;
                        self.audio.set_enabled(true);
                        self.set_music_track(self.music_track.prev());
                    }

                    let mut selected: Option<MusicTrack> = if self.music_enabled {
                        Some(self.music_track)
                    } else {
                        None
                    };
                    let selected_text = match selected {
                        Some(t) => l.track_name(t),
                        None => l.music_off_option(),
                    };
                    let prev_selected = selected;
                    let combo_w = (layout.left_col_w - 295.0).clamp(145.0, 380.0);
                    egui::ComboBox::from_id_salt("music_track_selector")
                        .width(combo_w)
                        .selected_text(RichText::new(selected_text).size(11.5).color(p.text))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut selected, None, l.music_off_option());
                            ui.separator();
                            for track in MusicTrack::ALL {
                                ui.selectable_value(
                                    &mut selected,
                                    Some(track),
                                    l.track_name(track),
                                );
                            }
                        });
                    if selected != prev_selected {
                        match selected {
                            None => {
                                self.music_enabled = false;
                                self.audio.set_enabled(false);
                                self.save_preferences();
                            }
                            Some(track) => {
                                self.music_enabled = true;
                                self.audio.set_enabled(true);
                                self.set_music_track(track);
                            }
                        }
                    }

                    if ui
                        .add(
                            egui::Button::new(RichText::new("▶").size(11.0).color(p.text))
                                .fill(p.button_bg)
                                .min_size(Vec2::new(24.0, 24.0)),
                        )
                        .clicked()
                    {
                        self.music_enabled = true;
                        self.audio.set_enabled(true);
                        self.set_music_track(self.music_track.next());
                    }
                });

                ui.add_space(5.0);

                // Fila 2: Volumen + Efectos de sonido
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(l.volume_label())
                            .size(11.5)
                            .color(p.muted_text),
                    );
                    let vol_resp = ui.add(
                        egui::Slider::new(&mut self.music_volume, 0..=100)
                            .suffix("%")
                            .show_value(true),
                    );
                    if vol_resp.changed() {
                        self.audio.set_volume(self.music_volume as f32 / 100.0);
                    }
                    if vol_resp.drag_stopped() {
                        self.save_preferences();
                    }

                    ui.add_space(16.0);
                    let sfx_resp = ui.checkbox(
                        &mut self.sfx_enabled,
                        RichText::new(l.sfx_label()).size(11.5).color(p.text),
                    );
                    if sfx_resp.changed() {
                        self.audio.set_sfx_enabled(self.sfx_enabled);
                        self.save_preferences();
                    }
                });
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
        egui::Modal::new(Id::new("help_modal"))
            .frame(self.opaque_modal_frame(p))
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                ui.set_min_width(480.0);
                ui.label(
                    RichText::new(l.help_modal_title())
                        .size(18.0)
                        .strong()
                        .color(p.accent),
                );
                ui.add_space(8.0);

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

        egui::Modal::new(Id::new("confirm_modal"))
            .frame(self.opaque_modal_frame(p))
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                ui.label(RichText::new(title).size(17.0).strong().color(p.accent));
                ui.add_space(6.0);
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

        Modal::new(Id::new("victory_modal"))
            .frame(self.opaque_modal_frame(p))
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                ui.set_min_width(370.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(l.victory_title())
                            .size(13.0)
                            .color(p.muted_text),
                    );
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
                    } else if let Some(reason) = self.victory_unranked_reason {
                        ui.add_space(4.0);
                        let msg = if reason == 1 {
                            l.victory_assisted_note()
                        } else {
                            l.victory_already_counted()
                        };
                        ui.label(RichText::new(msg).size(12.0).color(p.muted_text));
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
        self.sync_modal_pause();

        let focused = ctx.input(|i| i.focused);
        let fast_anim =
            self.pulse_anim.is_some() || self.unit_anim.is_some() || self.confetti.is_some();
        if fast_anim && focused {
            ctx.request_repaint();
        } else if focused && !self.game.paused && self.theme.is_japanese() {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if focused && !self.game.paused && self.music_enabled {
            ctx.request_repaint_after(Duration::from_millis(60));
        } else if focused && self.game.status == GameStatus::Playing && !self.game.paused {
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
                if self.theme.is_japanese() {
                    let bg_rect = ui.max_rect().expand(16.0);
                    self.draw_japanese_backdrop(ui.painter(), bg_rect);
                }

                if self.show_stats_warning {
                    Frame::none()
                        .fill(p.error_bg)
                        .stroke(Stroke::new(1.0_f32, p.error_text))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.lang.stats_warning_banner())
                                        .size(12.0)
                                        .strong()
                                        .color(p.error_text),
                                );
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("✖").size(11.0))
                                            .fill(p.button_bg)
                                            .min_size(Vec2::new(22.0, 20.0)),
                                    )
                                    .clicked()
                                {
                                    self.show_stats_warning = false;
                                }
                            });
                        });
                    ui.add_space(6.0);
                }

                self.draw_header(ctx, ui, &p);
                ui.add_space(10.0);

                let tutor_visible = self.active_tutor.is_some() && !self.game.paused;
                let layout = compute_layout(
                    ui.available_width(),
                    ui.available_height(),
                    tutor_visible,
                );
                ui.horizontal_top(|ui| {
                    if layout.side_pad > 0.0 {
                        ui.add_space(layout.side_pad);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(layout.left_col_w, ui.available_height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            self.draw_board(ui, &p, layout);
                            ui.add_space(6.0);
                            self.draw_tutor_banner(ui, &p);
                            self.draw_music_bar(ui, &p, layout);
                        },
                    );
                    ui.add_space(layout.gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(layout.sidebar_w, ui.available_height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        self.draw_sidebar(ui, &p, layout);
                                    });
                                });
                        },
                    );
                });
            });

        self.draw_confetti(ctx);
        self.draw_academy_modal(ctx, &p);
        self.draw_help_modal(ctx, &p);
        self.draw_confirm_modal(ctx, &p);
        self.draw_victory_modal(ctx, &p);
    }
}

impl SudokuApp {
    fn draw_academy_board(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let cell = (ui.ctx().screen_rect().height() * 0.048).clamp(32.0, 52.0);
        let label_m = 18.0_f32;
        let size = cell * 9.0;
        let (outer, _) = ui.allocate_exact_size(Vec2::splat(size + label_m), Sense::hover());
        let rect = Rect::from_min_size(
            Pos2::new(outer.min.x + label_m, outer.min.y + label_m),
            Vec2::splat(size),
        );
        let resp = ui.interact(rect, ui.id().with("academy_board"), Sense::click());
        let painter = ui.painter_at(outer.expand(4.0));

        // Etiquetas 1–9 en fila y columna para que las coordenadas (F#, C#) sean claras (M9)
        let lbl_font = FontId::proportional(11.0);
        for i in 0..9 {
            painter.text(
                Pos2::new(rect.min.x + (i as f32 + 0.5) * cell, rect.min.y - 9.0),
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                lbl_font.clone(),
                p.muted_text,
            );
            painter.text(
                Pos2::new(rect.min.x - 9.0, rect.min.y + (i as f32 + 0.5) * cell),
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                lbl_font.clone(),
                p.muted_text,
            );
        }

        let step = self.tutorial.current_step().clone();
        let (cr, cc) = self.tutorial.cursor;

        painter.rect_filled(rect, 4.0_f32, p.board_bg);

        let digit_font = FontId::proportional((cell * 0.56).round());
        let note_font = FontId::proportional((cell * 0.27).round());

        for r in 0..9 {
            for c in 0..9 {
                let cr_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + c as f32 * cell, rect.min.y + r as f32 * cell),
                    Vec2::splat(cell),
                );
                let val = self.tutorial.board.get(r, c);
                let is_target = self.tutorial.is_target_cell(r, c);
                let is_blocker = step.blocker_cells.contains(&(r, c));
                let is_blocked = step.blocked_cells.contains(&(r, c));
                let is_conflict = self.tutorial.last_conflict_cell == Some((r, c));
                let is_unit = step.highlight_row == Some(r)
                    || step.highlight_col == Some(c)
                    || step.highlight_box == Some((r / 3, c / 3));
                let alt_box = (r / 3 + c / 3) % 2 == 1;

                let fill = if is_conflict {
                    p.error_bg
                } else if (r, c) == (cr, cc) {
                    p.cursor_bg
                } else if is_blocker {
                    Color32::from_rgba_unmultiplied(
                        p.gold_accent.r(),
                        p.gold_accent.g(),
                        p.gold_accent.b(),
                        72,
                    )
                } else if is_blocked {
                    Color32::from_rgba_unmultiplied(
                        p.error_text.r(),
                        p.error_text.g(),
                        p.error_text.b(),
                        46,
                    )
                } else if is_unit {
                    p.peer_bg
                } else if alt_box {
                    p.board_alt_bg
                } else {
                    p.board_bg
                };

                painter.rect_filled(cr_rect, 0.0_f32, fill);

                if val != 0 {
                    let fg = if is_conflict {
                        p.error_text
                    } else if is_target {
                        p.success
                    } else {
                        p.fixed_text
                    };
                    painter.text(
                        cr_rect.center(),
                        Align2::CENTER_CENTER,
                        val.to_string(),
                        digit_font.clone(),
                        fg,
                    );
                } else if is_blocked {
                    painter.text(
                        cr_rect.center(),
                        Align2::CENTER_CENTER,
                        "×",
                        digit_font.clone(),
                        p.error_text,
                    );
                } else {
                    let mask = self.tutorial.notes[r][c];
                    if mask != 0 {
                        let sub = cell / 3.0;
                        for d in 1..=9u8 {
                            if (mask & (1u16 << d)) != 0 {
                                let nr = (d - 1) / 3;
                                let nc = (d - 1) % 3;
                                let pos = Pos2::new(
                                    cr_rect.min.x + (nc as f32 + 0.5) * sub,
                                    cr_rect.min.y + (nr as f32 + 0.5) * sub,
                                );
                                painter.text(
                                    pos,
                                    Align2::CENTER_CENTER,
                                    d.to_string(),
                                    note_font.clone(),
                                    p.accent,
                                );
                            }
                        }
                    } else if is_target {
                        painter.text(
                            cr_rect.center(),
                            Align2::CENTER_CENTER,
                            "?",
                            digit_font.clone(),
                            p.gold_accent,
                        );
                    }
                }
            }
        }

        // Líneas del mini tablero
        for i in 1..9 {
            let x = rect.min.x + i as f32 * cell;
            let y = rect.min.y + i as f32 * cell;
            let (w, col) = if i % 3 == 0 {
                (2.2_f32, p.thick_line)
            } else {
                (0.9_f32, p.thin_line)
            };
            let st = Stroke::new(w, col);
            painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], st);
            painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], st);
        }
        painter.rect_stroke(rect, 0.0_f32, Stroke::new(2.5_f32, p.thick_line));

        // Borde dorado sobre las celdas objetivo aún vacías
        for &(tr, tc, expected) in &step.targets {
            if self.tutorial.board.get(tr, tc) != expected {
                let t_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + tc as f32 * cell, rect.min.y + tr as f32 * cell),
                    Vec2::splat(cell),
                )
                .shrink(2.0);
                painter.rect_stroke(t_rect, 2.0_f32, Stroke::new(2.6_f32, p.gold_accent));
            }
        }

        // Borde cursor
        let c_rect = Rect::from_min_size(
            Pos2::new(rect.min.x + cc as f32 * cell, rect.min.y + cr as f32 * cell),
            Vec2::splat(cell),
        )
        .shrink(1.0);
        painter.rect_stroke(c_rect, 0.0_f32, Stroke::new(2.0_f32, p.cursor_border));

        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let col = (((pos.x - rect.min.x) / cell).floor() as isize).clamp(0, 8) as usize;
                let row = (((pos.y - rect.min.y) / cell).floor() as isize).clamp(0, 8) as usize;
                self.tutorial.select_cell(row, col);
            }
        }
    }

    fn draw_academy_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.show_academy_modal {
            return;
        }
        let l = self.lang;
        let idx = self.tutorial.lesson_index();
        let total = self.tutorial.lesson_count();
        let kind = self.tutorial.current_step().kind;
        let (title, body, goal) = l.academy_lesson_copy(kind);
        let fb = self.tutorial.feedback;
        let all_done = self.stats.completed_lessons_count() >= total;

        Modal::new(Id::new("academy_modal"))
            .frame(self.opaque_modal_frame(p))
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                ui.set_min_width(660.0);
                ui.label(
                    RichText::new(l.academy_title())
                        .size(18.0)
                        .strong()
                        .color(p.accent),
                );
                ui.add_space(6.0);

                // Barra de lecciones 1..5
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(l.academy_progress(idx, total))
                            .size(12.5)
                            .strong()
                            .color(p.muted_text),
                    );
                    ui.add_space(10.0);
                    for i in 0..total {
                        let active = i == idx;
                        let done = self.stats.is_lesson_done(i);
                        let label = if done {
                            format!("{} ✔", i + 1)
                        } else {
                            format!("{}", i + 1)
                        };
                        let fill = if active {
                            p.accent
                        } else if done {
                            p.badge_bg
                        } else {
                            p.button_bg
                        };
                        let fg = if active {
                            p.accent_text
                        } else if done {
                            p.success
                        } else {
                            p.text
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(label).size(12.0).strong().color(fg),
                                )
                                .fill(fill)
                                .rounding(Rounding::same(6.0))
                                .min_size(Vec2::new(42.0, 26.0)),
                            )
                            .clicked()
                        {
                            self.tutorial.select_lesson(i);
                        }
                    }
                });

                ui.add_space(10.0);

                ui.horizontal_top(|ui| {
                    // Columna izquierda: tablero interactivo + botones 1-9
                    ui.vertical(|ui| {
                        self.draw_academy_board(ui, p);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            for d in 1..=9u8 {
                                if ui
                                    .add_enabled(
                                        !self.tutorial.is_complete(),
                                        egui::Button::new(
                                            RichText::new(d.to_string())
                                                .size(14.0)
                                                .strong()
                                                .color(p.text),
                                        )
                                        .fill(p.button_bg)
                                        .rounding(Rounding::same(6.0))
                                        .min_size(Vec2::new(32.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    self.handle_academy_digit(d);
                                }
                            }
                        });
                    });

                    ui.add_space(16.0);

                    // Columna derecha: explicación + feedback + navegación
                    ui.vertical(|ui| {
                        ui.set_min_width(290.0);
                        ui.label(RichText::new(title).size(17.0).strong().color(p.accent));
                        ui.add_space(8.0);

                        Frame::none()
                            .fill(p.board_bg)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(body).size(12.5).color(p.text));
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(goal).size(12.5).strong().color(p.gold_accent),
                                );
                            });

                        ui.add_space(10.0);

                        let fb_color = match fb {
                            TutorialFeedback::LessonComplete | TutorialFeedback::GoodStep { .. } => {
                                p.success
                            }
                            TutorialFeedback::WrongConflict { .. }
                            | TutorialFeedback::WrongNotSolution { .. }
                            | TutorialFeedback::WrongCellFixed
                            | TutorialFeedback::WrongCellEmpty => p.error_text,
                            TutorialFeedback::Prompt => p.muted_text,
                        };
                        Frame::none()
                            .fill(p.badge_bg)
                            .stroke(Stroke::new(1.2_f32, fb_color))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(format_tutorial_feedback(l, &fb))
                                        .size(12.5)
                                        .strong()
                                        .color(fb_color),
                                );
                            });

                        if all_done {
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(l.academy_graduated_banner())
                                    .size(12.5)
                                    .strong()
                                    .color(p.success),
                            );
                        }

                        ui.add_space(14.0);

                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    idx > 0,
                                    egui::Button::new(
                                        RichText::new(l.academy_prev_btn()).size(12.0).color(p.text),
                                    )
                                    .fill(p.button_bg)
                                    .min_size(Vec2::new(88.0, 30.0)),
                                )
                                .clicked()
                            {
                                self.tutorial.select_lesson(idx - 1);
                            }

                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(l.academy_reset_btn()).size(12.0).color(p.text),
                                    )
                                    .fill(p.button_bg)
                                    .min_size(Vec2::new(88.0, 30.0)),
                                )
                                .clicked()
                            {
                                self.tutorial.reset_current();
                            }

                            if idx + 1 < total {
                                let next_fill = if self.tutorial.is_complete() {
                                    p.accent
                                } else {
                                    p.button_bg
                                };
                                let next_fg = if self.tutorial.is_complete() {
                                    p.accent_text
                                } else {
                                    p.text
                                };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(l.academy_next_btn())
                                                .size(12.0)
                                                .strong()
                                                .color(next_fg),
                                        )
                                        .fill(next_fill)
                                        .min_size(Vec2::new(98.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    self.tutorial.select_lesson(idx + 1);
                                }
                            }
                        });

                        if self.tutorial.is_complete() && (idx + 1 == total || all_done) {
                            ui.add_space(10.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(l.academy_start_easy_btn())
                                            .size(13.0)
                                            .strong()
                                            .color(p.accent_text),
                                    )
                                    .fill(p.accent)
                                    .rounding(Rounding::same(6.0))
                                    .min_size(Vec2::new(220.0, 34.0)),
                                )
                                .clicked()
                            {
                                self.show_academy_modal = false;
                                self.request_action(ConfirmAction::NewDifficulty(Difficulty::Easy));
                            }
                        }

                        ui.add_space(10.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(l.academy_close_btn()).size(12.0).color(p.muted_text),
                                )
                                .fill(p.button_bg)
                                .min_size(Vec2::new(88.0, 28.0)),
                            )
                            .clicked()
                        {
                            self.show_academy_modal = false;
                        }
                    });
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_layout_scales_across_resolutions() {
        let compact = compute_layout(848.0, 505.0, false);
        assert!(compact.board_size >= 340.0);
        assert!(compact.left_col_w + compact.gap + compact.sidebar_w <= 848.0 + 1.0);

        let default = compute_layout(1028.0, 625.0, false);
        assert!(default.board_size >= 480.0);
        assert!(default.left_col_w + default.gap + default.sidebar_w <= 1028.0 + 1.0);

        let fhd = compute_layout(1888.0, 910.0, false);
        assert!(fhd.board_size >= 700.0);
        assert!(fhd.sidebar_w <= 520.0);
        assert!(fhd.side_pad > 0.0);

        let qhd = compute_layout(2528.0, 1260.0, false);
        assert!(qhd.board_size >= 900.0 && qhd.board_size <= 1080.0);
        assert!(qhd.side_pad > 0.0);
    }
}
