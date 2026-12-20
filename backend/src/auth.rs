use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use crate::{AppState, error::AppError};



#[derive(Debug, Serialize, Deserialize)]
pub struct VoterClaims {
    pub sub: i64,
    pub role: String,
    pub exp: usize,
}

pub struct VoterAuth {
    pub voter_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminClaims {
    pub sub: i64,
    pub role: String,
    pub exp: usize,
}

pub struct AdminAuth {
    pub admin_id: i64,
}

// ======================= create token ====================
pub fn create_voter_token(voter_id: i64, secret: &String) -> Result<String, AppError>{
    let exp = (chrono::Utc::now() + chrono::Duration::minutes(15)).timestamp() as usize;

    let claims = VoterClaims {
        sub: voter_id,
        role: "voter".to_string(),
        exp
    };

    let key = &EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let token = encode(
        &Header::default(), 
        &claims, 
        key,
    )?;
    Ok(token)
}
pub fn create_admin_token(admin_id: i64, secret: &String) -> Result<String, AppError>{
    let exp = (chrono::Utc::now() + chrono::Duration::hours(2)).timestamp() as usize;

    let claims = AdminClaims {
        sub: admin_id,
        role: "admin".to_string(),
        exp
    };

    let key = &EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let token = encode(
        &Header::default(), 
        &claims, 
        key,
    )?;
    Ok(token)
}

// ======================== vrify token =====================
pub fn verify_voter_token(token: &str, secret: &str) -> Result<VoterClaims, AppError> {
    let key = &DecodingKey::from_secret(secret.as_bytes())?;

    let token_data = decode::<VoterClaims>(
        token, 
        key, 
        &Validation::new(jsonwebtoken::Algorithm::HS256)
    )
    .map_err(|_| AppError::Unauthorized("Invalid Token".to_string()))?;

    if token_data.claims.role != "voter" {
        return Err(AppError::Unauthorized("Unauthorized".to_string()));
    }

    Ok(token_data.claims)
}
pub fn verify_admin_token(token: &str, secret: &str) -> Result<AdminClaims, AppError> {
    let key = &DecodingKey::from_secret(secret.as_bytes())?;

    let token_data = decode::<AdminClaims>(
        token, 
        key, 
        &Validation::new(jsonwebtoken::Algorithm::HS256)
    )
    .map_err(|_| AppError::Unauthorized("Invalid Token".to_string()))?;

    if token_data.claims.role != "admin" {
        return Err(AppError::Unauthorized("Unauthorized".to_string()));
    }

    Ok(token_data.claims)
}

// ==================== pasword hash =================
pub fn hash_password(pw: &str) -> Result<String, AppError> {
    let hash_pw = Argon2::default()
        .hash_password(pw.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?
        .to_string();
    Ok(hash_pw)
}

pub fn verify_password(pw: &str, pw_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(pw_hash) else {
        return false
    };
    let _ = Argon2::default().verify_password(pw.as_bytes(), &parsed).is_ok();
    true
}


// =================== impl auth ======================
impl FromRequestParts<AppState> for VoterAuth {

    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection>
    {
        let auth_headers = parts
            .headers
            .get(header::AUTHORIZATION)
            .ok_or_else(|| AppError::Unauthorized("Headers Auth invalid".to_string()))?
            .to_str()
            .map_err(|_| AppError::Unauthorized("Headers Invalid".to_string()))?;

        let token = auth_headers
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Token".to_string()))?;

        let claims = verify_voter_token(token, &state.jwt_voter_secret)?;

        Ok(VoterAuth { voter_id: claims.sub })
    }
}   


impl FromRequestParts<AppState> for AdminAuth {

    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection>
    {
        let auth_headers = parts
            .headers
            .get(header::AUTHORIZATION)
            .ok_or_else(|| AppError::Unauthorized("Headers Auth invalid".to_string()))?
            .to_str()
            .map_err(|_| AppError::Unauthorized("Headers Invalid".to_string()))?;

        let token = auth_headers
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Token".to_string()))?;

        let claims = verify_admin_token(token, &state.jwt_admin_secret)?;

        Ok(AdminAuth { admin_id: claims.sub })
    }
}   
