use chrono::{NaiveDateTime, TimeDelta};
use family_tablet_model::{CallPhase, CallReport};

use crate::contact::Contact;

const ANSWER_DELAY: TimeDelta = TimeDelta::seconds(7);
const UNANSWERED_DELAY: TimeDelta = TimeDelta::seconds(10);

/// A simulated call, whose outcome is known from the start.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    contact: Contact,
    outcome: Outcome,
    phase: CallPhase,
    phase_start: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Answered,
    Unanswered,
}

impl Call {
    pub fn new(contact: Contact, outcome: Outcome, now: NaiveDateTime) -> Self {
        Self {
            contact,
            outcome,
            phase: CallPhase::Ringing,
            phase_start: now,
        }
    }

    pub fn contact(&self) -> &Contact {
        &self.contact
    }

    pub fn phase(&self) -> CallPhase {
        self.phase
    }

    pub fn whole_minutes(&self, now: NaiveDateTime) -> i64 {
        (now - self.phase_start).num_minutes()
    }

    /// The call as it is at `now`, or `None` once the screen goes back to normal.
    pub fn advance(self, now: NaiveDateTime) -> Option<Self> {
        let elapsed = now - self.phase_start;
        match self.phase {
            CallPhase::Ringing if elapsed >= ANSWER_DELAY => {
                let phase = match self.outcome {
                    Outcome::Answered => CallPhase::Talking,
                    Outcome::Unanswered => CallPhase::Unanswered,
                };
                Some(Self {
                    phase,
                    phase_start: now,
                    ..self
                })
            }
            CallPhase::Unanswered if elapsed >= UNANSWERED_DELAY => None,
            CallPhase::Ringing | CallPhase::Talking | CallPhase::Unanswered => Some(self),
        }
    }

    pub fn report(&self) -> CallReport {
        CallReport {
            contact: self.contact.name.clone(),
            phase: self.phase,
            phase_start: self.phase_start,
        }
    }

    /// The call that `report` tells of, to show it.
    pub fn from_report(report: &CallReport, contacts: &[Contact]) -> Option<Self> {
        let contact = contacts
            .iter()
            .find(|contact| contact.name == report.contact)?;
        Some(Self {
            contact: contact.clone(),
            outcome: Outcome::Answered,
            phase: report.phase,
            phase_start: report.phase_start,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use chrono::NaiveDate;

    fn start() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 22)
            .unwrap()
            .and_hms_opt(10, 24, 0)
            .unwrap()
    }

    fn call(outcome: Outcome) -> Call {
        Call::new(sample::contacts().remove(0), outcome, start())
    }

    #[test]
    fn an_answered_call_lasts_until_someone_hangs_up() {
        let ringing = call(Outcome::Answered);
        assert_eq!(
            ringing.clone().advance(start() + TimeDelta::seconds(6)),
            Some(ringing.clone())
        );

        let answered = start() + ANSWER_DELAY;
        let talking = ringing.advance(answered).unwrap();
        assert_eq!(talking.phase(), CallPhase::Talking);

        let later = answered + TimeDelta::minutes(95);
        assert_eq!(talking.whole_minutes(later), 95);
        assert_eq!(talking.clone().advance(later), Some(talking));
    }

    #[test]
    fn an_unanswered_call_goes_back_to_the_normal_screen() {
        let unanswered = start() + ANSWER_DELAY;
        let call = call(Outcome::Unanswered).advance(unanswered).unwrap();
        assert_eq!(call.phase(), CallPhase::Unanswered);
        assert_eq!(call.advance(unanswered + UNANSWERED_DELAY), None);
    }

    #[test]
    fn a_report_shows_the_same_call() {
        let call = call(Outcome::Answered);
        assert_eq!(
            Call::from_report(&call.report(), &sample::contacts()),
            Some(call)
        );
    }
}
