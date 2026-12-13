use egui::Context;
use rnb_core::nbs;
use crate::{Platform, Tab};

pub struct Gui<P: Platform> {
    tab: Option<Tab<P>>,
}

impl<P: Platform> Gui<P> {
    #[must_use]
    pub fn new(ctx: &Context, platform: P) -> Self {
        let tab = new_tab_pick_file(ctx, platform);

        Self { tab }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, platform: P) {
        if let Some(ref mut tab) = self.tab {
            tab.show(ui, platform);
        }
    }
}

fn new_tab_pick_file<P: Platform>(ctx: &Context, platform: P) -> Option<Tab<P>> {
    let bytes = platform.pick_file()?;
    let song = nbs::load_from_bytes(&bytes.1).ok()?;
    Some(Tab::new(ctx, song, platform))
}
