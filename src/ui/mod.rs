mod layout;
mod splash;
mod theme;

pub use theme::configure;

use splash::{StartupAction, StartupScreen};

pub struct AppUi {
    startup: Option<StartupScreen>,
    editor: Option<EditorUi>,
}

impl AppUi {
    pub fn new(graphics_adapter: String) -> Self {
        Self {
            startup: Some(StartupScreen::new(graphics_adapter)),
            editor: None,
        }
    }

    pub fn show(&mut self, root: &mut egui::Ui) {
        if let Some(startup) = &self.startup {
            startup.show(root);
        } else if let Some(editor) = &mut self.editor {
            editor.show(root);
        }
    }

    pub fn finish_frame(&mut self) -> bool {
        let Some(startup) = &mut self.startup else {
            return false;
        };

        match startup.finish_frame() {
            StartupAction::Continue => {}
            StartupAction::PrepareEditor => {
                self.editor = Some(EditorUi::new());
                startup.editor_ready();
            }
            StartupAction::Finish => self.startup = None,
        }

        true
    }
}

struct EditorUi;

impl EditorUi {
    fn new() -> Self {
        Self
    }

    fn show(&mut self, root: &mut egui::Ui) {
        layout::show(root);
    }
}
