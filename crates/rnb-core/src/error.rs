pub enum RnbError {}

#[derive(Debug, thiserror::Error)]
pub enum PitchError {
    #[error("Pitch value would be too low/underflow")]
    Low,

    #[error("Pitch value would be too high/overflow")]
    High,

    #[error("Pitch value was attempted to be made from NAN")]
    Nan,
}

#[derive(Debug, thiserror::Error)]
pub enum VolumeError {
    #[error("Volume value would be too low/underflow")]
    Low,

    #[error("Volume value would be too high/overflow")]
    High,

    #[error("Volume value was attempted to be made from NAN")]
    Nan,
}

#[derive(Debug, thiserror::Error)]
pub enum PanError {
    #[error("Pan value would be too low")]
    Low,

    #[error("Pan value would be too high")]
    High,

    #[error("Pan value was attempted to be made from NAN")]
    Nan,
}
