use eframe::egui;
use egui::{Color32, RichText, Stroke, Ui};

pub const TITLE: Color32 = Color32::from_rgb(225, 235, 245);
pub const SECTION: Color32 = Color32::from_rgb(120, 140, 165);
pub const LABEL: Color32 = Color32::LIGHT_GRAY;
pub const MUTED: Color32 = Color32::from_rgb(160, 175, 190);
pub const DIM: Color32 = Color32::from_rgb(170, 180, 195);
pub const IDLE: Color32 = Color32::from_rgb(160, 160, 170);

pub const GOOD: Color32 = Color32::from_rgb(70, 210, 120);
pub const GAME: Color32 = Color32::from_rgb(80, 220, 140);
pub const WARN: Color32 = Color32::from_rgb(230, 170, 60);
pub const SEARCH: Color32 = Color32::from_rgb(240, 180, 50);
pub const BAD: Color32 = Color32::from_rgb(240, 120, 90);
pub const INFO: Color32 = Color32::from_rgb(80, 190, 255);
pub const LINK: Color32 = Color32::from_rgb(80, 170, 240);
pub const PATH: Color32 = Color32::from_rgb(140, 180, 220);

pub const PANEL_FILL: Color32 = Color32::from_rgb(24, 28, 36);
pub const PANEL_STROKE: Color32 = Color32::from_rgb(42, 48, 60);
pub const CARD_FILL: Color32 = Color32::from_rgb(22, 26, 34);
pub const CARD_STROKE: Color32 = Color32::from_rgb(40, 46, 58);
pub const COMPAT_STROKE: Color32 = Color32::from_rgb(45, 110, 75);
pub const COMPAT_FILL: Color32 = Color32::from_rgb(26, 30, 38);
pub const COMPAT_STROKE_DIM: Color32 = Color32::from_rgb(45, 52, 65);
pub const ERR_FILL: Color32 = Color32::from_rgb(45, 24, 26);
pub const ERR_STROKE: Color32 = Color32::from_rgb(160, 65, 65);
pub const ERR_TEXT: Color32 = Color32::from_rgb(240, 160, 150);
pub const WARN_FILL: Color32 = Color32::from_rgb(45, 38, 22);
pub const WARN_STROKE: Color32 = Color32::from_rgb(160, 120, 50);
pub const WARN_TEXT: Color32 = Color32::from_rgb(240, 200, 140);

pub const NAV_ON: Color32 = Color32::from_rgb(45, 95, 170);
pub const NAV_OFF: Color32 = Color32::from_rgb(28, 33, 42);
pub const BTN_OFF: Color32 = Color32::from_rgb(32, 36, 45);
pub const OFF_ON: Color32 = Color32::from_rgb(180, 50, 50);
pub const AUTO_ON: Color32 = Color32::from_rgb(60, 210, 120);

pub fn section(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(egui::FontId::proportional(11.0))
            .color(SECTION)
            .strong(),
    );
}

pub fn row(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.0).color(LABEL));
        ui.colored_label(color, value);
    });
}

pub fn frame(
    ui: &mut Ui,
    fill: Color32,
    stroke: Color32,
    rounding: f32,
    margin: f32,
    add: impl FnOnce(&mut Ui),
) {
    egui::Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .rounding(rounding)
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

pub fn panel(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    frame(ui, PANEL_FILL, PANEL_STROKE, 8.0, 10.0, add);
}

pub fn card(ui: &mut Ui, stroke: Color32, add: impl FnOnce(&mut Ui)) {
    frame(ui, CARD_FILL, stroke, 6.0, 12.0, add);
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.heading(RichText::new(text).size(18.0).strong().color(Color32::WHITE));
}

pub fn body(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(MUTED)).wrap());
}