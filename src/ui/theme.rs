use egui::Color32;

pub const ACCENT: Color32 = Color32::from_rgb(222, 76, 86);
pub const DIVIDER: Color32 = Color32::from_rgb(48, 53, 62);
pub const MUTED: Color32 = Color32::from_rgb(139, 146, 158);
pub const PANEL: Color32 = Color32::from_rgb(24, 27, 32);
pub const PANEL_DARK: Color32 = Color32::from_rgb(17, 19, 23);

pub fn configure(context: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = Color32::from_rgb(29, 32, 38);
    visuals.extreme_bg_color = Color32::from_rgb(12, 14, 18);
    visuals.faint_bg_color = Color32::from_rgb(35, 39, 46);
    visuals.selection.bg_fill = Color32::from_rgb(216, 78, 86);
    visuals.widgets.active.bg_fill = Color32::from_rgb(195, 60, 70);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(63, 68, 78);
    context.set_visuals(visuals);

    context.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = egui::vec2(8.0, 7.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
    });
}
