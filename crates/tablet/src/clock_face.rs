use std::f64::consts::PI;

use chrono::{NaiveTime, Timelike};
use dioxus::prelude::*;

const CENTER: f64 = 100.0;
const NUMBER_RADIUS: f64 = 71.0;

/// An analog clock. It has no second hand, which would only distract.
#[component]
pub fn ClockFace(time: NaiveTime) -> Element {
    let hands = HandAngles::at(time);
    rsx! {
        svg { class: "clock-face", view_box: "0 0 200 200",
            circle { class: "rim", cx: "100", cy: "100", r: "96" }
            for minute in 0..60_u32 {
                line {
                    key: "{minute}",
                    class: if minute % 5 == 0 { "hour-mark" } else { "minute-mark" },
                    x1: "100",
                    y1: "8",
                    x2: "100",
                    y2: if minute % 5 == 0 { "15" } else { "11" },
                    transform: "rotate({minute * 6} 100 100)",
                }
            }
            for number in 1..=12_u32 {
                text {
                    key: "{number}",
                    x: "{number_position(number).x:.1}",
                    y: "{number_position(number).y:.1}",
                    "{number}"
                }
            }
            line {
                class: "hour-hand",
                x1: "100",
                y1: "100",
                x2: "100",
                y2: "66",
                transform: "rotate({hands.hour} 100 100)",
            }
            line {
                class: "minute-hand",
                x1: "100",
                y1: "100",
                x2: "100",
                y2: "48",
                transform: "rotate({hands.minute} 100 100)",
            }
            circle { class: "hub", cx: "100", cy: "100", r: "7" }
        }
    }
}

struct Position {
    x: f64,
    y: f64,
}

fn number_position(number: u32) -> Position {
    let angle = f64::from(number) * PI / 6.0;
    Position {
        x: CENTER + NUMBER_RADIUS * angle.sin(),
        y: CENTER - NUMBER_RADIUS * angle.cos(),
    }
}

/// The hands' angles, in degrees clockwise from twelve o'clock.
#[derive(Debug, Clone, Copy, PartialEq)]
struct HandAngles {
    hour: f64,
    minute: f64,
}

impl HandAngles {
    fn at(time: NaiveTime) -> Self {
        let minute = f64::from(time.minute());
        Self {
            hour: f64::from(time.hour() % 12) * 30.0 + minute / 2.0,
            minute: minute * 6.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> HandAngles {
        HandAngles::at(NaiveTime::from_hms_opt(hour, minute, 0).unwrap())
    }

    #[test]
    fn hands_point_at_the_time() {
        assert_eq!(
            at(0, 0),
            HandAngles {
                hour: 0.0,
                minute: 0.0
            }
        );
        assert_eq!(
            at(3, 0),
            HandAngles {
                hour: 90.0,
                minute: 0.0
            }
        );
        assert_eq!(
            at(14, 30),
            HandAngles {
                hour: 75.0,
                minute: 180.0
            }
        );
    }
}
