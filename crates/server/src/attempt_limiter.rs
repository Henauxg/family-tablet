use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use family_tablet_model::MemberId;

const MAX_ATTEMPTS: u32 = 10;
const WINDOW: Duration = Duration::from_secs(15 * 60);

/// What an attempt tries to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Member(MemberId),
    /// Every name without an account counts as one, so made-up names cannot fill the memory.
    UnknownMember,
    Pairing,
    Invitation,
    SignInCode,
}

/// Slows down whoever guesses a password or a code.
#[derive(Debug, Default)]
pub struct AttemptLimiter {
    windows: Mutex<HashMap<Target, Window>>,
}

#[derive(Debug)]
struct Window {
    start: Instant,
    attempts: u32,
}

impl AttemptLimiter {
    /// Counts an attempt, and says whether it may go on.
    pub async fn try_attempt(&self, target: Target) -> bool {
        let mut windows = self.windows.lock().await;
        let now = Instant::now();
        let window = windows.entry(target).or_insert(Window {
            start: now,
            attempts: 0,
        });
        if now.duration_since(window.start) >= WINDOW {
            *window = Window {
                start: now,
                attempts: 0,
            };
        }
        window.attempts = window.attempts.saturating_add(1);
        window.attempts <= MAX_ATTEMPTS
    }

    pub async fn clear(&self, target: Target) {
        self.windows.lock().await.remove(&target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time;

    #[tokio::test(start_paused = true)]
    async fn attempts_run_out_then_come_back() {
        let limiter = AttemptLimiter::default();
        for _ in 0..MAX_ATTEMPTS {
            assert!(limiter.try_attempt(Target::Pairing).await);
        }
        assert!(!limiter.try_attempt(Target::Pairing).await);
        assert!(limiter.try_attempt(Target::UnknownMember).await);

        time::advance(WINDOW).await;
        assert!(limiter.try_attempt(Target::Pairing).await);
    }
}
