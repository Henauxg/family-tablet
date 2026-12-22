use chrono::NaiveDateTime;
use family_tablet_model::{CallCamera, CallPhase, CallReport};

use crate::contact::Contact;

/// A call as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    contact: Contact,
    phase: CallPhase,
    phase_start: NaiveDateTime,
    camera: CallCamera,
}

impl Call {
    pub fn new(contact: Contact, now: NaiveDateTime) -> Self {
        Self {
            contact,
            phase: CallPhase::Ringing,
            phase_start: now,
            camera: CallCamera::Off,
        }
    }

    pub fn contact(&self) -> &Contact {
        &self.contact
    }

    pub fn phase(&self) -> CallPhase {
        self.phase
    }

    /// Whether the contact sees who calls.
    pub fn camera(&self) -> CallCamera {
        self.camera
    }

    pub fn answered(&mut self, camera: CallCamera, now: NaiveDateTime) {
        self.enter(CallPhase::Talking, now);
        self.camera = camera;
    }

    pub fn enter(&mut self, phase: CallPhase, now: NaiveDateTime) {
        self.phase = phase;
        self.phase_start = now;
    }

    pub fn whole_minutes(&self, now: NaiveDateTime) -> i64 {
        (now - self.phase_start).num_minutes()
    }

    pub fn report(&self) -> CallReport {
        CallReport {
            contact: self.contact.card.clone(),
            phase: self.phase,
            phase_start: self.phase_start,
            camera: self.camera,
        }
    }
}

impl From<CallReport> for Call {
    fn from(report: CallReport) -> Self {
        Self {
            contact: report.contact.into(),
            phase: report.phase,
            phase_start: report.phase_start,
            camera: report.camera,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeDelta};
    use family_tablet_model::{ContactCard, ContactId, ContactName};

    #[test]
    fn the_minutes_count_from_the_answer() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 22)
            .unwrap()
            .and_hms_opt(10, 24, 0)
            .unwrap();
        let card = ContactCard {
            id: ContactId::new(1),
            name: ContactName::try_new("Marie").unwrap(),
            face: None,
        };
        let mut call = Call::new(card.into(), start);
        let answered = start + TimeDelta::seconds(30);
        call.answered(CallCamera::On, answered);
        assert_eq!(call.whole_minutes(answered + TimeDelta::seconds(59)), 0);
        assert_eq!(call.whole_minutes(answered + TimeDelta::minutes(95)), 95);
        assert_eq!(Call::from(call.report()), call);
    }
}
