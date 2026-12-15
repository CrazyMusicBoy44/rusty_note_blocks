use std::{
    error::Error,
    fmt::{self, Display},
    num::NonZeroU16,
};

use crate::{error::PitchError, nbs};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Note {
    pub instrument_index: InstrumentIndex,
    pub pitch: Pitch,
    pub volume: Volume,
    pub pan: Pan,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
pub enum InstrumentIndex {
    Vanilla { index: NonZeroU16 },
    Custom { index: NonZeroU16 },
}

impl InstrumentIndex {
    pub(crate) fn to_usize(self) -> usize {
        match self {
            Self::Vanilla { index } | Self::Custom { index } => usize::from(index.get() - 1),
        }
    }

    #[must_use]
    pub fn vanilla(index: u16) -> Self {
        Self::Vanilla {
            index: NonZeroU16::new(index.saturating_add(1)).unwrap_or(NonZeroU16::MIN),
        }
    }

    #[must_use]
    pub fn custom(index: u16) -> Self {
        Self::Custom {
            index: NonZeroU16::new(index.saturating_add(1)).unwrap_or(NonZeroU16::MIN),
        }
    }
}

impl Default for InstrumentIndex {
    fn default() -> Self {
        Self::Vanilla {
            index: NonZeroU16::MIN,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[must_use]
pub struct Pitch(u16);

impl Pitch {
    #[must_use]
    #[allow(clippy::as_conversions)]
    pub const fn to_f32(self) -> f32 {
        self.0 as f32 / 256.0
    }

    pub fn offset_clamped(self, offset: PitchOffset) -> Self {
        let sum = i32::from(self.0).saturating_add(offset.0);
        match u16::try_from(sum) {
            Ok(val) => Self(val),
            Err(_) if sum < 0 => Self::MIN,
            Err(_) => Self::MAX,
        }
    }

    #[must_use]
    pub const fn minus(self, other: Self) -> PitchOffset {
        #[allow(clippy::as_conversions, clippy::arithmetic_side_effects)]
        PitchOffset(self.0 as i32 - other.0 as i32)
    }

    #[must_use]
    pub const fn to_rough_pitch_string(self) -> &'static str {
        match (self.0.saturating_add(128) >> 8) % 12 {
            0 => "E",
            1 => "F",
            2 => "F#/Gb",
            3 => "G",
            4 => "G#/Ab",
            5 => "A",
            6 => "A#/Bb",
            7 => "B",
            8 => "C",
            9 => "C#/Db",
            10 => "D",
            11 => "D#/Eb",
            _ => "H#/Ib",
        }
    }

    pub const fn from_u8(n: u8) -> Self {
        #[allow(clippy::as_conversions)]
        Self((n as u16) << 8)
    }

    pub(crate) fn from_nbs_custom_instrument(n: u8) -> Self {
        Self::from_u8(n).offset_clamped(Self::F_SHARP_4.minus(nbs::DEFAULT_PITCH_CENTER))
    }

    pub const MAX: Self = Self(u16::MAX);
    pub const MIN: Self = Self(u16::MIN);
    pub const UNPITCHED_CENTER: Self = Self::from_u8(128);
    pub const C_4: Self = Self::from_u8(128);
    pub const F_SHARP_4: Self = Self::from_u8(134);
}

impl fmt::Debug for Pitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.to_f32())
    }
}

impl Default for Pitch {
    fn default() -> Self {
        Self::UNPITCHED_CENTER
    }
}

impl From<u8> for Pitch {
    fn from(n: u8) -> Self {
        Self::from_u8(n)
    }
}

impl TryFrom<f32> for Pitch {
    type Error = PitchError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        if value.is_nan() {
            return Err(PitchError::Nan);
        }
        if value.is_sign_negative() {
            return Err(PitchError::Low);
        }
        if value > Self::MAX.to_f32() {
            return Err(PitchError::High);
        }
        let scaled = (value * 256.0).round();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::as_conversions
        )]
        Ok(Self(scaled as u16))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PitchOffset(i32);

impl PitchOffset {
    #[must_use]
    #[allow(clippy::as_conversions, clippy::cast_precision_loss)]
    pub const fn to_f32(self) -> f32 {
        self.0 as f32 / 256.0
    }

