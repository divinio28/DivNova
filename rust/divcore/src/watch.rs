//! Stops long work: on request of the learner, or when it takes too long.

use crate::DivError;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Looked at regularly by everything that can be long. Copies share the same request to stop.
#[derive(Debug, Clone, Default)]
pub struct Watch {
    stopped: Arc<AtomicBool>,
    end: Option<Instant>,
}

impl Watch {
    /// Work that must end before `limit` from now.
    pub fn with_limit(limit: Duration) -> Self {
        Self {
            stopped: Arc::default(),
            end: Instant::now().checked_add(limit),
        }
    }

    /// Same request to stop, with a time limit counted from now.
    pub fn limited(&self, limit: Duration) -> Self {
        Self {
            stopped: self.stopped.clone(),
            end: Instant::now().checked_add(limit),
        }
    }

    /// Asks the work to stop. It does at its next check.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    /// An error once the work has to stop.
    pub fn check(&self) -> Result<(), DivError> {
        if self.stopped.load(Ordering::Relaxed) {
            return Err(DivError::Cancelled);
        }
        if self.end.is_some_and(|end| Instant::now() >= end) {
            return Err(DivError::TooComplex("time".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_on_request_or_when_time_is_over() {
        let free = Watch::default();
        assert_eq!(free.check(), Ok(()));
        let copy = free.limited(Duration::from_secs(3600));
        assert_eq!(copy.check(), Ok(()));
        free.stop();
        assert_eq!(copy.check(), Err(DivError::Cancelled));
        assert_eq!(
            Watch::with_limit(Duration::ZERO).check(),
            Err(DivError::TooComplex("time".into()))
        );
    }
}
