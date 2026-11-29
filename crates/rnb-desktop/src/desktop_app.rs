use crate::platform::DesktopPlatform;
use rnb_core::nbs::load_from_bytes;
use rnb_gui::Gui;

pub struct DesktopApp {
    app_ui: Gui<DesktopPlatform>,
}

impl DesktopApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Option<Self> {
        let file = rfd::FileDialog::new()
            .pick_file()
            .and_then(|path| std::fs::read(path).ok());
        let song_bytes = load_from_bytes(&file?).ok()?;

        Some(Self {
            app_ui: Gui::new(&cc.egui_ctx, song_bytes),
        })
    }
}

impl eframe::App for DesktopApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.app_ui.show(ui, DesktopPlatform {});
    }
}

pub fn run() -> eframe::Result {
    eframe::run_native(
        "Rusted Note Blocks Desktop",
        eframe::NativeOptions::default(),
        Box::new(|creation_context| {
            Ok(Box::new(
                DesktopApp::new(creation_context).expect("did not recieve a valid song"),
            ))
        }),
    )
}
