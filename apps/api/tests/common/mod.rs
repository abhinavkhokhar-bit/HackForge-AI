//! Common test fixtures and helpers for database security testing.

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::time::Duration;
use uuid::Uuid;

pub async fn get_test_pool() -> Option<PgPool> {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .ok()?;
    if database_url.trim().is_empty() {
        return None;
    }

    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await
        .ok()
}

pub async fn create_test_opportunity(pool: &PgPool) -> Uuid {
    let opp_id = Uuid::new_v4();
    let slug = format!("test-hackathon-{}", Uuid::new_v4());

    sqlx::query(
        r#"
        INSERT INTO opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
            event_start_at, event_end_at, status, confidence_score
        ) VALUES (
            $1, $2, 'Test Hackathon', 'Test Org', 'Short description', 'Full description',
            'online', 50000.00, NOW(), NOW() + INTERVAL '10 days',
            NOW() + INTERVAL '11 days', NOW() + INTERVAL '14 days', 'published', 1.00
        )
        "#,
    )
    .bind(opp_id)
    .bind(slug)
    .execute(pool)
    .await
    .expect("Failed to seed test opportunity");

    opp_id
}

#[allow(dead_code)]
pub async fn create_test_user(pool: &PgPool, user_id: Uuid) {
    let email = format!("test-{}@hackforge.dev", user_id);
    sqlx::query("INSERT INTO auth.users (id, email) VALUES ($1, $2) ON CONFLICT (id) DO NOTHING")
        .bind(user_id)
        .bind(email)
        .execute(pool)
        .await
        .expect("Failed to seed test user");
}
