use eframe::egui;
use egui::RichText;

use crate::app::{MouseInjectorApp, style};

impl MouseInjectorApp {
    pub(in crate::app) fn render_about_tab(&mut self, ui: &mut egui::Ui) {
        style::heading(ui, "About");
        ui.add_space(4.0);

        style::card(ui, style::CARD_STROKE, |ui| {
            ui.label(
                RichText::new("PCSX2 Mouse Injector")
                    .size(16.0)
                    .strong()
                    .color(style::LINK),
            );
            style::body(ui, "Direct EE RAM camera injector for PCSX2 via PINE IPC");

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            let col2_max = (ui.available_width() - 95.0 - 16.0).max(100.0);
            egui::Grid::new("about_grid")
                .num_columns(2)
                .spacing([16.0, 8.0])
                .max_col_width(col2_max)
                .show(ui, |ui| {
                    let row = |ui: &mut egui::Ui, label: &str, value: &str| {
                        ui.label(RichText::new(label).strong());
                        ui.add(egui::Label::new(value).wrap());
                        ui.end_row();
                    };
                    row(ui, "Version:", "2.0.0");
                    row(ui, "Author:", "LievaL");
                    row(ui, "License:", "GPL-3.0");
                    row(ui, "Stack:", "Rust (egui + Win32 API)");
                    row(
                        ui,
                        "Repository:",
                        "https://github.com/Eszuri/pcsx2-mouse-injector",
                    );
                });
        });
    }
}

