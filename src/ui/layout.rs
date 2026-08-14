use egui::{Color32, RichText, Stroke};

use super::theme::{DIVIDER, PANEL, PANEL_DARK};

#[cfg(target_os = "macos")]
const TITLEBAR_LEFT_INSET: f32 = 72.0;
#[cfg(not(target_os = "macos"))]
const TITLEBAR_LEFT_INSET: f32 = 8.0;

pub fn show(root: &mut egui::Ui) {
    top_bar(root);
    navigation(root);
    timeline(root);
    media_panel(root);
    inspector(root);
    viewer(root);
}

fn top_bar(root: &mut egui::Ui) {
    egui::Panel::top("top_bar")
        .exact_size(54.0)
        .frame(
            egui::Frame::new()
                .fill(Color32::from_rgb(20, 22, 27))
                .inner_margin(egui::Margin::symmetric(10, 7))
                .stroke(Stroke::new(1.0, DIVIDER)),
        )
        .show(root, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(TITLEBAR_LEFT_INSET);
                ui.label(
                    RichText::new("OPENCREATOR")
                        .strong()
                        .size(15.0)
                        .color(Color32::from_rgb(238, 239, 243)),
                );
            });
        });
}

fn navigation(root: &mut egui::Ui) {
    empty_panel(
        egui::Panel::left("navigation").exact_size(64.0),
        root,
        Color32::from_rgb(18, 20, 24),
        0,
    );
}

fn media_panel(root: &mut egui::Ui) {
    empty_panel(
        egui::Panel::left("media_panel")
            .default_size(230.0)
            .size_range(190.0..=360.0)
            .resizable(true),
        root,
        PANEL,
        12,
    );
}

fn inspector(root: &mut egui::Ui) {
    empty_panel(
        egui::Panel::right("inspector")
            .default_size(250.0)
            .size_range(220.0..=380.0)
            .resizable(true),
        root,
        PANEL,
        14,
    );
}

fn timeline(root: &mut egui::Ui) {
    empty_panel(
        egui::Panel::bottom("timeline")
            .default_size(280.0)
            .size_range(190.0..=460.0)
            .resizable(true),
        root,
        Color32::from_rgb(19, 22, 27),
        0,
    );
}

fn viewer(root: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(PANEL_DARK))
        .show(root, |_| {});
}

fn empty_panel(panel: egui::Panel, root: &mut egui::Ui, fill: Color32, margin: i8) {
    panel
        .frame(
            egui::Frame::new()
                .fill(fill)
                .inner_margin(egui::Margin::same(margin))
                .stroke(Stroke::new(1.0, DIVIDER)),
        )
        .show(root, |_| {});
}
