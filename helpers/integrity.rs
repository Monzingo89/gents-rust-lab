//! Canonical SHA-256 values. File confinement and custody remain with callers.
use sha2::{Digest, Sha256};

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Hash the caller's unchanged compact JSON encoding.
pub fn json_digest(value: &impl serde::Serialize) -> anyhow::Result<String> {
    Ok(digest(&serde_json::to_vec(value)?))
}

pub fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_lowercase_identity_without_coercion() {
        assert_eq!(
            digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(is_sha256(&digest(b"abc")));
        for invalid in [
            "a".repeat(63),
            "a".repeat(65),
            "A".repeat(64),
            "g".repeat(64),
            "é".repeat(32),
        ] {
            assert!(!is_sha256(&invalid));
        }
    }
}
