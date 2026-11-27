//! # Rust Repository Integration Tests: `update_profile_partial`
//!
//! Exercises `api::db::profile_repo::update_profile_partial()` directly against
//! a PostgreSQL database under transaction-scoped identity.
//!
//! Covers:
//! 1. Omitted nullable fields preserve existing values.
//! 2. Explicit null clears nullable fields to SQL NULL.
//! 3. Valid values replace existing values.
//! 4. Explicit null for required birth_date is rejected before database execution.
//! 5. Empty PATCH is rejected.
//! 6. Database errors / rollbacks do not leave partially updated records.
//! 7. Returned profile values match persisted database values.

mod common;

use api::db::profile_repo::{get_profile_by_user_id, update_profile_partial, upsert_profile};
use api::db::set_transaction_identity;
use chrono::NaiveDate;
use common::get_test_pool;
use domain::{CreateProfileRequest, DegreeLevel, ExperienceLevel, UpdateProfileRequest};
use uuid::Uuid;

async fn setup_test_user_profile(
    pool: &sqlx::PgPool,
    user_id: Uuid,
) -> domain::UserProfile {
    // 1. Ensure test user exists in auth.users
    sqlx::query("INSERT INTO auth.users (id, email) VALUES ($1, $2) ON CONFLICT (id) DO NOTHING")
        .bind(user_id)
        .bind(format!("user_{user_id}@hackforge.dev"))
        .execute(pool)
        .await
        .expect("Failed to seed auth user");

    let mut tx = pool.begin().await.expect("Failed to begin setup tx");
    set_transaction_identity(&mut tx, user_id)
        .await
        .expect("Failed to set tx identity");

    // Clean existing
    sqlx::query("DELETE FROM public.user_profiles WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .expect("Failed to clean existing profile");

    let create_req = CreateProfileRequest {
        full_name: "Original Name".to_string(),
        country_code: "US".to_string(),
        residence_region: Some("California".to_string()),
        birth_date: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
        is_student: true,
        academic_institution: Some("UC Berkeley".to_string()),
        graduation_year: Some(2026),
        degree_level: Some(DegreeLevel::Undergraduate),
        skills: vec!["Rust".to_string(), "SQL".to_string()],
        primary_technologies: vec!["Axum".to_string(), "PostgreSQL".to_string()],
        experience_level: ExperienceLevel::Intermediate,
        available_hours_per_week: 20,
        portfolio_url: Some("https://initial.dev".to_string()),
        github_handle: Some("initial-handle".to_string()),
    };

    let profile = upsert_profile(&mut tx, user_id, &create_req)
        .await
        .expect("Failed to seed initial profile");

    tx.commit().await.expect("Failed to commit setup tx");
    profile
}

#[tokio::test]
async fn test_update_profile_partial_omitted_nullable_fields_preserve_values() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => {
            eprintln!("SKIPPING: TEST_DATABASE_URL or DATABASE_URL not set");
            return;
        }
    };

    let user_id = Uuid::new_v4();
    let initial = setup_test_user_profile(&pool, user_id).await;

    // PATCH payload: only updates full_name and available_hours_per_week.
    // All 7 tri-state fields are None (omitted).
    let patch_req = UpdateProfileRequest {
        full_name: Some("Updated Full Name".to_string()),
        available_hours_per_week: Some(35),
        residence_region: None,
        birth_date: None,
        academic_institution: None,
        graduation_year: None,
        degree_level: None,
        portfolio_url: None,
        github_handle: None,
        ..Default::default()
    };
    assert!(patch_req.validate().is_ok());

    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_id).await.unwrap();

    let updated = update_profile_partial(&mut tx, user_id, &patch_req)
        .await
        .expect("update_profile_partial failed")
        .expect("profile not found");

    tx.commit().await.unwrap();

    // 1. Verify updated fields
    assert_eq!(updated.full_name, "Updated Full Name");
    assert_eq!(updated.available_hours_per_week, 35);

    // 2. Verify all omitted nullable fields are strictly preserved
    assert_eq!(updated.residence_region, initial.residence_region);
    assert_eq!(updated.academic_institution, initial.academic_institution);
    assert_eq!(updated.graduation_year, initial.graduation_year);
    assert_eq!(updated.degree_level, initial.degree_level);
    assert_eq!(updated.portfolio_url, initial.portfolio_url);
    assert_eq!(updated.github_handle, initial.github_handle);

    // 3. Verify omitted non-nullable fields are preserved
    assert_eq!(updated.country_code, initial.country_code);
    assert_eq!(updated.birth_date, initial.birth_date);
    assert_eq!(updated.is_student, initial.is_student);
    assert_eq!(updated.experience_level, initial.experience_level);

    // 4. Verify persisted state in database
    let mut check_tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut check_tx, user_id).await.unwrap();
    let persisted = get_profile_by_user_id(&mut check_tx, user_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated, persisted);
}

