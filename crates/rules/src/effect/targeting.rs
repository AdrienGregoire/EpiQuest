/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** targeting.rs
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Range {
    #[serde(rename = "self")]
    SelfOnly,
    Touch,
    Feet {
        normal: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        long: Option<u32>,
    },
    Sight,
    Unlimited,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetFilter {
    #[default]
    Creature,
    Humanoid,
    Ally,
    Enemy,
}

fn is_default_filter(filter: &TargetFilter) -> bool {
    *filter == TargetFilter::Creature
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Targeting {
    #[serde(rename = "self")]
    SelfOnly,
    Single {
        #[serde(default, skip_serializing_if = "is_default_filter")]
        filter: TargetFilter,
    },
    Multiple {
        count: u32,
        #[serde(default, skip_serializing_if = "is_zero")]
        per_slot_level: u32,
        #[serde(default, skip_serializing_if = "is_false")]
        same_target_allowed: bool,
        #[serde(default, skip_serializing_if = "is_default_filter")]
        filter: TargetFilter,
    },
    /// Every creature in the area, allies included (the GM can adjust the list).
    Area {
        area: AreaShape,
        #[serde(default)]
        origin: AreaOrigin,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case", deny_unknown_fields)]
pub enum AreaShape {
    Sphere {
        radius_ft: u32,
    },
    Cone {
        length_ft: u32,
    },
    Line {
        length_ft: u32,
        width_ft: u32,
    },
    Cube {
        size_ft: u32,
    },
    Cylinder {
        radius_ft: u32,
        height_ft: u32,
    },
    Emanation {
        distance_ft: u32,
    },
}

impl AreaShape {
    pub(crate) fn sizes(&self) -> Vec<u32> {
        match self {
            AreaShape::Sphere { radius_ft } => vec![*radius_ft],
            AreaShape::Cone { length_ft } => vec![*length_ft],
            AreaShape::Line {
                length_ft,
                width_ft,
            } => vec![*length_ft, *width_ft],
            AreaShape::Cube { size_ft } => vec![*size_ft],
            AreaShape::Cylinder {
                radius_ft,
                height_ft,
            } => vec![*radius_ft, *height_ft],
            AreaShape::Emanation { distance_ft } => vec![*distance_ft],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaOrigin {
    #[default]
    Point,
    #[serde(rename = "self")]
    SelfOrigin,
}
