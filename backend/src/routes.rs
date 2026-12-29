use axum::{Json, extract::State};
use chrono::Utc;
use sqlx::{Pool, Sqlite};



use crate::cache::AppCache;
use crate::{
    AppState,  
    error::AppError, 
};
use crate::models::{
    AdminLoginRequest, AdminLoginResponse, AdminPublic, AdminRow, Candidate, CandidateResult, ElectionSetatus, ElectionSetting, ResultResponse, UpdateElectionSettingsRequest, VoterLoginRequest, VoterLoginResponse, VoterPublic, VoterRequest, VoterResponse, VoterRow
};
use crate::auth::{
    self, AdminAuth, VoterAuth, create_admin_token, create_voter_token
};



// =================== check ========================
pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await?;

    Ok(Json(
        serde_json::json!({ "status": "ok", "database": "connected"}),
    ))
}
pub async fn election_settings_check(
    State(state): State<AppState>,
) -> Result<Json<ElectionSetting>, AppError> {

    let cache = state.cache.read().await;

    Ok(Json(cache.settings.clone()))
}
pub async fn candidates_check(
    State(state): State<AppState>,
) -> Result<Json<Vec<Candidate>>, AppError> {

    let cache = state.cache.read().await;

    Ok(Json(cache.candidates.clone()))
}


// ==================== login =====================
pub async fn voter_login(
    State(state): State<AppState>,
    Json(payload): Json<VoterLoginRequest>
) -> Result<Json<VoterLoginResponse>, AppError> {
    let nis = payload.nis.trim();
    let birthday = payload.birthday.trim();

    if nis.is_empty() || birthday.is_empty() {
        return Err(AppError::BadRequest("Bad Request".to_string()))
    }
    let voter = sqlx::query_as::<_, VoterRow>("SELECT * FROM voters WHERE nis = ?")
        .bind(nis)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid NIS or birthday".to_string()))?;


    if let Some(lock_str) = &voter.locked_until
        && let Ok(locked_until) = chrono::DateTime::parse_from_rfc3339(lock_str)
        && chrono::Utc::now() < locked_until.to_utc() {
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
        }

    if voter.birthday != birthday {

        let attempts = voter.failed_attempts + 1;

        sqlx::query("UPDATE voters SET failed_attempts = ? WHERE id = ?")
                .bind(attempts)
                .bind(voter.id)
                .execute(&state.pool)
                .await?;

        if attempts >= 5 {
            let locked_until = Some((chrono::Utc::now() + chrono::Duration::minutes(15)).to_rfc3339());
            sqlx::query("UPDATE voters SET locked_until = ? WHERE id = ?")
                .bind(&locked_until)
                .bind(voter.id)
                .execute(&state.pool)
                .await?;
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
        }

        return Err(AppError::Unauthorized("invalid NIS or birthday".to_string()))
    }

    if voter.failed_attempts > 0 || voter.locked_until.is_some() {
        sqlx::query("UPDATE voters SET failed_attempts = 0, locked_until = NULL WHERE id = ?")
            .bind(voter.id)
            .execute(&state.pool)
            .await?;
    }

    let voter_public = VoterPublic {
        name: voter.name,
        class_name: voter.class_name,
        has_voted: voter.has_voted,
        voted_at: voter.voted_at
    };
     
    let token = create_voter_token(voter.id, &state.jwt_voter_secret)?;
    
    Ok(Json(VoterLoginResponse { token, voter: voter_public }))
}

pub async fn admin_login(
    State(state): State<AppState>,
    Json(payload): Json<AdminLoginRequest>
) -> Result<Json<AdminLoginResponse>, AppError> {
    let username = payload.username.trim();
    let password = payload.password.trim();

    if username.is_empty() || password.is_empty() {
        return Err(AppError::BadRequest("Bad Request".to_string()))
    }
    let admin = sqlx::query_as::<_, AdminRow>("SELECT * FROM admins WHERE username = ?")
        .bind(username)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid username".to_string()))?;


    if let Some(lock_str) = &admin.locked_until
        && let Ok(locked_until) = chrono::DateTime::parse_from_rfc3339(lock_str)
        && chrono::Utc::now() < locked_until.to_utc() {
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
    }

    if !auth::verify_password(&payload.password, &admin.password_hash){
        let attempts = admin.failed_attempts + 1;

        sqlx::query("UPDATE admins SET failed_attempts = ? WHERE id = ?")
                .bind(attempts)
                .bind(admin.id)
                .execute(&state.pool)
                .await?;

        if attempts >= 5 {
            let locked_until = Some((chrono::Utc::now() + chrono::Duration::minutes(15)).to_rfc3339());
            sqlx::query("UPDATE admins SET locked_until = ? WHERE id = ?")
                .bind(&locked_until)
                .bind(admin.id)
                .execute(&state.pool)
                .await?;
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
        }

        return Err(AppError::Unauthorized("Invalid credential".to_string()));
    }

    if admin.failed_attempts > 0 || admin.locked_until.is_some() {
        sqlx::query("UPDATE admins SET failed_attempts = 0, locked_until = NULL WHERE id = ?")
            .bind(admin.id)
            .execute(&state.pool)
            .await?;
    }
    let admin_public = AdminPublic {
        username: admin.username,
    };

    let token = create_admin_token(admin.id, &state.jwt_admin_secret)?;
    
    Ok(Json(AdminLoginResponse { token, admin: admin_public }))
}


