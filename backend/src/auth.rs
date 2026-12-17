use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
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
            .ok_or_else(|| AppError::Unauthorized("yeah".to_string()))?
            .to_str()
            .map_err(|_| AppError::Unauthorized("some txt".to_string()))?;

        let token = auth_headers
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("akejla".to_string()))?;

        let claims = verify_voter_token(token, &state.jwt_voter_secret)?;

        Ok(VoterAuth { voter_id: claims.sub })
    }
}   