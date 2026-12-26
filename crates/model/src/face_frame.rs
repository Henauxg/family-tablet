use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Which square of a photo a contact's face shows. It suits a photo of any size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedFrame")]
pub struct FaceFrame {
    left: u16,
    top: u16,
    zoom: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the frame is not within the photo")]
pub struct FaceFrameError;

#[derive(Deserialize)]
struct UncheckedFrame {
    left: u16,
    top: u16,
    zoom: u16,
}

impl FaceFrame {
    /// The square touches the right or the bottom side.
    pub const MAX_POSITION: u16 = 1000;
    /// The largest square of the photo.
    pub const MIN_ZOOM: u16 = 100;
    pub const MAX_ZOOM: u16 = 500;
    /// The largest square, in the middle.
    pub const MIDDLE: Self = Self {
        left: Self::MAX_POSITION / 2,
        top: Self::MAX_POSITION / 2,
        zoom: Self::MIN_ZOOM,
    };

    pub fn try_new(left: u16, top: u16, zoom: u16) -> Result<Self, FaceFrameError> {
        let is_within = left <= Self::MAX_POSITION
            && top <= Self::MAX_POSITION
            && (Self::MIN_ZOOM..=Self::MAX_ZOOM).contains(&zoom);
        is_within
            .then_some(Self { left, top, zoom })
            .ok_or(FaceFrameError)
    }

    /// Where the square is between the left side, 0, and the right side, `MAX_POSITION`.
    pub fn left(self) -> u16 {
        self.left
    }

    /// Where the square is between the top, 0, and the bottom, `MAX_POSITION`.
    pub fn top(self) -> u16 {
        self.top
    }

    /// How much larger the photo is than with the largest square, in percent.
    pub fn zoom(self) -> u16 {
        self.zoom
    }
}

impl TryFrom<UncheckedFrame> for FaceFrame {
    type Error = FaceFrameError;

    fn try_from(frame: UncheckedFrame) -> Result<Self, Self::Error> {
        Self::try_new(frame.left, frame.top, frame.zoom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_stays_within_the_photo() {
        for (left, top, zoom) in [(0, 1000, 100), (1000, 0, 500)] {
            assert!(FaceFrame::try_new(left, top, zoom).is_ok());
        }
        for (left, top, zoom) in [(1001, 0, 100), (0, 1001, 100), (0, 0, 99), (0, 0, 501)] {
            let error = FaceFrame::try_new(left, top, zoom);
            assert_eq!(error, Err(FaceFrameError), "{left} {top} {zoom}");
        }
    }
}
