use std::time::{Duration, Instant};

use egui::{Align, Color32, Layout, RichText};

use super::theme::{ACCENT, MUTED, PANEL_DARK};

const GRAPHICS_STAGE_DURATION: Duration = Duration::from_millis(240);
const MINIMUM_SPLASH_DURATION: Duration = Duration::from_millis(900);

pub enum StartupAction {
    Continue,
    PrepareEditor,
    Finish,
}

pub struct StartupScreen {
    started_at: Instant,
    stage_started_at: Instant,
    stage: StartupStage,
    graphics_adapter: String,
}

impl StartupScreen {
    pub fn new(graphics_adapter: String) -> Self {
        let now = Instant::now();
        Self {
            started_at: now,
            stage_started_at: now,
            stage: StartupStage::GraphicsReady,
            graphics_adapter,
        }
    }

    pub fn show(&self, root: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PANEL_DARK))
            .show(root, |ui| {
                let content_height = 112.0;
                let top_space = ((ui.available_height() - content_height) * 0.5).max(0.0);

                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.add_space(top_space);
                    ui.label(
                        RichText::new("OPENCREATOR")
                            .strong()
                            .size(26.0)
                            .color(Color32::from_rgb(242, 243, 246)),
                    );
                    ui.add_space(28.0);
                    ui.add(
                        egui::ProgressBar::new(self.stage.progress())
                            .desired_width(320.0)
                            .desired_height(4.0)
                            .fill(ACCENT),
                    );
                    ui.add_space(10.0);
                    ui.label(RichText::new(self.status_text()).size(11.0).color(MUTED));
                });
            });
    }

    pub fn finish_frame(&mut self) -> StartupAction {
        match self.stage {
            StartupStage::GraphicsReady
                if self.stage_started_at.elapsed() >= GRAPHICS_STAGE_DURATION =>
            {
                self.stage = StartupStage::PreparingEditor;
                self.stage_started_at = Instant::now();
                StartupAction::Continue
            }
            StartupStage::PreparingEditor => StartupAction::PrepareEditor,
            StartupStage::Ready if self.started_at.elapsed() >= MINIMUM_SPLASH_DURATION => {
                StartupAction::Finish
            }
            _ => StartupAction::Continue,
        }
    }

    pub fn editor_ready(&mut self) {
        self.stage = StartupStage::Ready;
        self.stage_started_at = Instant::now();
    }

    fn status_text(&self) -> String {
        match self.stage {
            StartupStage::GraphicsReady => {
                format!("Graphics ready · {}", self.graphics_adapter)
            }
            StartupStage::PreparingEditor => "Preparing editor workspace".to_owned(),
            StartupStage::Ready => "Ready".to_owned(),
        }
    }
}

#[derive(Clone, Copy)]
enum StartupStage {
    GraphicsReady,
    PreparingEditor,
    Ready,
}

impl StartupStage {
    fn progress(self) -> f32 {
        match self {
            Self::GraphicsReady => 0.65,
            Self::PreparingEditor => 0.85,
            Self::Ready => 1.0,
        }
    }
}
