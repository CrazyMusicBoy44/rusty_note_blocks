use crate::{AudioSession, Platform, State};
use egui::{KeyboardShortcut, Rect};
use rnb_audio::{Mixer, SoundCache};
use rnb_core::{GridPoint, GridRect, InstrumentIndex, Instruments, Note, Song, ToUsize};
use std::collections::HashMap;

pub struct Tab<P: Platform> {
    scene_rect: egui::Rect,
    song: Song,
    texture_cache: TextureCache,
    state: State<P>,
    sound_cache: SoundCache,
}

impl<P: Platform> Tab<P> {
    #[must_use]
    pub fn new(_ctx: &egui::Context, song: Song) -> Self {
        Self {
            scene_rect: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(30.0, 30.0)),
            texture_cache: TextureCache::default(),
            state: State::Editing,
            sound_cache: SoundCache::new(&song.instruments),
            song,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if ui.input(|i| i.key_released(egui::Key::Space)) {
            match self.state {
                State::Editing => {
                    self.state = State::Playing(P::create_audio_session(Mixer::from_sound_cache(
                        &self.song,
                        self.sound_cache.clone(),
                    )));
                }
                State::Playing(_) => {
                    self.state = State::Editing;
                }
            }
        }
        if let State::Playing(ref session) = self.state
            && session.is_done()
        {
            self.state = State::Editing;
        }

        if ui.input_mut(|i| {
            i.consume_shortcut(&KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::H))
        }) {
            self.scene_rect = Rect::from_min_size(egui::Pos2::ZERO, self.scene_rect.size());
        }

        egui::CentralPanel::default().show(ui, |ui| {
            crate::ClampedScene::new()
                .zoom_range(4.0..=1024.0)
                .drag_pan_buttons(egui::DragPanButtons::MIDDLE)
                .show(ui, &mut self.scene_rect, |ui| {
                    let clip_rect = ui.clip_rect();
                    let start_tick = clip_rect.min.x.max(0.0).floor().round_to_u32();
                    let end_tick = clip_rect.max.x.ceil().round_to_u32();
                    let start_layer = clip_rect.min.y.max(0.0).floor().round_to_u32();
                    let end_layer = clip_rect.max.y.ceil().round_to_u32();

                    for (point, note) in self.song.notes.notes_between(GridRect::from_points(
                        (start_tick, start_layer).into(),
                        (end_tick, end_layer).into(),
                    )) {
                        Self::try_render_note_at_pos(
                            &self.song.instruments,
                            note,
                            &mut self.texture_cache,
                            point,
                            ui,
                        );
                    }
                })
        });
    }

    fn try_render_note_at_pos(
        instruments: &Instruments,
        note: Note,
        texture_cache: &mut TextureCache,
        point: GridPoint,
        ui: &egui::Ui,
    ) {
        if let Some(texture) = texture_cache.get_texture_from_note(&note, instruments, ui) {
            egui::Image::new(&texture).paint_at(
                ui,
                egui::Rect::from_min_max(
                    egui::pos2(point.x.lossy_to_f32(), point.y.lossy_to_f32()),
                    egui::pos2(
                        (point.x.saturating_add(1)).lossy_to_f32(),
                        (point.y.saturating_add(1)).lossy_to_f32(),
                    ),
                ),
            );
        }
    }
}

#[derive(Default)]
struct TextureCache {
    textures: HashMap<InstrumentIndex, egui::TextureHandle>,
}

impl TextureCache {
    fn get_texture_from_note(
        &mut self,
        note: &Note,
        instruments: &Instruments,
        ui: &egui::Ui,
    ) -> Option<egui::TextureHandle> {
        self.get_texture(note.instrument_index, instruments, ui)
    }

    fn get_texture(
        &mut self,
        instrument_index: InstrumentIndex,
        instruments: &Instruments,
        ui: &egui::Ui,
    ) -> Option<egui::TextureHandle> {
        if let Some(texture) = self.textures.get(&instrument_index) {
            return Some(texture.clone());
        }
        if let Some(instrument) = instruments.get_instrument(instrument_index) {
            let texture = ui.ctx().load_texture(
                instrument.name.clone(),
                png_bytes_to_color_image(instrument.raw_image.as_byte_ref()).ok()?,
                egui::TextureOptions {
                    magnification: egui::TextureFilter::Nearest,
                    minification: egui::TextureFilter::Linear,
                    ..Default::default()
                },
            );
            self.textures.insert(instrument_index, texture.clone());
            return Some(texture);
        }
        None
    }
}

fn png_bytes_to_color_image(png_bytes: &[u8]) -> Result<egui::ColorImage, image::ImageError> {
    let image = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)?;
    let size = [image.width().to_usize(), image.height().to_usize()];
    let image_buffer = image.to_rgba8();
    let pixels = image_buffer.as_flat_samples();

    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        pixels.as_slice(),
    ))
}

trait RoundToU32 {
    fn round_to_u32(&self) -> u32;
}

impl RoundToU32 for f32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::as_conversions
    )]
    fn round_to_u32(&self) -> u32 {
        self.round() as u32
    }
}

trait LossyToF32 {
    fn lossy_to_f32(&self) -> f32;
}

impl LossyToF32 for u32 {
    #[allow(clippy::cast_precision_loss, clippy::as_conversions)]
    fn lossy_to_f32(&self) -> f32 {
        *self as f32
    }
}
