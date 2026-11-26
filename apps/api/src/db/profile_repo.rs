//! User profile database operations under PostgreSQL transaction-local RLS.

use super::DbError;
use domain::{
    CreateProfileRequest, DegreeLevel, ExperienceLevel, UpdateProfileRequest, UserProfile,
};
use sqlx::{Postgres, Row, Transaction};
use std::str::FromStr;
use uuid::Uuid;

/// Retrieves the profile for the specified `user_id` inside an authenticated transaction.
///
/// Because `set_transaction_identity` was executed on `tx`, PostgreSQL RLS enforces
/// that only rows where `user_id = current_user_id()` can be selected.
pub async fn get_profile_by_user_id(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<Option<UserProfile>, DbError> {
    let row = sqlx::query(
        r#"
        SELECT 
            user_id, full_name, country_code, residence_region, birth_date,
            is_student, academic_institution, graduation_year, degree_level,
            skills, primary_technologies, experience_level, available_hours_per_week,
            portfolio_url, github_handle, created_at, updated_at
        FROM public.user_profiles
        WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch user profile");
        DbError::QueryError
    })?;

    match row {
        Some(r) => Ok(Some(map_row_to_profile(r)?)),
        None => Ok(None),
    }
}

/// Creates or updates a full user profile inside an authenticated transaction.
pub async fn upsert_profile(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    req: &CreateProfileRequest,
) -> Result<UserProfile, DbError> {
    let degree_str = req.degree_level.map(|d| d.as_str().to_string());
    let exp_str = req.experience_level.as_str().to_string();

    let row = sqlx::query(
        r#"
        INSERT INTO public.user_profiles (
            user_id, full_name, country_code, residence_region, birth_date,
            is_student, academic_institution, graduation_year, degree_level,
            skills, primary_technologies, experience_level, available_hours_per_week,
            portfolio_url, github_handle, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, NOW()
        )
        ON CONFLICT (user_id) DO UPDATE SET
            full_name = EXCLUDED.full_name,
            country_code = EXCLUDED.country_code,
            residence_region = EXCLUDED.residence_region,
            birth_date = EXCLUDED.birth_date,
            is_student = EXCLUDED.is_student,
            academic_institution = EXCLUDED.academic_institution,
            graduation_year = EXCLUDED.graduation_year,
            degree_level = EXCLUDED.degree_level,
            skills = EXCLUDED.skills,
            primary_technologies = EXCLUDED.primary_technologies,
            experience_level = EXCLUDED.experience_level,
            available_hours_per_week = EXCLUDED.available_hours_per_week,
            portfolio_url = EXCLUDED.portfolio_url,
            github_handle = EXCLUDED.github_handle,
            updated_at = NOW()
        RETURNING 
            user_id, full_name, country_code, residence_region, birth_date,
            is_student, academic_institution, graduation_year, degree_level,
            skills, primary_technologies, experience_level, available_hours_per_week,
            portfolio_url, github_handle, created_at, updated_at
        "#,
    )
    .bind(user_id)
    .bind(req.full_name.trim())
    .bind(&req.country_code)
    .bind(&req.residence_region)
    .bind(req.birth_date)
    .bind(req.is_student)
    .bind(&req.academic_institution)
    .bind(req.graduation_year)
    .bind(degree_str)
    .bind(&req.skills)
    .bind(&req.primary_technologies)
    .bind(exp_str)
    .bind(req.available_hours_per_week)
    .bind(&req.portfolio_url)
    .bind(&req.github_handle)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to upsert user profile");
        DbError::QueryError
    })?;

    map_row_to_profile(row)
}

