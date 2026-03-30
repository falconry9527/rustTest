use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher as _, PasswordVerifier as _, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::models::{AuthType, PersonInfo};

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    // Demo-friendly params; adjust for production.
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(password_hash.to_string())
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = argon2::PasswordHash::new(password_hash)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

pub fn new_sid() -> String {
    // sid doesn't need to be numeric; UUID is enough for demo (unpredictable).
    Uuid::new_v4().to_string()
}

pub fn now_naive() -> chrono::NaiveDateTime {
    Utc::now().naive_utc()
}

pub fn expires_in_days(days: i64) -> chrono::NaiveDateTime {
    (Utc::now() + Duration::days(days)).naive_utc()
}

pub fn person_info_from_row(email: String, id: Uuid) -> PersonInfo {
    PersonInfo { id, email }
}

pub fn auth_type_str(auth_type: AuthType) -> &'static str {
    match auth_type {
        AuthType::Member => "member",
        AuthType::CommunityStaff => "community_staff",
        AuthType::PlatformStaff => "platform_staff",
    }
}

