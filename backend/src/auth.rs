use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};


use crate::error::AppError;



#[derive(Debug, Serialize, Deserialize)]
pub struct VoterClaims {
    pub sub: i64,
    pub role: String,
    pub exp: usize,
}

pub fn create_voter_token(voter_id: i64, secret: &str) -> Result<String, AppError>{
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
    let key = &DecodingKey::from_secret(secret.as_bytes())
        .map_err(|_| AppError::Unauthorized("Invalid Token".to_string()))?;

    let token_data = decode::<VoterClaims>(
        token, 
        key, 
        &Validation::new(jsonwebtoken::Algorithm::HS256)
    )?;

    if token_data.claims.role != "voter" {
        return Err(AppError::Unauthorized("Unauthorized".to_string()));
    }

    Ok(token_data.claims)
}