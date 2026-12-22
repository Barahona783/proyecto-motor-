use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClockError {
    InvalidDelta,
    InvalidTimeScale,
}

impl Display for ClockError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDelta => write!(formatter, "frame delta must be finite"),
            Self::InvalidTimeScale => {
                write!(formatter, "time scale must be finite and non-negative")
            }
        }
    }
}

impl Error for ClockError {}

#[derive(Debug, Clone)]
pub struct Clock {
    elapsed_seconds: f64,
    delta_seconds: f64,
    time_scale: f64,
    paused: bool,
    max_delta_seconds: f64,
}

impl Clock {
    pub fn new(max_delta_seconds: f64) -> Result<Self, ClockError> {
        if !max_delta_seconds.is_finite() || max_delta_seconds <= 0.0 {
            return Err(ClockError::InvalidDelta);
        }
        Ok(Self {
            elapsed_seconds: 0.0,
            delta_seconds: 0.0,
            time_scale: 1.0,
            paused: false,
            max_delta_seconds,
        })
    }

    pub fn tick(&mut self, raw_delta_seconds: f64) -> Result<f64, ClockError> {
        if !raw_delta_seconds.is_finite() {
            return Err(ClockError::InvalidDelta);
        }
        if self.paused {
            self.delta_seconds = 0.0;
            return Ok(0.0);
        }

        let clamped_delta = raw_delta_seconds.max(0.0).min(self.max_delta_seconds);
        self.delta_seconds = clamped_delta * self.time_scale;
        self.elapsed_seconds += self.delta_seconds;
        Ok(self.delta_seconds)
    }

    pub fn set_time_scale(&mut self, scale: f64) -> Result<(), ClockError> {
        if !scale.is_finite() || scale < 0.0 {
            return Err(ClockError::InvalidTimeScale);
        }
        self.time_scale = scale;
        Ok(())
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn delta_seconds(&self) -> f64 {
        self.delta_seconds
    }

    pub fn elapsed_seconds(&self) -> f64 {
        self.elapsed_seconds
    }
}

#[cfg(test)]
mod tests {
    use super::{Clock, ClockError};

    #[test]
    fn clamps_frame_delta_and_honors_pause_and_time_scale() {
        let mut clock = Clock::new(0.1).unwrap();
        clock.set_time_scale(2.0).unwrap();
        assert_eq!(clock.tick(1.0).unwrap(), 0.2);
        clock.set_paused(true);
        assert_eq!(clock.tick(0.05).unwrap(), 0.0);
        assert_eq!(clock.elapsed_seconds(), 0.2);
    }

    #[test]
    fn rejects_invalid_time_values() {
        let mut clock = Clock::new(0.1).unwrap();
        assert_eq!(clock.tick(f64::NAN), Err(ClockError::InvalidDelta));
        assert_eq!(
            clock.set_time_scale(-1.0),
            Err(ClockError::InvalidTimeScale)
        );
    }
}