    #[allow(clippy::as_conversions)]
    pub(crate) const fn from_nbs(key: i8, pitch: i16) -> Self {
        let expanded: i32 = ((key as i32) << 8)
            .saturating_add((pitch as i32).saturating_mul(256) / 100)
            .saturating_sub(nbs::DEFAULT_PITCH_CENTER.0 as i32);
        Self(expanded)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[must_use]
pub struct Volume(u16);

impl Volume {
    #[must_use]
    #[allow(clippy::as_conversions)]
    pub const fn to_f32(self) -> f32 {
        self.0 as f32 / 65535.0
    }

    /// Returns a [`U0F16`] that represents the velocity given in the format that nbs uses
    ///
    /// # Errors
    /// Returns [`NumberError::WasNegative`]
    pub fn from_nbs(velocity: i8) -> Result<Self, NumberError> {
        let unsigned_velocity: u8 = velocity.try_into().map_err(|_| NumberError::WasNegative)?;

        if unsigned_velocity > 100 {
            return Err(NumberError::OutOfBounds);
        }

        let scaled = (u32::from(unsigned_velocity).saturating_mul(u16::MAX.into())) / 100;

        Ok(Self(
            scaled.try_into().map_err(|_| NumberError::OutOfBounds)?,
        ))
    }

    /// returns the nbs velocity value (i8) from a [`U8F8`]
    ///
    /// # Errors
    /// Returns [`NumberError::ShouldNotBePossible`] if somehow the impossible happens
    pub fn to_nbs_velocity(&self) -> Result<i8, NumberError> {
        i8::try_from((u32::from(self.0) * 100) / 65535)
            .map_err(|_| NumberError::ShouldNotBePossible)
    }

    pub const MAX: Self = Self(u16::MAX);
    pub const MIN: Self = Self(u16::MIN);
}

impl fmt::Debug for Volume {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.to_f32())
    }
}

impl TryFrom<f32> for Volume {
    type Error = NumberError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        if value.is_nan() {
            return Err(NumberError::NotANumber);
        }
        if value.is_sign_negative() {
            return Err(NumberError::WasNegative);
        }
        if value > Self::MAX.to_f32() {
            return Err(NumberError::OutOfBounds);
        }
        let scaled = (value * f32::from(u16::MAX)).round();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::as_conversions
        )]
        Ok(Self(scaled as u16))
    }
}

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct Pan(i8);

impl Pan {
    #[must_use]
    pub const fn as_i8(&self) -> i8 {
        self.0
    }

    #[must_use]
    #[allow(clippy::as_conversions)]
    pub const fn normalized(&self) -> f32 {
        self.0 as f32 / 100.0
    }

    #[must_use]
    #[allow(clippy::as_conversions)]
    pub const fn combine_normalized(&self, other: Self) -> f32 {
        ((self.0 as f32 + other.0 as f32) / 200.0).clamp(-1.0, 1.0)
    }

    /// Returns a [`Pan`] based on the number as it is stored in nbs files
    ///
    /// # Errors
    /// Returns [`NumberError::OutOfBounds`] if the provided u8 is > 200
    pub const fn from_nbs(pan: u8) -> Result<Self, NumberError> {
        match pan {
            0..=200 => Ok(Self(pan.wrapping_sub(100).cast_signed())),
            _ => Err(NumberError::OutOfBounds),
        }
    }

    pub const LEFT: Self = Self(-100);
    pub const CENTER: Self = Self(0);
    pub const RIGHT: Self = Self(100);
}

impl TryFrom<i8> for Pan {
    type Error = NumberError;

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        match value {
            -100..=100 => Ok(Self(value)),
            _ => Err(NumberError::OutOfBounds),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum NumberError {
    OutOfBounds,
    WasNegative,
    NotANumber,
    ShouldNotBePossible,
}

impl Display for NumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds => write!(f, "{self:?}: Number was not in the valid range"),
            Self::WasNegative => write!(f, "{self:?}: Number was negative and shouldn't have"),
            Self::NotANumber => write!(f, "{self:?}: Number wasn't a number"),
            Self::ShouldNotBePossible => {
                write!(f, "{self:?} HOW DID YOU DO THIS PLEASE LET ME KNOW")
            }
        }
    }
}

impl Error for NumberError {}

#[cfg(target_pointer_width = "16")]
compile_error!("this crate requires a 32-bit or 64-bit target");

pub trait ToUsize {
    fn to_usize(self) -> usize;
}

impl ToUsize for u32 {
    #[inline]
    #[allow(clippy::as_conversions)]
    fn to_usize(self) -> usize {
        self as usize
    }
}
