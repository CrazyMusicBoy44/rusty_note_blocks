use crate::{Instrument, Pitch, RawImage, RawSound};

pub const NUM_VANILLA_INSTRUMENTS: usize = 20;

macro_rules! include_vanilla_instrument {
    ($name:expr, $pitch:expr, $file:expr) => {
        Instrument {
            name: String::from($name),
            pitch_center: Pitch::from($pitch),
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
        include_vanilla_instrument!("Harp", 45, "harp"),
        include_vanilla_instrument!("Bass", 45, "bass"),
        include_vanilla_instrument!("Bass Drum", 45, "bass_drum"),
        include_vanilla_instrument!("Snare Drum", 45, "snare"),
        include_vanilla_instrument!("Click", 45, "click"),
        include_vanilla_instrument!("Guitar", 45, "guitar"),
        include_vanilla_instrument!("Flute", 45, "flute"),
        include_vanilla_instrument!("Bell", 45, "bell"),
        include_vanilla_instrument!("Chime", 45, "chime"),
        include_vanilla_instrument!("Xylophone", 45, "xylophone"),
        include_vanilla_instrument!("Iron Xylophone", 45, "iron_xylophone"),
        include_vanilla_instrument!("Cow Bell", 45, "cow_bell"),
        include_vanilla_instrument!("Didgeridoo", 45, "didgeridoo"),
        include_vanilla_instrument!("Bit", 45, "bit"),
        include_vanilla_instrument!("Banjo", 45, "banjo"),
        include_vanilla_instrument!("Pling", 45, "pling"),
        include_vanilla_instrument!("Trumpet", 45, "trumpet"),
        include_vanilla_instrument!("Exposed Trumpet", 45, "exposed_trumpet"),
        include_vanilla_instrument!("Weathered Trumpet", 45, "weathered_trumpet"),
        include_vanilla_instrument!("Oxidized Trumpet", 45, "oxidized_trumpet"),
    ]
}
