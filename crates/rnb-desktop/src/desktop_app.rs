use std::fs;
use crate::platform::DesktopPlatform;
use eframe::{CreationContext, Error, Frame, NativeOptions, egui::Ui};
use rfd::FileDialog;
use rnb_core::{LoadError, LoadErrorKind, nbs::load_from_bytes};
use rnb_gui::Gui;

pub struct DesktopApp {
    app_ui: Gui<DesktopPlatform>,
}

impl DesktopApp {
    pub fn new(cc: &CreationContext<'_>) -> Option<Self> {
        let song_bytes = FileDialog::new()
            .pick_file()
            .and_then(|path| fs::read(path).ok())?;
        let song = load_from_bytes(&song_bytes).ok()?;

        Some(Self {
            app_ui: Gui::new(&cc.egui_ctx, song, &DesktopPlatform {}),
        })
    }
}

impl eframe::App for DesktopApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        self.app_ui.show(ui, DesktopPlatform {});
    }
}

pub fn run() -> eframe::Result {
    eframe::run_native(
        "Rusty Note Blocks Desktop",
        NativeOptions::default(),
        Box::new(|creation_context| {
            Ok(Box::new(DesktopApp::new(creation_context).ok_or_else(
                || {
                    Error::AppCreation(Box::new(LoadError::new(
                        LoadErrorKind::ShouldNotBePossible,
                        "Error when creating desktop app",
                    )))
                },
            )?))
        }),
    )
}
