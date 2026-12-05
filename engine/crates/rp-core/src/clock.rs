use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Monotonic timestamp in microseconds from an arbitrary clock epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TimestampUs(u64);

impl TimestampUs {
    #[must_use]
    pub const fn from_micros(us: u64) -> Self {
        Self(us)
    }

    #[must_use]
    pub const fn as_micros(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn saturating_add(self, delta_us: u64) -> Self {
        Self(self.0.saturating_add(delta_us))
    }

    #[must_use]
    pub const fn saturating_sub(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

/// Injectable monotonic time source (QPC on Windows, `CLOCK_MONOTONIC` on Linux).
pub trait Clock: Send + Sync {
    fn now_us(&self) -> TimestampUs;
}

impl<C: Clock + ?Sized> Clock for Arc<C> {
    fn now_us(&self) -> TimestampUs {
        (**self).now_us()
    }
}

impl<C: Clock + ?Sized> Clock for &C {
    fn now_us(&self) -> TimestampUs {
        (**self).now_us()
    }
}

/// Real monotonic clock backed by `std::time::Instant`.
#[derive(Debug, Clone)]
pub struct MonotonicClock {
    epoch: Instant,
}

impl MonotonicClock {
    #[must_use]
    pub fn new() -> Self {
        Self {
            epoch: Instant::now(),
        }
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for MonotonicClock {
    fn now_us(&self) -> TimestampUs {
        let elapsed = u64::try_from(self.epoch.elapsed().as_micros()).unwrap_or(u64::MAX);
        TimestampUs::from_micros(elapsed)
    }
}

/// Deterministic controllable clock for unit and integration tests.
#[derive(Debug)]
pub struct FakeClock {
    now_us: AtomicU64,
}

impl FakeClock {
    #[must_use]
    pub const fn new(start_us: u64) -> Self {
        Self {
            now_us: AtomicU64::new(start_us),
        }
    }

    pub fn advance_us(&self, delta_us: u64) -> TimestampUs {
        let prev = self.now_us.fetch_add(delta_us, Ordering::SeqCst);
        TimestampUs::from_micros(prev.saturating_add(delta_us))
    }

    pub fn set_us(&self, value_us: u64) {
        self.now_us.store(value_us, Ordering::SeqCst);
    }
}

impl Default for FakeClock {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Clock for FakeClock {
    fn now_us(&self) -> TimestampUs {
        TimestampUs::from_micros(self.now_us.load(Ordering::SeqCst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_clock_advances_and_sets_deterministically() {
        let clock = FakeClock::new(1_000);
        assert_eq!(clock.now_us(), TimestampUs::from_micros(1_000));

        let next = clock.advance_us(2_500);
        assert_eq!(next, TimestampUs::from_micros(3_500));
        assert_eq!(clock.now_us(), TimestampUs::from_micros(3_500));

        clock.set_us(42);
        assert_eq!(clock.now_us(), TimestampUs::from_micros(42));
    }

    #[test]
    fn monotonic_clock_never_goes_backwards() {
        let clock = MonotonicClock::new();
        let t1 = clock.now_us();
        let t2 = clock.now_us();
        assert!(t2 >= t1);
    }

    #[test]
    fn arc_clock_forwards_to_inner() {
        let clock = Arc::new(FakeClock::new(500));
        let handle: Arc<FakeClock> = Arc::clone(&clock);
        assert_eq!(handle.now_us(), TimestampUs::from_micros(500));
        clock.advance_us(250);
        assert_eq!(handle.now_us(), TimestampUs::from_micros(750));
    }
}
