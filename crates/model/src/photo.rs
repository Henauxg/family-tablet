use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PhotoId(u32);

impl PhotoId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Photo {
    pub id: PhotoId,
    pub caption: Caption,
}

/// A few words under a photo, or none, which fit on one line of the tablet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Caption(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the caption is longer than {} characters", Caption::MAX_CHARACTERS)]
pub struct CaptionTooLong;

impl Caption {
    pub const MAX_CHARACTERS: usize = 30;

    pub fn try_new(text: &str) -> Result<Self, CaptionTooLong> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let text = words.join(" ");
        if text.chars().count() <= Self::MAX_CHARACTERS {
            Ok(Self(text))
        } else {
            Err(CaptionTooLong)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Caption {
    type Error = CaptionTooLong;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<Caption> for String {
    fn from(caption: Caption) -> Self {
        caption.0
    }
}
