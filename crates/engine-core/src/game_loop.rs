use crate::clock::{Clock, ClockError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy)]
pub struct GameLoopConfig {
    pub fixed_step_seconds: f64,
    pub max_sub_steps: usize,
    pub max_frame_delta_seconds: f64,
}

impl Default for GameLoopConfig {
    fn default() -> Self {
        Self {
            fixed_step_seconds: 1.0 / 60.0,
            max_sub_steps: 5,
            max_frame_delta_seconds: 0.1,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameTiming {
    pub delta_seconds: f64,
    pub elapsed_seconds: f64,
    pub fixed_steps: usize,
    pub dropped_seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameLoopError {
    InvalidConfiguration,
    Clock(ClockError),
}

impl Display for GameLoopError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration => write!(formatter, "invalid game loop configuration"),
            Self::Clock(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for GameLoopError {}

impl From<ClockError> for GameLoopError {
    fn from(error: ClockError) -> Self {
        Self::Clock(error)
    }
}

pub struct GameLoop {
    config: GameLoopConfig,
    accumulator: f64,
    clock: Clock,
}

impl GameLoop {
    pub fn new(config: GameLoopConfig) -> Result<Self, GameLoopError> {
        if !config.fixed_step_seconds.is_finite()
            || config.fixed_step_seconds <= 0.0
            || config.max_sub_steps == 0
            || !config.max_frame_delta_seconds.is_finite()
            || config.max_frame_delta_seconds <= 0.0
        {
            return Err(GameLoopError::InvalidConfiguration);
        }
        Ok(Self {
            config,
            accumulator: 0.0,
            clock: Clock::new(config.max_frame_delta_seconds)?,
        })
    }

    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    pub fn clock_mut(&mut self) -> &mut Clock {
        &mut self.clock
    }

    pub fn advance(
        &mut self,
        raw_delta_seconds: f64,
        mut fixed_update: impl FnMut(f64),
        mut update: impl FnMut(f64),
    ) -> Result<FrameTiming, GameLoopError> {
        let delta = self.clock.tick(raw_delta_seconds)?;
        let mut fixed_steps = 0;
        if !self.clock.is_paused() {
            self.accumulator += delta;
            while self.accumulator >= self.config.fixed_step_seconds
                && fixed_steps < self.config.max_sub_steps
            {
                fixed_update(self.config.fixed_step_seconds);
                self.accumulator -= self.config.fixed_step_seconds;
                fixed_steps += 1;
            }
        }

        let dropped_steps = (self.accumulator / self.config.fixed_step_seconds).floor();
        let dropped_seconds = dropped_steps * self.config.fixed_step_seconds;
        if dropped_steps > 0.0 {
            self.accumulator -= dropped_seconds;
        }

        update(delta);
        Ok(FrameTiming {
            delta_seconds: delta,
            elapsed_seconds: self.clock.elapsed_seconds(),
            fixed_steps,
            dropped_seconds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{GameLoop, GameLoopConfig, GameLoopError};
    use std::cell::Cell;

    #[test]
    fn caps_fixed_steps_and_reports_dropped_time() {
        let mut game_loop = GameLoop::new(GameLoopConfig {
            fixed_step_seconds: 0.01,
            max_sub_steps: 2,
            max_frame_delta_seconds: 1.0,
        })
        .unwrap();
        let steps = Cell::new(0);
        let timing = game_loop
            .advance(0.055, |_| steps.set(steps.get() + 1), |_| {})
            .unwrap();

        assert_eq!(steps.get(), 2);
        assert_eq!(timing.fixed_steps, 2);
        assert!(timing.dropped_seconds >= 0.02);
        assert!(timing.dropped_seconds < 0.031);
    }

    #[test]
    fn rejects_invalid_loop_configuration() {
        assert_eq!(
            GameLoop::new(GameLoopConfig {
                fixed_step_seconds: 0.0,
                max_sub_steps: 5,
                max_frame_delta_seconds: 0.1,
            })
            .err(),
            Some(GameLoopError::InvalidConfiguration)
        );
    }
}
