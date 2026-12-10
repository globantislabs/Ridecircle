//! User identity types shared by client and server.

use serde::{Deserialize, Serialize};

/// Platform role. Admins get the `/admin` console.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum UserRole {
    #[default]
    Rider,
    Admin,
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Rider => "rider",
            UserRole::Admin => "admin",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "rider" => Some(UserRole::Rider),
            "admin" => Some(UserRole::Admin),
            _ => None,
        }
    }
}

/// Public view of a user. The password hash never leaves the server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: i64,
    pub email: String,
    pub display_name: String,
    pub role: UserRole,
    pub bio: String,
}

/// Registration payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisterForm {
    pub email: String,
    pub display_name: String,
    pub password: String,
}

/// Login payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

/// Validate an email address loosely: non-empty local part, a domain that
/// contains a dot not at either end.
pub fn valid_email(email: &str) -> bool {
    let e = email.trim();
    let Some((local, domain)) = e.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Validate a display name: 2..=40 chars.
pub fn valid_display_name(name: &str) -> bool {
    let n = name.trim();
    (2..=40).contains(&n.chars().count())
}

/// Password policy: at least 8 characters.
pub fn valid_password(password: &str) -> bool {
    password.len() >= 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_validation() {
        assert!(valid_email("rider@ridecircle.app"));
        assert!(valid_email("a.b@c.io"));
        assert!(!valid_email("no-at-sign"));
        assert!(!valid_email("@nope.com"));
        assert!(!valid_email("x@y"));
        assert!(!valid_email("x@y."));
    }

    #[test]
    fn name_and_password_policy() {
        assert!(valid_display_name("Ravi Kumar"));
        assert!(!valid_display_name("R"));
        assert!(!valid_display_name(&"x".repeat(41)));
        assert!(valid_password("long-enough"));
        assert!(!valid_password("short"));
    }

    #[test]
    fn role_round_trip() {
        for role in [UserRole::Rider, UserRole::Admin] {
            assert_eq!(UserRole::parse(role.as_str()), Some(role));
        }
        assert_eq!(UserRole::parse("boss"), None);
    }
}
