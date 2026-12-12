use crate::{Instrument, Pitch, RawImage, RawSound};

pub const NUM_VANILLA_INSTRUMENTS: usize = 20;

macro_rules! include_vanilla_instrument {
    ($name:expr, None, $file:literal) => {
        include_vanilla_instrument!(@build $name, None, $file)
    };
    ($name:expr, $pitch:expr, $file:literal) => {{
        let pitch: u8 = $pitch;
        include_vanilla_instrument!(@build $name, Some(Pitch::from(pitch)), $file)
    }};
    (@build $name:expr, $pitch_center:expr, $file:literal) => {
        Instrument {
            name: String::from($name),
            pitch_center: $pitch_center,
            raw_image: RawImage::from(
                &include_bytes!(concat!("../../../assets/textures/vanilla/", $file, ".png"))[..],
            ),
            raw_sound: RawSound::from(
                &include_bytes!(concat!("../../../assets/sounds/vanilla/", $file, ".ogg"))[..],
            ),
        }
    };
}

pub fn vanilla_instruments() -> Vec<Instrument> {
    vec![
        include_vanilla_instrument!("Harp", 134, "harp"),
        include_vanilla_instrument!("Bass", 110, "bass"),
        include_vanilla_instrument!("Bass Drum", None, "bass_drum"),
        include_vanilla_instrument!("Snare Drum", None, "snare"),
        include_vanilla_instrument!("Click", None, "click"),
        include_vanilla_instrument!("Guitar", 122, "guitar"),
        include_vanilla_instrument!("Flute", 146, "flute"),
        include_vanilla_instrument!("Bell", 158, "bell"),
        include_vanilla_instrument!("Chime", 158, "chime"),
        include_vanilla_instrument!("Xylophone", 158, "xylophone"),
        include_vanilla_instrument!("Iron Xylophone", 134, "iron_xylophone"),
        include_vanilla_instrument!("Cow Bell", 146, "cow_bell"),
        include_vanilla_instrument!("Didgeridoo", 110, "didgeridoo"),
        include_vanilla_instrument!("Bit", 134, "bit"),
        include_vanilla_instrument!("Banjo", 134, "banjo"),
        include_vanilla_instrument!("Pling", 134, "pling"),
        include_vanilla_instrument!("Trumpet", 134, "trumpet"),
        include_vanilla_instrument!("Exposed Trumpet", 134, "exposed_trumpet"),
        include_vanilla_instrument!("Weathered Trumpet", 122, "weathered_trumpet"),
        include_vanilla_instrument!("Oxidized Trumpet", 122, "oxidized_trumpet"),
    ]
}
