#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Sudoku en Rust")
            .with_inner_size([1020.0, 750.0])
            .with_min_inner_size([880.0, 660.0])
            .with_icon(gui::build_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Sudoku en Rust",
        options,
        Box::new(|_cc| Ok(Box::new(gui::SudokuApp::new()))),
    )
}
