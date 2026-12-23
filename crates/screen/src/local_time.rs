//! The time where the page is open. Only the browser is asked: it knows the time zone and its
//! latest rules, and the pages carry no table of them.

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use js_sys::Date;
use wasm_bindgen::JsValue;

pub fn now() -> DateTime {
    at(Timestamp::now())
}

pub fn at(moment: Timestamp) -> DateTime {
    let date = Date::new(&JsValue::from_f64(moment.as_millisecond() as f64));
    // JavaScript counts the minutes from the local time to UTC, so east of Greenwich is negative.
    let seconds = -60.0 * date.get_timezone_offset();
    let offset = Offset::from_seconds(seconds as i32).unwrap_or(Offset::UTC);
    offset.to_datetime(moment)
}
