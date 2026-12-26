use family_tablet_model::FaceFrame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoSize {
    pub width: f64,
    pub height: f64,
}

impl PhotoSize {
    fn scaled(self, scale: f64) -> Self {
        Self {
            width: self.width * scale,
            height: self.height * scale,
        }
    }
}

/// A photo behind the square that becomes a contact's face. Lengths are in sides of that square.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoFraming {
    /// The photo's size when the square is as large as it can be.
    smallest: PhotoSize,
    zoom: f64,
    /// Where the photo starts, from the square's corner: 0 or less.
    left: f64,
    top: f64,
}

impl PhotoFraming {
    pub const MIN_ZOOM: f64 = 1.0;
    pub const MAX_ZOOM: f64 = FaceFrame::MAX_ZOOM as f64 / FaceFrame::MIN_ZOOM as f64;

    /// `photo` is in any unit, and not empty.
    pub fn new(photo: PhotoSize, frame: FaceFrame) -> Self {
        let framing = Self {
            smallest: photo.scaled(1.0 / photo.width.min(photo.height)),
            zoom: f64::from(frame.zoom()) / f64::from(FaceFrame::MIN_ZOOM),
            left: 0.0,
            top: 0.0,
        };
        let PhotoSize { width, height } = framing.size();
        let start = |length: f64, position: u16| {
            (1.0 - length) * f64::from(position) / f64::from(FaceFrame::MAX_POSITION)
        };
        Self {
            left: start(width, frame.left()),
            top: start(height, frame.top()),
            ..framing
        }
    }

    pub fn size(&self) -> PhotoSize {
        self.smallest.scaled(self.zoom)
    }

    pub fn left(&self) -> f64 {
        self.left
    }

    pub fn top(&self) -> f64 {
        self.top
    }

    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// Moves the photo, which always covers the square.
    #[must_use]
    pub fn moved(self, right: f64, down: f64) -> Self {
        let PhotoSize { width, height } = self.size();
        Self {
            left: (self.left + right).clamp(1.0 - width, 0.0),
            top: (self.top + down).clamp(1.0 - height, 0.0),
            ..self
        }
    }

    /// Changes the photo's size around the middle of the square.
    #[must_use]
    pub fn zoomed(self, zoom: f64) -> Self {
        let zoom = zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let start = |start: f64| 0.5 - (0.5 - start) * zoom / self.zoom;
        let zoomed = Self {
            zoom,
            left: start(self.left),
            top: start(self.top),
            ..self
        };
        zoomed.moved(0.0, 0.0)
    }

    pub fn frame(&self) -> FaceFrame {
        let PhotoSize { width, height } = self.size();
        let position = |start: f64, length: f64| {
            let room = length - 1.0;
            let share = if room > 0.0 { -start / room } else { 0.5 };
            (share * f64::from(FaceFrame::MAX_POSITION)).round() as u16
        };
        let zoom = (self.zoom * f64::from(FaceFrame::MIN_ZOOM)).round() as u16;
        FaceFrame::try_new(position(self.left, width), position(self.top, height), zoom)
            .unwrap_or(FaceFrame::MIDDLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(frame: FaceFrame) -> PhotoFraming {
        let photo = PhotoSize {
            width: 800.0,
            height: 400.0,
        };
        PhotoFraming::new(photo, frame)
    }

    fn start(framing: PhotoFraming) -> (f64, f64) {
        (framing.left(), framing.top())
    }

    #[test]
    fn a_photo_opens_as_it_was_saved() {
        for (left, top, zoom) in [(500, 500, 100), (0, 500, 100), (120, 870, 340)] {
            let frame = FaceFrame::try_new(left, top, zoom).unwrap();
            assert_eq!(wide(frame).frame(), frame);
        }
    }

    #[test]
    fn a_photo_moves_with_the_finger_and_stops_at_its_sides() {
        let middle = wide(FaceFrame::MIDDLE);
        assert_eq!(start(middle), (-0.5, 0.0));
        assert_eq!(start(middle.moved(0.25, 0.3)), (-0.25, 0.0));
        assert_eq!(middle.moved(9.0, 0.0).frame().left(), 0);
        assert_eq!(middle.moved(-9.0, 0.0).frame().left(), 1000);
    }

    #[test]
    fn a_photo_grows_around_the_middle_of_the_square() {
        let grown = wide(FaceFrame::MIDDLE).moved(0.25, 0.0).zoomed(2.0);
        assert_eq!((grown.size().width, grown.size().height), (4.0, 2.0));
        assert_eq!(start(grown), (-1.0, -0.5));
        let small = wide(FaceFrame::try_new(0, 0, 300).unwrap()).zoomed(1.0);
        assert_eq!(start(small), (0.0, 0.0), "it covers the square again");
        assert_eq!(small.zoomed(99.0).frame().zoom(), FaceFrame::MAX_ZOOM);
    }
}
