#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;

use eframe::egui;
use sudoku_rust::i18n::Language;
use sudoku_rust::stats::StatsStore;

fn main() -> eframe::Result<()> {
    let stats = StatsStore::load_from_path(&StatsStore::default_path());
    let initial_lang = Language::from_code(&stats.pref_language).unwrap_or(Language::Es);
    let title = initial_lang.window_title();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1060.0, 780.0])
            .with_min_inner_size([880.0, 660.0])
            .with_icon(gui::build_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(|_cc| Ok(Box::new(gui::SudokuApp::new()))),
    )
}
