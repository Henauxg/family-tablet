use family_tablet_model::{CallCamera, CallPhase, CallReport};
use jiff::civil::DateTime;

use crate::contact::Contact;

/// A call as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    contact: Contact,
    phase: CallPhase,
    phase_start: DateTime,
    camera: CallCamera,
}

impl Call {
    pub fn new(contact: Contact, now: DateTime) -> Self {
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

    pub fn set_camera(&mut self, camera: CallCamera) {
        self.camera = camera;
    }

    pub fn enter(&mut self, phase: CallPhase, now: DateTime) {
        self.phase = phase;
        self.phase_start = now;
    }

    pub fn whole_minutes(&self, now: DateTime) -> i64 {
        now.duration_since(self.phase_start).as_mins()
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
    use family_tablet_model::{ContactCard, ContactId, ContactName};
    use jiff::civil;

    #[test]
    fn the_minutes_count_from_the_answer() {
        use jiff::ToSpan;

        let start = civil::date(2026, 12, 22).at(10, 24, 0, 0);
        let card = ContactCard {
            id: ContactId::new(1),
            name: ContactName::try_new("Marie").unwrap(),
            face: None,
        };
        let mut call = Call::new(card.into(), start);
        let answered = start + 30.seconds();
        call.enter(CallPhase::Talking, answered);
        call.set_camera(CallCamera::On);
        assert_eq!(call.whole_minutes(answered + 59.seconds()), 0);
        assert_eq!(call.whole_minutes(answered + 95.minutes()), 95);
        assert_eq!(Call::from(call.report()), call);
    }
}
