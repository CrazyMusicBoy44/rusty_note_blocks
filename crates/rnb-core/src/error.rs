pub enum RnbError {

}

#[derive(Debug, thiserror::Error)]
pub enum PitchError {
    #[error("Pitch value would be too low/underflow")]
    Low,

    #[error("Pitch value would be too high/overflow")]
    High,

    #[error("Pitch value was attempted to be made from NAN")]
    Nan,
}
