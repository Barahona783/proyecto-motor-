use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryBudgetError {
    LimitExceeded {
        requested_bytes: u64,
        used_bytes: u64,
        limit_bytes: u64,
    },
    CounterOverflow,
    LimitBelowUsage {
        used_bytes: u64,
        new_limit_bytes: u64,
    },
    ReleaseExceedsUsage {
        requested_bytes: u64,
        used_bytes: u64,
    },
}

impl Display for MemoryBudgetError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LimitExceeded {
                requested_bytes,
                used_bytes,
                limit_bytes,
            } => write!(
                formatter,
                "memory budget exceeded: requested {requested_bytes} bytes with \
                 {used_bytes} bytes in use and a limit of {limit_bytes} bytes"
            ),
            Self::CounterOverflow => write!(formatter, "memory usage counter overflowed"),
            Self::LimitBelowUsage {
                used_bytes,
                new_limit_bytes,
            } => write!(
                formatter,
                "new memory limit {new_limit_bytes} is below current usage {used_bytes}"
            ),
            Self::ReleaseExceedsUsage {
                requested_bytes,
                used_bytes,
            } => write!(
                formatter,
                "cannot release {requested_bytes} bytes when only {used_bytes} are allocated"
            ),
        }
    }
}

impl Error for MemoryBudgetError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryBudget {
    limit_bytes: Option<u64>,
    used_bytes: u64,
}

impl MemoryBudget {
    pub const fn new(limit_bytes: Option<u64>) -> Self {
        Self {
            limit_bytes,
            used_bytes: 0,
        }
    }

    pub const fn limit_bytes(&self) -> Option<u64> {
        self.limit_bytes
    }

    pub const fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    pub const fn available_bytes(&self) -> Option<u64> {
        match self.limit_bytes {
            Some(limit) => Some(limit - self.used_bytes),
            None => None,
        }
    }

    pub fn set_limit(&mut self, limit_bytes: Option<u64>) -> Result<(), MemoryBudgetError> {
        if let Some(limit) = limit_bytes {
            if limit < self.used_bytes {
                return Err(MemoryBudgetError::LimitBelowUsage {
                    used_bytes: self.used_bytes,
                    new_limit_bytes: limit,
                });
            }
        }

        self.limit_bytes = limit_bytes;
        Ok(())
    }

    pub fn try_allocate(&mut self, bytes: u64) -> Result<(), MemoryBudgetError> {
        let next_used = self
            .used_bytes
            .checked_add(bytes)
            .ok_or(MemoryBudgetError::CounterOverflow)?;

        if let Some(limit) = self.limit_bytes {
            if next_used > limit {
                return Err(MemoryBudgetError::LimitExceeded {
                    requested_bytes: bytes,
                    used_bytes: self.used_bytes,
                    limit_bytes: limit,
                });
            }
        }

        self.used_bytes = next_used;
        Ok(())
    }

    pub fn release(&mut self, bytes: u64) -> Result<(), MemoryBudgetError> {
        if bytes > self.used_bytes {
            return Err(MemoryBudgetError::ReleaseExceedsUsage {
                requested_bytes: bytes,
                used_bytes: self.used_bytes,
            });
        }

        self.used_bytes -= bytes;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{MemoryBudget, MemoryBudgetError};

    #[test]
    fn enforces_limit_without_changing_usage_on_failure() {
        let mut budget = MemoryBudget::new(Some(10));
        budget.try_allocate(8).unwrap();

        let result = budget.try_allocate(3);

        assert_eq!(
            result,
            Err(MemoryBudgetError::LimitExceeded {
                requested_bytes: 3,
                used_bytes: 8,
                limit_bytes: 10,
            })
        );
        assert_eq!(budget.used_bytes(), 8);
        assert_eq!(budget.available_bytes(), Some(2));
    }

    #[test]
    fn supports_unlimited_budget_and_checked_counter() {
        let mut budget = MemoryBudget::new(None);
        budget.try_allocate(u64::MAX).unwrap();
        assert_eq!(budget.available_bytes(), None);
        assert_eq!(
            budget.try_allocate(1),
            Err(MemoryBudgetError::CounterOverflow)
        );
    }

    #[test]
    fn rejects_lowering_limit_below_usage() {
        let mut budget = MemoryBudget::new(None);
        budget.try_allocate(12).unwrap();

        assert_eq!(
            budget.set_limit(Some(11)),
            Err(MemoryBudgetError::LimitBelowUsage {
                used_bytes: 12,
                new_limit_bytes: 11,
            })
        );
        assert_eq!(budget.limit_bytes(), None);
    }

    #[test]
    fn rejects_release_that_would_corrupt_accounting() {
        let mut budget = MemoryBudget::new(Some(10));
        budget.try_allocate(4).unwrap();

        assert_eq!(
            budget.release(5),
            Err(MemoryBudgetError::ReleaseExceedsUsage {
                requested_bytes: 5,
                used_bytes: 4,
            })
        );
        assert_eq!(budget.used_bytes(), 4);
    }
}
