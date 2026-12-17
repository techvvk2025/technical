//! First-password flow (TASK-223/TASK-231): the server-side core of `setup_first_password`.
//! Failed attempts are counted per IP only (marker `#setup`), never per account name.

use super::password::validate_new_password;
use super::throttle::{self, Decision};
use super::users::{self, AuthUser};
use sqlx::PgPool;

const NOT_ALLOWED: &str = "Sai tên đăng nhập hoặc mật khẩu.";

pub enum SetupOutcome {
    Done(AuthUser),
    Refused(String),
}

/// Try to set the first password. `Err` only for a real database failure.
pub async fn attempt(
    pool: &PgPool,
    username: &str,
    new_password: &str,
    confirm_password: &str,
    ip: &str,
) -> Result<SetupOutcome, sqlx::Error> {
    let attempted = throttle::normalize_username(username);

    // Keep: a name locked through /login (or a blocked IP) cannot set a password
    if let Decision::Locked { minutes } = throttle::check(pool, &attempted, ip).await? {
        return Ok(SetupOutcome::Refused(throttle::locked_message(minutes)));
    }
    // Oversized input: refuse before any write or hash
    if username.len() > throttle::MAX_USERNAME_BYTES
        || new_password.len() > throttle::MAX_PASSWORD_BYTES
        || confirm_password.len() > throttle::MAX_PASSWORD_BYTES
    {
        return Ok(SetupOutcome::Refused(NOT_ALLOWED.to_string()));
    }
    // Input mistakes are not counted as failures
    if new_password != confirm_password {
        return Ok(SetupOutcome::Refused("Mật khẩu xác nhận không khớp.".to_string()));
    }
    if let Err(message) = validate_new_password(new_password, &attempted) {
        return Ok(SetupOutcome::Refused(message));
    }

    match users::set_first_password(pool, &attempted, new_password).await {
        Ok(Some(user)) => {
            throttle::record(pool, &attempted, ip, true).await?;
            Ok(SetupOutcome::Done(user))
        }
        Ok(None) => {
            // Per IP only: a lost race or a wrong name must never lock an account
            throttle::record_ip_failure(pool, ip).await?;
            Ok(SetupOutcome::Refused(NOT_ALLOWED.to_string()))
        }
        Err(users::UserError::Db(e)) => Err(e),
        Err(e) => Ok(SetupOutcome::Refused(e.to_string())),
    }
}
