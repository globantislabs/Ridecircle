//! Garage: bike profile and pre-ride checklist models.

use serde::{Deserialize, Serialize};

/// The rider's bike profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bike {
    pub user_id: i64,
    pub nickname: String,
    pub make_model: String,
    pub odometer_km: u32,
    pub plate: String,
}

/// One pre-ride checklist line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: i64,
    pub user_id: i64,
    pub label: String,
    pub done: bool,
}

/// Validate a checklist label: 1..=60 chars.
pub fn valid_checklist_label(label: &str) -> bool {
    let l = label.trim();
    !l.is_empty() && l.chars().count() <= 60
}

/// Validate the odometer reading: non-negative, sane upper bound.
pub fn valid_odometer(km: u32) -> bool {
    km <= 5_000_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_rules() {
        assert!(valid_checklist_label("Chain lube"));
        assert!(!valid_checklist_label("   "));
        assert!(!valid_checklist_label(&"x".repeat(61)));
    }

    #[test]
    fn odometer_rules() {
        assert!(valid_odometer(12_345));
        assert!(!valid_odometer(6_000_000));
    }
}
