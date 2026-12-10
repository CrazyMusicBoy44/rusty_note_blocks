use crate::platform::DesktopPlatform;
use anyhow::{Context, Error};
use eframe::{CreationContext, Frame, NativeOptions, egui::Ui};
use rfd::FileDialog;
use rnb_core::nbs::load_from_bytes;
use rnb_gui::Gui;
use std::fs;

pub struct DesktopApp {
    app_ui: Gui<DesktopPlatform>,
}

impl DesktopApp {
    pub fn new(cc: &CreationContext<'_>) -> Result<Self, Error> {
        let file_path = FileDialog::new()
            .pick_file()
            .context("File dialog didn't return a thing")?;
        let song_bytes = fs::read(file_path).context("couldn't read file")?;
        let song = load_from_bytes(&song_bytes)?;

        Ok(Self {
            app_ui: Gui::new(&cc.egui_ctx, song, DesktopPlatform {}),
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
            Ok(Box::new(
                DesktopApp::new(creation_context).context("failed to make app")?,
            ))
        }),
    )
}
