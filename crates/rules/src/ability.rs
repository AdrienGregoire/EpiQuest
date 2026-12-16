/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** ability.rs
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ability {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Cha,
}

impl Ability {
    /// The six abilities in the usual character sheet order.
    pub const ALL: [Ability; 6] = [
        Ability::Str,
        Ability::Dex,
        Ability::Con,
        Ability::Int,
        Ability::Wis,
        Ability::Cha,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ability::Str => "Strength",
            Ability::Dex => "Dexterity",
            Ability::Con => "Constitution",
            Ability::Int => "Intelligence",
            Ability::Wis => "Wisdom",
            Ability::Cha => "Charisma",
        }
    }

    /// "Strength" / "strength" / "STR" -> `Str`.
    pub fn from_name(name: &str) -> Option<Ability> {
        let lower = name.trim().to_lowercase();

        Ability::ALL
            .into_iter()
            .find(|a| a.name().to_lowercase() == lower || lower == format!("{a:?}").to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Ability::from_name("Constitution"), Some(Ability::Con));
        assert_eq!(Ability::from_name("wis"), Some(Ability::Wis));
        assert_eq!(Ability::from_name("Luck"), None);
    }
}
