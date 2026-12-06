/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** duration.rs
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Duration {
    Instantaneous,
    Rounds {
        count: u32,
    },
    Minutes {
        count: u32,
    },
    Hours {
        count: u32,
    },
    UntilRest {
        rest: Rest,
    },
    UntilDispelled,
    Special,
}

impl Duration {
    pub fn is_instantaneous(&self) -> bool {
        matches!(self, Duration::Instantaneous)
    }

    pub fn rounds(&self) -> Option<u32> {
        match self {
            Duration::Instantaneous => Some(0),
            Duration::Rounds { count } => Some(*count),
            Duration::Minutes { count } => Some(count * 10),
            Duration::Hours { count } => Some(count * 600),
            Duration::UntilRest { .. } | Duration::UntilDispelled | Duration::Special => None,
        }
    }

    fn has_zero_length(&self) -> bool {
        matches!(
            self,
            Duration::Rounds { count: 0 }
                | Duration::Minutes { count: 0 }
                | Duration::Hours { count: 0 }
        )
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if self.has_zero_length() {
            return Err("a timed duration needs a count of at least 1".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rest {
    Short,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnTiming {
    StartOfTurn,
    EndOfTurn,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_conversion() {
        assert_eq!(Duration::Minutes { count: 1 }.rounds(), Some(10));
        assert_eq!(Duration::Hours { count: 1 }.rounds(), Some(600));
        assert_eq!(Duration::Special.rounds(), None);
    }

    #[test]
    fn zero_length_is_rejected() {
        assert!(Duration::Rounds { count: 0 }.check().is_err());
        assert!(Duration::Rounds { count: 2 }.check().is_ok());
    }
}
