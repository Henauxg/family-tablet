use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::calls::CallCamera;

/// How the family wants the tablet to behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletSettings {
    pub photo_interval: PhotoInterval,
    pub night_calls: NightCalls,
    pub call_camera: CallCamera,
}

impl Default for TabletSettings {
    fn default() -> Self {
        Self {
            photo_interval: PhotoInterval::DEFAULT,
            night_calls: NightCalls::Allowed,
            call_camera: CallCamera::Off,
        }
    }
}

/// Whether the night screen keeps its call buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NightCalls {
    Allowed,
    Hidden,
}

/// How long each photo stays, from 10 seconds to a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct PhotoInterval(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a photo cannot stay {0} seconds")]
pub struct PhotoIntervalError(u32);

impl PhotoInterval {
    pub const DEFAULT: Self = Self(5 * 60);

    pub fn try_from_seconds(seconds: u32) -> Result<Self, PhotoIntervalError> {
        if (10..=24 * 60 * 60).contains(&seconds) {
            Ok(Self(seconds))
        } else {
            Err(PhotoIntervalError(seconds))
        }
    }

    pub fn seconds(self) -> u32 {
        self.0
    }

    pub fn duration(self) -> Duration {
        Duration::from_secs(self.0.into())
    }
}

impl TryFrom<u32> for PhotoInterval {
    type Error = PhotoIntervalError;

    fn try_from(seconds: u32) -> Result<Self, Self::Error> {
        Self::try_from_seconds(seconds)
    }
}

impl From<PhotoInterval> for u32 {
    fn from(interval: PhotoInterval) -> Self {
        interval.0
    }
}
