//! # Database Security and Tenant Isolation Integration Tests
//!
//! Verifies Row-Level Security (RLS) enforcement, cross-tenant isolation,
//! connection pool hygiene, and constraint validation.

mod common;

use common::{create_test_opportunity, create_test_user, get_test_pool};
use uuid::Uuid;

/// Test 1: User A cannot read User B's private project records.
#[tokio::test]
async fn test_user_a_cannot_read_user_b_records() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => {
            eprintln!("SKIPPING: TEST_DATABASE_URL or DATABASE_URL not set");
            return;
        }
    };

    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_id = create_test_opportunity(&pool).await;
    let project_b_id = Uuid::new_v4();

    // 1. Seed Project owned by User B
    {
        let mut tx_b = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_b)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_b.to_string())
            .execute(&mut *tx_b)
            .await
            .unwrap();

        sqlx::query(
            "INSERT INTO project_profiles (id, user_id, opportunity_id, title) VALUES ($1, $2, $3, $4)"
        )
        .bind(project_b_id)
        .bind(user_b)
        .bind(opp_id)
        .bind("User B Confidential Project")
        .execute(&mut *tx_b)
        .await
        .unwrap();

        tx_b.commit().await.unwrap();
    }

    // 2. User A attempts to SELECT User B's project
    {
        let mut tx_a = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_a)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx_a)
            .await
            .unwrap();

        let rows = sqlx::query("SELECT * FROM project_profiles WHERE id = $1")
            .bind(project_b_id)
            .fetch_all(&mut *tx_a)
            .await
            .unwrap();

        assert_eq!(
            rows.len(),
            0,
            "Security Violation: User A was able to read User B's private project record"
        );
        tx_a.commit().await.unwrap();
    }
}

/// Test 2: User A cannot update or delete User B's private records.
#[tokio::test]
async fn test_user_a_cannot_update_or_delete_user_b_records() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_id = create_test_opportunity(&pool).await;
    let project_b_id = Uuid::new_v4();

    // Seed User B project
    {
        let mut tx_b = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_b)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_b.to_string())
            .execute(&mut *tx_b)
            .await
            .unwrap();

        sqlx::query(
            "INSERT INTO project_profiles (id, user_id, opportunity_id, title) VALUES ($1, $2, $3, $4)"
        )
        .bind(project_b_id)
        .bind(user_b)
        .bind(opp_id)
        .bind("User B Project")
        .execute(&mut *tx_b)
        .await
        .unwrap();

        tx_b.commit().await.unwrap();
    }

    // User A attempts UPDATE
    {
        let mut tx_a = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_a)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx_a)
            .await
            .unwrap();

        let update_res =
            sqlx::query("UPDATE project_profiles SET title = 'Tampered' WHERE id = $1")
                .bind(project_b_id)
                .execute(&mut *tx_a)
                .await
                .unwrap();
        assert_eq!(
            update_res.rows_affected(),
            0,
            "Security Violation: User A updated User B's project"
        );

        let delete_res = sqlx::query("DELETE FROM project_profiles WHERE id = $1")
            .bind(project_b_id)
            .execute(&mut *tx_a)
            .await
            .unwrap();
        assert_eq!(
            delete_res.rows_affected(),
            0,
            "Security Violation: User A deleted User B's project"
        );

        tx_a.commit().await.unwrap();
    }
}

/// Test 3: A request with missing transaction identity yields zero user records.
#[tokio::test]
async fn test_missing_identity_cannot_read_private_records() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE authenticated")
        .execute(&mut *tx)
        .await
        .unwrap();
    // Intentionally do NOT set request.jwt.claim.sub

    let rows = sqlx::query("SELECT * FROM project_profiles")
        .fetch_all(&mut *tx)
        .await
        .unwrap();

    assert_eq!(
        rows.len(),
        0,
        "Security Violation: Query without user identity returned private records"
    );
    tx.commit().await.unwrap();
}

/// Test 4: Transaction-local identity does not leak across pooled connection checkouts.
#[tokio::test]
async fn test_transaction_identity_does_not_leak_across_checkout() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_a = Uuid::new_v4();

    // 1. Transaction sets identity with is_local = true and commits
    {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    // 2. Next checkout from connection pool must NOT retain User A's identity
    {
        let mut conn = pool.acquire().await.unwrap();
        let sub_claim: Option<String> =
            sqlx::query_scalar("SELECT current_setting('request.jwt.claim.sub', true)")
                .fetch_one(&mut *conn)
                .await
                .unwrap();

        assert!(
            sub_claim.is_none() || sub_claim.unwrap().is_empty(),
            "Critical Security Bug: Residual identity leaked across pooled connection checkout"
        );
    }
}

