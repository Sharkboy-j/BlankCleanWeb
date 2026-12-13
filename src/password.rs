use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{Error, SaltString},
};
use std::{fs, io, path::Path};
use subtle::ConstantTimeEq;

const HASH_PATH: &str = "storage/password.phc";

pub enum Password {
    Initial(String),
    Stored(String),
}

impl Password {
    pub fn load() -> io::Result<Self> {
        match fs::read_to_string(HASH_PATH) {
            Ok(encoded) => {
                let hash = PasswordHash::new(&encoded).map_err(|_| io::ErrorKind::InvalidData)?;
                if hash.algorithm.as_str() != "argon2id"
                    || hash.salt.is_none()
                    || hash.hash.is_none()
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                Ok(Self::Stored(encoded))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let initial = fs::read_to_string("private/access")?.trim().to_owned();
                if initial.len() < 32 {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                Ok(Self::Initial(initial))
            }
            Err(error) => Err(error),
        }
    }

    pub fn verify(&self, candidate: &str) -> io::Result<bool> {
        match self {
            Self::Initial(key) => Ok(bool::from(
                key.as_bytes().ct_eq(candidate.trim().as_bytes()),
            )),
            Self::Stored(encoded) => {
                let hash = PasswordHash::new(encoded).map_err(|_| io::ErrorKind::InvalidData)?;
                match Argon2::default().verify_password(candidate.as_bytes(), &hash) {
                    Ok(()) => Ok(true),
                    Err(Error::Password) => Ok(false),
                    Err(_) => Err(io::ErrorKind::InvalidData.into()),
                }
            }
        }
    }

    pub fn replace(&mut self, password: &str) -> io::Result<()> {
        let salt = SaltString::generate(&mut rand::rngs::OsRng);
        let encoded = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| io::ErrorKind::InvalidData)?
            .to_string();
        crate::keychain::write_atomic(Path::new(HASH_PATH), encoded.as_bytes())?;
        *self = Self::Stored(encoded);
        Ok(())
    }
}
