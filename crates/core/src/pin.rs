use std::time::{SystemTime, UNIX_EPOCH};

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

use crate::{Error, Repository, Result};

pub const PIN_LENGTH: usize = 6;
pub const MAX_ATTEMPTS: u32 = 5;
pub const LOCK_SECONDS: i64 = 30;

const KEY_HASH: &str = "pin_hash";
const KEY_FAILED: &str = "pin_failed";
const KEY_LOCK: &str = "pin_lock_until";
const KEY_BIOMETRIC: &str = "pin_biometric";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinCheck {
    NotConfigured,
    Unlocked,
    Wrong { attempts_left: u32 },
    Locked { seconds_left: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinState {
    pub enabled: bool,
    pub biometric: bool,
    pub failed: u32,
    pub locked_until: i64,
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs() as i64)
        .unwrap_or(0)
}

pub fn is_valid_pin(pin: &str) -> bool {
    pin.len() == PIN_LENGTH && pin.bytes().all(|digit| digit.is_ascii_digit())
}

pub fn hash_pin(pin: &str) -> Result<String> {
    if !is_valid_pin(pin) {
        return Err(Error::InvalidTransaction("pin"));
    }
    let hash = Argon2::default()
        .hash_password(pin.as_bytes())
        .map_err(|_| Error::InvalidTransaction("pin hash"))?;
    Ok(hash.to_string())
}

pub fn verify_pin(pin: &str, stored: &str) -> bool {
    if !is_valid_pin(pin) || stored.is_empty() {
        return false;
    }
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(pin.as_bytes(), &parsed)
        .is_ok()
}

fn read_int(repo: &Repository, key: &str) -> i64 {
    repo.get_setting(key)
        .ok()
        .flatten()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0)
}

fn write_int(repo: &Repository, key: &str, value: i64) -> Result<()> {
    repo.set_setting(key, &value.to_string())
}

pub fn state(repo: &Repository) -> Result<PinState> {
    let hash = repo.get_setting(KEY_HASH)?.unwrap_or_default();
    Ok(PinState {
        enabled: !hash.is_empty(),
        biometric: read_int(repo, KEY_BIOMETRIC) == 1,
        failed: read_int(repo, KEY_FAILED) as u32,
        locked_until: read_int(repo, KEY_LOCK),
    })
}

pub fn is_enabled(repo: &Repository) -> Result<bool> {
    Ok(state(repo)?.enabled)
}

pub fn biometric_enabled(repo: &Repository) -> Result<bool> {
    Ok(state(repo)?.biometric)
}

pub fn set_biometric(repo: &Repository, enabled: bool) -> Result<()> {
    write_int(repo, KEY_BIOMETRIC, i64::from(enabled))
}

pub fn reset_failures(repo: &Repository) -> Result<()> {
    write_int(repo, KEY_FAILED, 0)?;
    write_int(repo, KEY_LOCK, 0)
}

pub fn set_pin(repo: &Repository, pin: &str) -> Result<()> {
    let hash = hash_pin(pin)?;
    repo.set_setting(KEY_HASH, &hash)?;
    reset_failures(repo)
}

pub fn clear_pin(repo: &Repository) -> Result<()> {
    repo.set_setting(KEY_HASH, "")?;
    write_int(repo, KEY_BIOMETRIC, 0)?;
    reset_failures(repo)
}

pub fn seconds_left(repo: &Repository, now: i64) -> Result<i64> {
    Ok((state(repo)?.locked_until - now).max(0))
}

pub fn check(repo: &Repository, pin: &str, now: i64) -> Result<PinCheck> {
    let current = state(repo)?;
    if !current.enabled {
        return Ok(PinCheck::NotConfigured);
    }
    if current.locked_until > now {
        return Ok(PinCheck::Locked {
            seconds_left: current.locked_until - now,
        });
    }
    if current.locked_until > 0 {
        reset_failures(repo)?;
    }
    let hash = repo.get_setting(KEY_HASH)?.unwrap_or_default();
    if verify_pin(pin, &hash) {
        reset_failures(repo)?;
        return Ok(PinCheck::Unlocked);
    }
    let failed = current.failed.saturating_add(1).min(MAX_ATTEMPTS);
    if failed >= MAX_ATTEMPTS {
        write_int(repo, KEY_FAILED, MAX_ATTEMPTS as i64)?;
        write_int(repo, KEY_LOCK, now + LOCK_SECONDS)?;
        Ok(PinCheck::Locked {
            seconds_left: LOCK_SECONDS,
        })
    } else {
        write_int(repo, KEY_FAILED, failed as i64)?;
        Ok(PinCheck::Wrong {
            attempts_left: MAX_ATTEMPTS - failed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_pins_are_six_digits_only() {
        assert!(is_valid_pin("123456"));
        assert!(!is_valid_pin("12345"));
        assert!(!is_valid_pin("1234567"));
        assert!(!is_valid_pin("12a456"));
    }

    #[test]
    fn hash_is_argon2_and_verifies_only_the_original_pin() {
        let hash = hash_pin("123456").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert_ne!(hash, "123456");
        assert!(verify_pin("123456", &hash));
        assert!(!verify_pin("654321", &hash));
        assert!(!verify_pin("12345", &hash));
        assert!(hash_pin("12345").is_err());
    }

    #[test]
    fn wrong_pin_locks_after_five_attempts_and_expires() {
        let repo = Repository::in_memory().unwrap();
        set_pin(&repo, "123456").unwrap();
        assert_eq!(state(&repo).unwrap().enabled, true);
        for expected in (1..MAX_ATTEMPTS).rev() {
            assert_eq!(
                check(&repo, "000000", 1000).unwrap(),
                PinCheck::Wrong {
                    attempts_left: expected
                }
            );
        }
        assert_eq!(
            check(&repo, "000000", 1000).unwrap(),
            PinCheck::Locked {
                seconds_left: LOCK_SECONDS
            }
        );
        assert_eq!(
            check(&repo, "123456", 1000).unwrap(),
            PinCheck::Locked {
                seconds_left: LOCK_SECONDS
            }
        );
        assert_eq!(check(&repo, "123456", 1031).unwrap(), PinCheck::Unlocked);
        assert_eq!(state(&repo).unwrap().failed, 0);
        assert_eq!(state(&repo).unwrap().locked_until, 0);
    }

    #[test]
    fn biometric_flag_and_clear_pin_work() {
        let repo = Repository::in_memory().unwrap();
        assert_eq!(check(&repo, "123456", 1).unwrap(), PinCheck::NotConfigured);
        set_pin(&repo, "123456").unwrap();
        set_biometric(&repo, true).unwrap();
        assert!(biometric_enabled(&repo).unwrap());
        clear_pin(&repo).unwrap();
        assert!(!state(&repo).unwrap().enabled);
        assert!(!biometric_enabled(&repo).unwrap());
    }
}
