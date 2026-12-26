use dioxus::prelude::*;
use family_tablet_model::{PhotoInterval, TabletSettings};

use crate::saved_settings::{SaveOutcome, use_saved_settings};
use crate::texts::AdminTexts;

/// How long each photo stays, among what the family can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalChoice {
    ThirtySeconds,
    OneMinute,
    FiveMinutes,
    FifteenMinutes,
    OneHour,
    SixHours,
    OneDay,
}

impl IntervalChoice {
    const ALL: [Self; 7] = [
        Self::ThirtySeconds,
        Self::OneMinute,
        Self::FiveMinutes,
        Self::FifteenMinutes,
        Self::OneHour,
        Self::SixHours,
        Self::OneDay,
    ];

    fn seconds(self) -> u32 {
        match self {
            Self::ThirtySeconds => 30,
            Self::OneMinute => 60,
            Self::FiveMinutes => 5 * 60,
            Self::FifteenMinutes => 15 * 60,
            Self::OneHour => 60 * 60,
            Self::SixHours => 6 * 60 * 60,
            Self::OneDay => 24 * 60 * 60,
        }
    }
}

#[component]
pub fn PhotoIntervalChoice() -> Element {
    let texts = &AdminTexts::of_reader().photos;
    let saved = use_saved_settings();
    rsx! {
        div { class: "interval",
            if let Some(settings) = saved.current() {
                label { r#for: "interval", {texts.interval} }
                select {
                    id: "interval",
                    onchange: move |event: FormEvent| async move {
                        let seconds = event.value().parse().ok();
                        let interval = seconds.and_then(|seconds| PhotoInterval::try_from_seconds(seconds).ok());
                        if let Some(photo_interval) = interval {
                            saved.save(TabletSettings { photo_interval, ..settings }).await;
                        }
                    },
                    for choice in IntervalChoice::ALL {
                        option {
                            key: "{choice:?}",
                            value: "{choice.seconds()}",
                            selected: choice.seconds() == settings.photo_interval.seconds(),
                            {(texts.interval_choice)(choice)}
                        }
                    }
                }
            }
            SaveOutcome { saved }
        }
    }
}
