use eframe::egui;
use egui::{Color32, RichText, Vec2};
use std::sync::atomic::Ordering;

use crate::app::{style, MouseInjectorApp};
use crate::config::InjectionMode;

impl MouseInjectorApp {
    pub(in crate::app) fn render_injector_tab(&mut self, ui: &mut egui::Ui) {
        self.render_status_panel(ui);
        self.render_error_banner(ui);
        self.render_unsupported_banner(ui);
        ui.add_space(4.0);
        self.render_mode_buttons(ui);
        ui.add_space(6.0);
        ui.separator();
        self.render_settings(ui);
    }

    fn render_status_panel(&self, ui: &mut egui::Ui) {
        let connected = self.state.pcsx2_connected.load(Ordering::Relaxed);
        let pid = self.state.pcsx2_pid.load(Ordering::Relaxed);
        let emu_name = self.state.pcsx2_name.read().unwrap().clone();
        let focused = self.state.pcsx2_focused.load(Ordering::Relaxed);
        let game_name = self.state.active_game_name.read().unwrap().clone();
        let pine_connected = self.state.pine_connected.load(Ordering::Relaxed);
        let emu_version = self.state.emu_version.read().unwrap().clone();
        let paused = self.state.pcsx2_paused.load(Ordering::Relaxed);
        let unsupported = self.state.unsupported_serial.read().unwrap().clone();

        style::panel(ui, |ui| {
            style::section(ui, "SYSTEM STATUS");
            ui.add_space(4.0);

            if connected {
                style::row(
                    ui,
                    "Emulator:",
                    &format!("{} (PID: {})", emu_name, pid),
                    style::GOOD,
                );
            } else {
                style::row(ui, "Emulator:", "Searching for pcsx2-qt.exe...", style::SEARCH);
            }

            let (pine_text, pine_color) = if pine_connected {
                let text = if emu_version.is_empty() {
                    "Connected".to_string()
                } else {
                    format!("Connected ({})", emu_version)
                };
                (text, style::GOOD)
            } else if connected {
                ("Not connected".to_string(), style::BAD)
            } else {
                ("-".to_string(), Color32::GRAY)
            };
            style::row(ui, "PINE IPC:", &pine_text, pine_color);

            let (focus_text, focus_color) = if connected {
                if focused {
                    ("PCSX2 in Foreground", style::INFO)
                } else {
                    ("Background / Unfocused", style::IDLE)
                }
            } else {
                ("-", Color32::GRAY)
            };
            style::row(ui, "Window Focus:", focus_text, focus_color);

            let (game_text, game_color) = if let Some(serial) = unsupported {
                (
                    format!(
                        "Unsupported game ({}, {})",
                        crate::games::serial::region(&serial),
                        serial.trim()
                    ),
                    style::BAD,
                )
            } else {
                match game_name {
                    Some(game) if paused => (format!("{} - Paused", game), style::WARN),
                    Some(game) => (game, style::GAME),
                    None if connected => (
                        "Waiting for supported game in EE RAM...".to_string(),
                        style::WARN,
                    ),
                    None => ("-".to_string(), Color32::GRAY),
                }
            };
            style::row(ui, "Game Detected:", &game_text, game_color);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Config File:").size(13.0).color(style::LABEL));
                let avail_w = ui.available_width().max(60.0);
                ui.add_sized(
                    [avail_w, 18.0],
                    egui::Label::new(
                        RichText::new(&self.config_path).size(12.0).color(style::PATH),
                    )
                    .truncate(),
                )
                .on_hover_text(&self.config_path);
            });
        });
    }

    fn render_error_banner(&self, ui: &mut egui::Ui) {
        let msg = self.state.status_message.read().unwrap().clone();
        if let Some(msg) = msg {
            ui.add_space(6.0);
            style::frame(ui, style::ERR_FILL, style::ERR_STROKE, 8.0, 10.0, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(msg).size(12.5).color(style::ERR_TEXT)).wrap(),
                );
            });
        }
    }

    fn render_unsupported_banner(&self, ui: &mut egui::Ui) {
        let serial = self.state.unsupported_serial.read().unwrap().clone();
        if let Some(serial) = serial {
            ui.add_space(6.0);
            style::frame(ui, style::WARN_FILL, style::WARN_STROKE, 8.0, 10.0, |ui| {
                let msg = format!(
                    "This game is not registered for injection yet. Detected: {} ({}). Injection stays disabled - see the Compatibility tab for supported games.",
                    serial.trim(),
                    crate::games::serial::region(&serial)
                );
                ui.add(
                    egui::Label::new(RichText::new(msg).size(12.5).color(style::WARN_TEXT)).wrap(),
                );
            });
        }
    }

    fn render_mode_buttons(&mut self, ui: &mut egui::Ui) {
        let mode = self.state.get_mode();
        style::section(ui, "INJECTION MODE");

        ui.horizontal(|ui| {
            let off_selected = mode == InjectionMode::Off;
            let auto_selected = mode == InjectionMode::Auto;
            let btn_size = Vec2::new((ui.available_width() - 10.0) / 2.0, 36.0);

            let mode_btn = |label: &str, selected: bool, on_fill: Color32, on_text: Color32| {
                egui::Button::new(
                    RichText::new(label)
                        .size(14.0)
                        .strong()
                        .color(if selected { on_text } else { Color32::GRAY }),
                )
                .fill(if selected { on_fill } else { style::BTN_OFF })
                .min_size(btn_size)
            };

            if ui
                .add(mode_btn("OFF", off_selected, style::OFF_ON, Color32::WHITE))
                .clicked()
            {
                self.state.set_mode(InjectionMode::Off);
            }
            if ui
                .add(mode_btn("AUTO", auto_selected, style::AUTO_ON, Color32::BLACK))
                .clicked()
            {
                self.state.set_mode(InjectionMode::Auto);
            }
        });
    }

    fn render_settings(&mut self, ui: &mut egui::Ui) {
        style::section(ui, "SETTINGS");

        let mut sens = self.state.sensitivity.load(Ordering::Relaxed);
        ui.label(RichText::new(format!("Sensitivity: {}%", sens * 5)).size(13.0));

        ui.horizontal(|ui| {
            let step_btn = |label: &str| {
                egui::Button::new(RichText::new(label).strong()).min_size(Vec2::new(22.0, 20.0))
            };
            if ui.add(step_btn("-")).clicked() {
                sens = sens.saturating_sub(1).max(1);
                self.state.sensitivity.store(sens, Ordering::Relaxed);
            }
            if ui.add(egui::Slider::new(&mut sens, 1..=100)).changed() {
                self.state.sensitivity.store(sens, Ordering::Relaxed);
            }
            if ui.add(step_btn("+")).clicked() {
                sens = (sens + 1).min(100);
                self.state.sensitivity.store(sens, Ordering::Relaxed);
            }
            ui.label(
                RichText::new("units (20 = 100%)")
                    .size(12.0)
                    .color(style::MUTED),
            );
        });

        ui.add_space(2.0);

        let mut invert = self.state.invert_pitch.load(Ordering::Relaxed);
        if ui
            .checkbox(&mut invert, "Invert Vertical Look (Pitch)")
            .changed()
        {
            self.state.invert_pitch.store(invert, Ordering::Relaxed);
        }
    }
}