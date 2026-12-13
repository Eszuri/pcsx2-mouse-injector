use eframe::egui;
use egui::{Color32, RichText};

use crate::app::{style, MouseInjectorApp};

impl MouseInjectorApp {
    pub(in crate::app) fn render_compatibility_tab(&mut self, ui: &mut egui::Ui) {
        style::heading(ui, "Compatible Games");
        ui.label(
            RichText::new("Supported game:")
                .size(12.0)
                .color(Color32::from_rgb(140, 160, 180)),
        );
        ui.add_space(8.0);

        style::card(ui, style::COMPAT_STROKE, |ui| {
            ui.label(RichText::new("Black (PS2)").size(16.0).strong().color(Color32::WHITE));
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            let col2_max = (ui.available_width() - 90.0 - 16.0).max(100.0);
            egui::Grid::new("black_compat_grid")
                .num_columns(2)
                .spacing([16.0, 8.0])
                .max_col_width(col2_max)
                .show(ui, |ui| {
                    ui.label(RichText::new("Emulators:").strong());
                    ui.add(egui::Label::new("PCSX2 1.7 or newer (Qt builds) with PINE enabled").wrap());
                    ui.end_row();

                    ui.label(RichText::new(""));
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new("PCSX2 1.6 and older do not support PINE - it may still work on those versions, but bugs are possible.").wrap());
                        ui.add(egui::Label::new("If the application does not work on a specific version, you can report it").wrap());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.label("via a GitHub ");
                            ui.hyperlink_to("issue", "https://github.com/Eszuri/pcsx2-mouse-injector/issues");
                            ui.label(".");
                        });
                    });
                    ui.end_row();

                    ui.label(RichText::new("Regions:").strong());
                    ui.add(egui::Label::new("NTSC-U (SLUS-21376)").wrap());
                    ui.end_row();
                });
        });

        ui.add_space(12.0);

        style::frame(ui, style::COMPAT_FILL, style::COMPAT_STROKE_DIM, 6.0, 10.0, |ui| {
            style::body(ui, "Coming soon for other games...");
        });
    }
}