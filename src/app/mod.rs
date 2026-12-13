mod style;
mod tabs;

use eframe::egui;
use egui::{Color32, RichText, Vec2};
use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::config::{AppConfig, InjectionMode};
use crate::state::SharedState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Injector,
    Compatibility,
    Guide,
    About,
}

pub struct MouseInjectorApp {
    state: Arc<SharedState>,
    config_path: String,
    current_tab: Tab,
    last_saved_sens: u32,
    last_saved_invert: bool,
    last_saved_mode: InjectionMode,
}

impl MouseInjectorApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        state: Arc<SharedState>,
        config_path: String,
    ) -> Self {
        Self {
            last_saved_sens: state.sensitivity.load(Ordering::Relaxed),
            last_saved_invert: state.invert_pitch.load(Ordering::Relaxed),
            last_saved_mode: state.get_mode(),
            state,
            config_path,
            current_tab: Tab::Injector,
        }
    }

    fn check_and_save_config(&mut self) {
        let cur_mode = self.state.get_mode();
        let cur_sens = self.state.sensitivity.load(Ordering::Relaxed);
        let cur_invert = self.state.invert_pitch.load(Ordering::Relaxed);

        if cur_mode != self.last_saved_mode
            || cur_sens != self.last_saved_sens
            || cur_invert != self.last_saved_invert
        {
            self.last_saved_mode = cur_mode;
            self.last_saved_sens = cur_sens;
            self.last_saved_invert = cur_invert;

            AppConfig {
                mode: cur_mode,
                sensitivity: cur_sens,
                invert_pitch: cur_invert,
            }
            .save(&self.config_path);
        }
    }

    fn render_navbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let tabs = [
                (Tab::Injector, "Injector"),
                (Tab::Compatibility, "Compatibility"),
                (Tab::Guide, "Guide"),
                (Tab::About, "About"),
            ];

            let count = tabs.len() as f32;
            let spacing = (count - 1.0) * 6.0;
            let btn_width = ((ui.available_width() - spacing) / count).max(50.0);
            let btn_size = Vec2::new(btn_width, 28.0);

            for (tab, label) in tabs {
                let is_selected = self.current_tab == tab;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .size(12.5)
                        .strong()
                        .color(if is_selected { Color32::WHITE } else { style::DIM }),
                )
                .fill(if is_selected { style::NAV_ON } else { style::NAV_OFF })
                .min_size(btn_size);

                if ui.add(btn).clicked() {
                    self.current_tab = tab;
                }
            }
        });
    }
}

impl eframe::App for MouseInjectorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        self.check_and_save_config();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

            ui.vertical_centered(|ui| {
                ui.add_space(2.0);
                ui.heading(
                    RichText::new("PCSX2 Mouse Injector")
                        .size(20.0)
                        .strong()
                        .color(style::TITLE),
                );
            });

            ui.add_space(2.0);
            self.render_navbar(ui);
            ui.separator();

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match self.current_tab {
                        Tab::Injector => self.render_injector_tab(ui),
                        Tab::Compatibility => self.render_compatibility_tab(ui),
                        Tab::Guide => self.render_guide_tab(ui),
                        Tab::About => self.render_about_tab(ui),
                    }
                });
        });
    }
}