// ================== me ====================
pub async fn voter_me(
    State(state): State<AppState>,
    voter: VoterAuth
) -> Result<Json<VoterPublic>, AppError> {
    let voter_public = sqlx::query_as::<_, VoterPublic>("SELECT name, class_name, has_voted, voted_at FROM voters WHERE id = ?")
            .bind(voter.voter_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credential".to_string()))?;

    Ok(Json(voter_public))
}

pub async fn admin_me(
    State(state): State<AppState>,
    admin: AdminAuth
) -> Result<Json<AdminPublic>, AppError>{

    let admin_public = sqlx::query_as::<_, AdminPublic>("SELECT username FROM admins WHERE id = ?")
            .bind(admin.admin_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credential".to_string()))?;

    Ok(Json(admin_public))
}

// ============== vote ================
pub async fn submit_vote(
    State(state): State<AppState>,
    voter: VoterAuth
    , Json(payload): Json<VoterRequest>
) -> Result<Json<VoterResponse>, AppError> {

    let cache = state.cache.read().await;

    if cache.settings.status != ElectionSetatus::Open {
        return Err(AppError::Forbidden("Election is not open yet".into()))
    } 
    if let Some(ref start_at) = cache.settings.start_at {
        if Utc::now() < chrono::DateTime::parse_from_rfc3339(&start_at)? {
            return Err(AppError::Forbidden("Election is not started yet".into()))
        }
    }
    if let Some(ref end_at) = cache.settings.end_at {
        if Utc::now() > chrono::DateTime::parse_from_rfc3339(&end_at)? {
            return Err(AppError::Forbidden("Election is ended".into()))
        }
    }   

    let voted_at = Utc::now().to_rfc3339();
    
    if !cache.candidates.iter().any(|c|c.id == payload.candidate_id) {
        return Err(AppError::BadRequest("Candidate Not found".into()));
    } drop(cache);

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    let result = sqlx::query("UPDATE voters SET has_voted = 1, voted_at = ? WHERE id = ? AND has_voted = 0")
            .bind(&voted_at)
            .bind(voter.voter_id)
            .execute(&mut *tx)
            .await?;
    
    if result.rows_affected() == 0 {
        return Err(AppError::Conflict("Cannot insert value to database".into()));
    }

    let now = Utc::now().format("%Y-%m-%d").to_string();

    sqlx::query("INSERT INTO votes (candidate_id, created_at) VALUES (?, ?)")
            .bind(payload.candidate_id)
            .bind(&now)
            .execute(&mut *tx)
            .await?;

    tx.commit().await?;

    Ok(Json(VoterResponse { status: "voted".into(), voted_at}))
}

// ============= admin utils =================
pub async fn update_election(
    State(state): State<AppState>,
    admin: AdminAuth,
    Json(payload): Json<UpdateElectionSettingsRequest>
) -> Result<Json<ElectionSetting>, AppError> {
    match payload.status.as_str() {
        "draft" | "open" | "paused" | "closed" => {}
        _ => return Err(AppError::BadRequest("Invalid election status".to_string()))
    }

    if let Some(ref s) = payload.start_at {
        chrono::DateTime::parse_from_rfc3339(s)
            .map_err(|_| AppError::BadRequest("Datetime must be RFC3339 formated".to_string()))?;
    }

    if let Some(ref s) = payload.end_at {
        chrono::DateTime::parse_from_rfc3339(s)
            .map_err(|_| AppError::BadRequest("Datetime must be RFC3339 formated".to_string()))?;
    }

    sqlx::query("UPDATE election_settings SET status = ?, start_at = ?, end_at = ?, publish_results = ?, updated_at = ? WHERE id = 1")
            .bind(&payload.status)
            .bind(payload.start_at)
            .bind(payload.end_at)
            .bind(&payload.publish_results)
            .bind(chrono::Utc::now().to_rfc3339())
            .execute(&state.pool)
            .await?;

    log_audit(
        &state.pool, 
        admin.admin_id, 
        "UPDATE ELECTION SETTINGS".into(), 
        Some(format!(
            "status = {},  
            publish = {},"
            ,payload.status
            // ,payload.start_at
            // ,payload.end_at
            ,payload.publish_results
        ))).await?;

    let fresh = AppCache::load(&state.pool).await?;
    let updated = fresh.settings.clone();
    *state.cache.write().await = fresh;

    Ok(Json(updated))
}   

pub async fn log_audit(
    pool: &Pool<Sqlite>,
    admin_id: i64,
    action: String,
    detail: Option<String>,
) -> Result<(), AppError>{
    sqlx::query("INSERT INTO audit_logs (
    admin_id,
    action,
    detail,
    created_at) VALUES (?, ?, ?, ?)")
            .bind(admin_id)
            .bind(action)
            .bind(detail)
            .bind(chrono::Utc::now().to_rfc3339())
            .execute(pool)
            .await?;
    Ok(())
}

pub async fn get_results(
    State(state): State<AppState>
) -> Result<Json<ResultResponse>, AppError>{
  let cache = state.cache.read().await;

  if !cache.settings.publish_results {
    return Err(AppError::Forbidden("Results not published yet".into()))
  }

  drop(cache);

  let results = sqlx::query_as::<_, CandidateResult>("
  SELECT c.id AS candidate_id, c.number, c.leader, c.co_leader, COUNT(v.id) AS votes_count 
  FROM candidates c
  LEFT JOIN votes v ON v.candidate_id = c.id
  GROUP BY c.id 
  ORDER BY c.number ASC
  ")
  .fetch_all(&state.pool)
  .await?;
  
  let total_votes: i64 = results.iter().map(|r|r.votes_count).sum();


  
//   let results = Vec::new(); 

//   let result_response: ResultResponse = ResultResponse { total_votes: (), results: () }

  Ok(Json(ResultResponse { total_votes, results }))
}