use crate::Song;

#[must_use]
pub fn save_to_bytes(_song: &Song) -> Vec<u8> {
    Vec::with_capacity(1)
}
