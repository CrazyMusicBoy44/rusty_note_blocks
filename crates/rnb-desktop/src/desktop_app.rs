use crate::platform::DesktopPlatform;
use anyhow::{Context, Error};
use eframe::{CreationContext, Frame, NativeOptions, egui::Ui};
use rnb_gui::Gui;

pub struct DesktopApp {
    app_ui: Gui<DesktopPlatform>,
}

impl DesktopApp {
    pub fn new(cc: &CreationContext<'_>) -> Result<Self, Error> {
        Ok(Self {
            app_ui: Gui::new(&cc.egui_ctx, DesktopPlatform {}),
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
