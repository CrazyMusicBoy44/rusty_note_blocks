use crate::Platform;

pub enum State<P: Platform> {
    Editing,
    Playing(P::AudioSession),
}