/// Test 5: The application database role lacks superuser and BYPASSRLS privileges.
#[tokio::test]
async fn test_backend_role_lacks_super_and_bypassrls() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let mut conn = pool.acquire().await.unwrap();

    let has_bypassrls: bool =
        sqlx::query_scalar("SELECT rolbypassrls FROM pg_roles WHERE rolname = 'hackforge_backend'")
            .fetch_one(&mut *conn)
            .await
            .unwrap_or(false);

    let is_superuser: bool =
        sqlx::query_scalar("SELECT rolsuper FROM pg_roles WHERE rolname = 'hackforge_backend'")
            .fetch_one(&mut *conn)
            .await
            .unwrap_or(false);

    assert!(
        !has_bypassrls,
        "Configuration Failure: hackforge_backend has BYPASSRLS enabled"
    );
    assert!(
        !is_superuser,
        "Configuration Failure: hackforge_backend is a PostgreSQL superuser"
    );
}

/// Test 6: Public catalogue reads are limited to approved public tables.
#[tokio::test]
async fn test_public_catalogue_reads_limited_to_approved_tables() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE anon")
        .execute(&mut *tx)
        .await
        .unwrap();

    // 1. Reading public opportunities must succeed
    let opps = sqlx::query("SELECT * FROM opportunities WHERE status = 'published'")
        .fetch_all(&mut *tx)
        .await;
    assert!(
        opps.is_ok(),
        "Anon role should be allowed to SELECT published opportunities"
    );

    // 2. Reading private user projects must return 0 rows or be denied
    let projects = sqlx::query("SELECT * FROM project_profiles")
        .fetch_all(&mut *tx)
        .await;
    assert!(
        projects.is_err() || projects.unwrap().is_empty(),
        "Anon role must not access project_profiles"
    );

    tx.rollback().await.unwrap();
}

/// Test 7: Cross-user foreign-key references cannot attach one user's records to another's data.
#[tokio::test]
async fn test_cross_user_foreign_keys_prevent_attaching_records() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_id = create_test_opportunity(&pool).await;
    let project_b_id = Uuid::new_v4();

    // Create User B project
    {
        let mut tx_b = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_b)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_b.to_string())
            .execute(&mut *tx_b)
            .await
            .unwrap();

        sqlx::query(
            "INSERT INTO project_profiles (id, user_id, opportunity_id, title) VALUES ($1, $2, $3, $4)"
        )
        .bind(project_b_id)
        .bind(user_b)
        .bind(opp_id)
        .bind("User B Project")
        .execute(&mut *tx_b)
        .await
        .unwrap();

        tx_b.commit().await.unwrap();
    }

    // User A attempts to attach a strategy plan to User B's project
    {
        let mut tx_a = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated")
            .execute(&mut *tx_a)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx_a)
            .await
            .unwrap();

        let insert_res = sqlx::query(
            r#"
            INSERT INTO strategy_plans (
                id, project_id, concept_summary, recommended_tech_stack,
                mvp_scope_definition, generation_source
            ) VALUES (
                gen_random_uuid(), $1, 'Illicit Strategy', '{"tech": "rust"}',
                '{"scope": "test"}', 'deterministic_fallback'
            )
            "#,
        )
        .bind(project_b_id)
        .execute(&mut *tx_a)
        .await;

        // RLS WITH CHECK policy on strategy_plans requires EXISTS(project_profiles owned by current user)
        // This insert must fail or violate RLS policy
        assert!(
            insert_res.is_err(),
            "Security Violation: User A was able to attach strategy plan to User B's project"
        );
        tx_a.rollback().await.unwrap();
    }
}

/// Test 8: Invalid status and date constraints are rejected by PostgreSQL check constraints.
#[tokio::test]
async fn test_invalid_status_and_constraints_rejected() {
    let pool = match get_test_pool().await {
        Some(p) => p,
        None => return,
    };

    // 1. Invalid opportunity status
    let invalid_status_res = sqlx::query(
        r#"
        INSERT INTO opportunities (
            slug, title, organization_name, short_description, full_description,
            format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
            event_start_at, event_end_at, status
        ) VALUES (
            'test-invalid-status', 'Title', 'Org', 'Short', 'Full',
            'online', 1000.00, NOW(), NOW() + INTERVAL '5 days',
            NOW() + INTERVAL '6 days', NOW() + INTERVAL '7 days', 'INVALID_STATUS'
        )
        "#,
    )
    .execute(&pool)
    .await;
    assert!(
        invalid_status_res.is_err(),
        "Constraint check failed to reject invalid opportunity status"
    );

    // 2. Submission deadline after event end date
    let invalid_dates_res = sqlx::query(
        r#"
        INSERT INTO opportunities (
            slug, title, organization_name, short_description, full_description,
            format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
            event_start_at, event_end_at, status
        ) VALUES (
            'test-invalid-dates', 'Title', 'Org', 'Short', 'Full',
            'online', 1000.00, NOW(), NOW() + INTERVAL '10 days',
            NOW() + INTERVAL '5 days', NOW() + INTERVAL '7 days', 'draft'
        )
        "#,
    )
    .execute(&pool)
    .await;
    assert!(
        invalid_dates_res.is_err(),
        "chk_opportunity_dates failed to reject deadline > event_end"
    );
}
