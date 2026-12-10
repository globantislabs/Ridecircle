//! Invite codes: short, unambiguous, human-readable codes used to join a ride.
//! Pure logic so it is testable without a server or RNG.

/// Alphabet without visually ambiguous characters (no 0/O/1/I/L).
pub const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
/// Number of random characters after the prefix.
pub const CODE_CHARS: usize = 5;
/// Human-friendly prefix shown with the code.
pub const CODE_PREFIX: &str = "RC-";

/// Derive an invite code deterministically from a 64-bit seed.
/// The server passes a random `u64`; tests pass fixed values.
pub fn code_from_seed(seed: u64) -> String {
    let mut n = seed;
    let mut chars = String::with_capacity(CODE_CHARS);
    for _ in 0..CODE_CHARS {
        chars.push(CODE_ALPHABET[(n % CODE_ALPHABET.len() as u64) as usize] as char);
        n /= CODE_ALPHABET.len() as u64;
    }
    format!("{CODE_PREFIX}{chars}")
}

/// Normalize raw user input into canonical code form: uppercase, drop
/// separators, then interpret the standard prefix. Accepts both `RC-AB2CD`
/// and bare `AB2CD`. Returns `None` for anything else.
pub fn normalize_code(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    // Two accepted shapes: "RC" + 5 code chars, or exactly 5 code chars.
    // (A bare 5-char body that happens to start with "RC" stays valid.)
    let body = match (cleaned.starts_with(CODE_PREFIX.trim_end_matches('-')), cleaned.len()) {
        (true, 7) => &cleaned[2..],
        (_, 5) => cleaned.as_str(),
        _ => return None,
    };
    if !body.chars().all(|c| CODE_ALPHABET.contains(&(c as u8))) {
        return None;
    }
    Some(format!("{CODE_PREFIX}{body}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_has_expected_shape() {
        let code = code_from_seed(0);
        assert_eq!(code, format!("{CODE_PREFIX}AAAAA"));
        let code = code_from_seed(u64::MAX);
        assert_eq!(code.len(), CODE_PREFIX.len() + CODE_CHARS);
        assert!(code.starts_with(CODE_PREFIX));
    }

    #[test]
    fn normalize_accepts_missing_prefix_and_case() {
        let expected = format!("{CODE_PREFIX}AB2CD");
        assert_eq!(normalize_code("RC-ab2cd").as_deref(), Some(expected.as_str()));
        assert_eq!(normalize_code("ab2cd").as_deref(), Some(expected.as_str()));
        assert_eq!(normalize_code(" rc-ab2cd ").as_deref(), Some(expected.as_str()));
    }

    #[test]
    fn normalize_rejects_wrong_shape() {
        assert!(normalize_code("RC-ABCD").is_none()); // 4 chars
        assert!(normalize_code("RC-ABCDEF").is_none()); // 6 chars
        assert!(normalize_code("RC-A0O1I").is_none()); // ambiguous chars
        assert!(normalize_code("").is_none());
    }

    #[test]
    fn alphabet_has_no_ambiguous_chars() {
        for ch in CODE_ALPHABET {
            assert!(!b"0O1IL".contains(ch), "ambiguous char {ch}");
        }
    }
}
