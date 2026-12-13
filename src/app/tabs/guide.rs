use eframe::egui;
use egui::RichText;

use crate::app::{MouseInjectorApp, style};

impl MouseInjectorApp {
    pub(in crate::app) fn render_guide_tab(&mut self, ui: &mut egui::Ui) {
        style::heading(ui, "User Guide");
        ui.add_space(4.0);

        style::card(ui, style::CARD_STROKE, |ui| {
            let step = |ui: &mut egui::Ui, title: &str| {
                ui.label(RichText::new(title).strong().size(14.0));
            };

            step(ui, "1. Enable PINE in PCSX2");
            ui.add(egui::Label::new("• Open PCSX2 (1.7 or newer) > Settings > Advanced > check \"Enable PINE\" (keep the default slot/port 28011).").wrap());
            ui.add(
                egui::Label::new(
                    "• Restart PCSX2 if PINE was just enabled, then launch this injector.",
                )
                .wrap(),
            );

            ui.add_space(8.0);
            step(ui, "2. Injection Modes");
            ui.add(egui::Label::new("• AUTO: Automatically locks mouse to PCSX2 window while focused; releases cursor on Alt+Tab.").wrap());
            ui.add(
                egui::Label::new("• OFF: Disables injection and allows mouse to move freely.")
                    .wrap(),
            );

            ui.add_space(8.0);
            step(ui, "3. Sensitivity & Look");
            ui.add(
                egui::Label::new(
                    "• Sensitivity: Controls camera turning speed (default 100% = 20 units).",
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new("• Invert Pitch: Inverts vertical (up/down) look direction.")
                    .wrap(),
            );
        });
    }
}