#[tokio::test]
async fn test_update_profile_partial_explicit_null_clears_nullable_fields() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_id = Uuid::new_v4();
    let _initial = setup_test_user_profile(&pool, user_id).await;

    // PATCH payload: explicitly sets all nullable fields to null
    let patch_req = UpdateProfileRequest {
        residence_region: Some(None),
        academic_institution: Some(None),
        graduation_year: Some(None),
        degree_level: Some(None),
        portfolio_url: Some(None),
        github_handle: Some(None),
        ..Default::default()
    };
    assert!(patch_req.validate().is_ok());

    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_id).await.unwrap();

    let updated = update_profile_partial(&mut tx, user_id, &patch_req)
        .await
        .expect("update_profile_partial failed")
        .expect("profile not found");

    tx.commit().await.unwrap();

    // Verify all nullable fields are now None (SQL NULL)
    assert!(updated.residence_region.is_none());
    assert!(updated.academic_institution.is_none());
    assert!(updated.graduation_year.is_none());
    assert!(updated.degree_level.is_none());
    assert!(updated.portfolio_url.is_none());
    assert!(updated.github_handle.is_none());

    // Verify non-cleared fields unchanged
    assert_eq!(updated.full_name, "Original Name");
    assert_eq!(
        updated.birth_date,
        NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()
    );

    // Verify persisted state in database directly
    let mut check_tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut check_tx, user_id).await.unwrap();
    let persisted = get_profile_by_user_id(&mut check_tx, user_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated, persisted);
}

#[tokio::test]
async fn test_update_profile_partial_valid_values_replace_existing() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_id = Uuid::new_v4();
    let _initial = setup_test_user_profile(&pool, user_id).await;

    let patch_req = UpdateProfileRequest {
        residence_region: Some(Some("Ontario".to_string())),
        academic_institution: Some(Some("University of Waterloo".to_string())),
        graduation_year: Some(Some(2027)),
        degree_level: Some(Some(DegreeLevel::Masters)),
        portfolio_url: Some(Some("https://alice.ca".to_string())),
        github_handle: Some(Some("alice-ontario".to_string())),
        ..Default::default()
    };
    assert!(patch_req.validate().is_ok());

    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_id).await.unwrap();

    let updated = update_profile_partial(&mut tx, user_id, &patch_req)
        .await
        .expect("update_profile_partial failed")
        .expect("profile not found");

    tx.commit().await.unwrap();

    assert_eq!(updated.residence_region.as_deref(), Some("Ontario"));
    assert_eq!(
        updated.academic_institution.as_deref(),
        Some("University of Waterloo")
    );
    assert_eq!(updated.graduation_year, Some(2027));
    assert_eq!(updated.degree_level, Some(DegreeLevel::Masters));
    assert_eq!(updated.portfolio_url.as_deref(), Some("https://alice.ca"));
    assert_eq!(updated.github_handle.as_deref(), Some("alice-ontario"));

    let mut check_tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut check_tx, user_id).await.unwrap();
    let persisted = get_profile_by_user_id(&mut check_tx, user_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated, persisted);
}

#[tokio::test]
async fn test_update_profile_explicit_null_birth_date_rejected_before_db() {
    // Parsing JSON with "birth_date": null
    let json_payload = r#"{"birth_date": null}"#;
    let req: UpdateProfileRequest = serde_json::from_str(json_payload).unwrap();
    assert_eq!(req.birth_date, Some(None));

    let val_err = req.validate().unwrap_err();
    assert!(val_err.to_string().contains("cannot be null because it is required"));
}

#[tokio::test]
async fn test_update_profile_empty_patch_rejected() {
    let json_payload = "{}";
    let req: UpdateProfileRequest = serde_json::from_str(json_payload).unwrap();
    let val_err = req.validate().unwrap_err();
    assert!(val_err.to_string().contains("must contain at least one field to update"));
}

#[tokio::test]
async fn test_update_profile_partial_transaction_rollback_safety() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_id = Uuid::new_v4();
    let initial = setup_test_user_profile(&pool, user_id).await;

    let patch_req = UpdateProfileRequest {
        full_name: Some("Tampered Name".to_string()),
        residence_region: Some(Some("Tampered Region".to_string())),
        ..Default::default()
    };

    // Begin and execute partial update inside transaction, then ROLLBACK
    {
        let mut tx = pool.begin().await.unwrap();
        set_transaction_identity(&mut tx, user_id).await.unwrap();

        let _ = update_profile_partial(&mut tx, user_id, &patch_req)
            .await
            .unwrap();

        tx.rollback().await.unwrap();
    }

    // In a fresh transaction, assert profile is completely untouched
    let mut check_tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut check_tx, user_id).await.unwrap();
    let current = get_profile_by_user_id(&mut check_tx, user_id)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(current.full_name, initial.full_name);
    assert_eq!(current.residence_region, initial.residence_region);
    assert_eq!(current, initial);
}