/// Applies partial updates to an existing profile inside an authenticated transaction.
pub async fn update_profile_partial(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    req: &UpdateProfileRequest,
) -> Result<Option<UserProfile>, DbError> {
    // 1. Fetch current profile
    let existing = match get_profile_by_user_id(tx, user_id).await? {
        Some(p) => p,
        None => return Ok(None),
    };

    // 2. Merge updates
    let full_name = req
        .full_name
        .as_ref()
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.full_name);
    let country_code = req
        .country_code
        .as_ref()
        .cloned()
        .unwrap_or(existing.country_code);
    let residence_region = match &req.residence_region {
        Some(opt) => opt.clone(),
        None => existing.residence_region,
    };
    let birth_date = match req.birth_date {
        Some(Some(bd)) => bd,
        _ => existing.birth_date,
    };
    let is_student = req.is_student.unwrap_or(existing.is_student);
    let academic_institution = match &req.academic_institution {
        Some(opt) => opt.clone(),
        None => existing.academic_institution,
    };
    let graduation_year = match &req.graduation_year {
        Some(opt) => *opt,
        None => existing.graduation_year,
    };
    let degree_level = match &req.degree_level {
        Some(opt) => *opt,
        None => existing.degree_level,
    };
    let skills = req.skills.clone().unwrap_or(existing.skills);
    let primary_technologies = req
        .primary_technologies
        .clone()
        .unwrap_or(existing.primary_technologies);
    let experience_level = req.experience_level.unwrap_or(existing.experience_level);
    let available_hours_per_week = req
        .available_hours_per_week
        .unwrap_or(existing.available_hours_per_week);
    let portfolio_url = match &req.portfolio_url {
        Some(opt) => opt.clone(),
        None => existing.portfolio_url,
    };
    let github_handle = match &req.github_handle {
        Some(opt) => opt.clone(),
        None => existing.github_handle,
    };

    let degree_str = degree_level.map(|d| d.as_str().to_string());
    let exp_str = experience_level.as_str().to_string();

    let row = sqlx::query(
        r#"
        UPDATE public.user_profiles SET
            full_name = $2,
            country_code = $3,
            residence_region = $4,
            birth_date = $5,
            is_student = $6,
            academic_institution = $7,
            graduation_year = $8,
            degree_level = $9,
            skills = $10,
            primary_technologies = $11,
            experience_level = $12,
            available_hours_per_week = $13,
            portfolio_url = $14,
            github_handle = $15,
            updated_at = NOW()
        WHERE user_id = $1
        RETURNING 
            user_id, full_name, country_code, residence_region, birth_date,
            is_student, academic_institution, graduation_year, degree_level,
            skills, primary_technologies, experience_level, available_hours_per_week,
            portfolio_url, github_handle, created_at, updated_at
        "#,
    )
    .bind(user_id)
    .bind(full_name)
    .bind(country_code)
    .bind(residence_region)
    .bind(birth_date)
    .bind(is_student)
    .bind(academic_institution)
    .bind(graduation_year)
    .bind(degree_str)
    .bind(&skills)
    .bind(&primary_technologies)
    .bind(exp_str)
    .bind(available_hours_per_week)
    .bind(portfolio_url)
    .bind(github_handle)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to update user profile");
        DbError::QueryError
    })?;

    Ok(Some(map_row_to_profile(row)?))
}

fn map_row_to_profile(row: sqlx::postgres::PgRow) -> Result<UserProfile, DbError> {
    let degree_str: Option<String> = row.try_get("degree_level").map_err(|e| {
        tracing::error!(error = %e, "Failed to read degree_level");
        DbError::QueryError
    })?;

    let degree_level = match degree_str {
        Some(s) => Some(DegreeLevel::from_str(&s).map_err(|_| DbError::QueryError)?),
        None => None,
    };

    let exp_str: String = row.try_get("experience_level").map_err(|e| {
        tracing::error!(error = %e, "Failed to read experience_level");
        DbError::QueryError
    })?;

    let experience_level = ExperienceLevel::from_str(&exp_str).map_err(|_| DbError::QueryError)?;

    Ok(UserProfile {
        user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
        full_name: row.try_get("full_name").map_err(|_| DbError::QueryError)?,
        country_code: row
            .try_get("country_code")
            .map_err(|_| DbError::QueryError)?,
        residence_region: row
            .try_get("residence_region")
            .map_err(|_| DbError::QueryError)?,
        birth_date: row.try_get("birth_date").map_err(|_| DbError::QueryError)?,
        is_student: row.try_get("is_student").map_err(|_| DbError::QueryError)?,
        academic_institution: row
            .try_get("academic_institution")
            .map_err(|_| DbError::QueryError)?,
        graduation_year: row
            .try_get("graduation_year")
            .map_err(|_| DbError::QueryError)?,
        degree_level,
        skills: row.try_get("skills").map_err(|_| DbError::QueryError)?,
        primary_technologies: row
            .try_get("primary_technologies")
            .map_err(|_| DbError::QueryError)?,
        experience_level,
        available_hours_per_week: row
            .try_get("available_hours_per_week")
            .map_err(|_| DbError::QueryError)?,
        portfolio_url: row
            .try_get("portfolio_url")
            .map_err(|_| DbError::QueryError)?,
        github_handle: row
            .try_get("github_handle")
            .map_err(|_| DbError::QueryError)?,
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    })
}
