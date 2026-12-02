//! User profile endpoints: `GET /api/v1/me`, `PATCH /api/v1/me`, and `PUT /api/v1/me`.

use crate::auth::AuthUser;
use crate::db::{profile_repo, set_transaction_identity, DbError};
use crate::error::ApiError;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use domain::{CreateProfileRequest, UpdateProfileRequest, UserProfile};
use sqlx::PgPool;

/// `GET /api/v1/me`
///
/// Retrieves the profile of the current authenticated user under PostgreSQL transaction RLS.
pub async fn get_me(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
) -> Result<Json<UserProfile>, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;

    // Scope transaction to verified user UUID
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let profile = profile_repo::get_profile_by_user_id(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    match profile {
        Some(p) => Ok(Json(p)),
        None => Err(ApiError::NotFound(
            "User profile has not been created yet. Please initialize your profile.".to_string(),
        )),
    }
}

/// `PATCH /api/v1/me`
///
/// Partially updates the profile fields of the current authenticated user.
pub async fn patch_me(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<Json<UserProfile>, ApiError> {
    // Validate request fields server-side
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;

    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let updated = profile_repo::update_profile_partial(&mut tx, user.id, &payload)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    match updated {
        Some(p) => Ok(Json(p)),
        None => Err(ApiError::NotFound(
            "User profile does not exist. Please initialize your profile with PUT /api/v1/me first.".to_string(),
        )),
    }
}

/// `PUT /api/v1/me`
///
/// Creates or fully updates the profile of the current authenticated user.
pub async fn put_me(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateProfileRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;

    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let profile = profile_repo::upsert_profile(&mut tx, user.id, &payload)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok((StatusCode::OK, Json(profile)))
}
