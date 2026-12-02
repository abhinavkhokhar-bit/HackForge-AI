//! Integration tests for HackForge AI opportunity intelligence repository.
//!
//! Verifies:
//! 1. Public catalog queries return only published/active/submission_closed opportunities.
//! 2. Draft and cancelled opportunities are never disclosed to non-admin callers.
//! 3. Saved opportunities are scoped exclusively to the authenticated user.
//! 4. Sources and requirement evidence respect the parent opportunity's public visibility.
//! 5. Administrative opportunity creation, publishing, and archiving workflows require verified `AdminIdentity`.

use api::auth::AdminIdentity;
use api::db::opportunity_repo;
use chrono::Utc;
use domain::{
    AuthenticatedUser, CreateEvidenceRequest, CreateOpportunityRequest, CreateSourceRequest,
    OpportunityCategory, OpportunityFormat, OpportunityListQuery, OpportunityStatus, SourceType,
    SourceVerificationStatus,
};
use sqlx::PgPool;
use uuid::Uuid;

/// Helper to construct a valid test opportunity creation request.
fn sample_create_opportunity_request(title: &str, status: OpportunityStatus) -> CreateOpportunityRequest {
    let now = Utc::now();
    CreateOpportunityRequest {
        title: title.to_string(),
        organization_name: "Test HackForge Curator".to_string(),
        short_description: "A valid test short description exceeding ten characters.".to_string(),
        full_description: "A comprehensive test full description explaining the competition requirements."
            .to_string(),
        format: OpportunityFormat::Online,
        category: OpportunityCategory::Hackathon,
        website_url: Some("https://example.com/test-hackathon".to_string()),
        application_url: Some("https://example.com/apply".to_string()),
        location_city: Some("San Francisco".to_string()),
        location_country_code: Some("US".to_string()),
        total_prize_pool_usd: Some(25000.0),
        registration_start_at: now,
        submission_deadline_at: now + chrono::Duration::days(30),
        event_start_at: now + chrono::Duration::days(5),
        event_end_at: now + chrono::Duration::days(30),
        is_featured: Some(false),
        status: Some(status),
        technologies: Some(vec!["Rust".to_string(), "PostgreSQL".to_string()]),
        timezone: Some("UTC".to_string()),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn test_list_public_opportunities_excludes_draft(pool: PgPool) {
    // 1. Admin creates one published opportunity and one draft opportunity
    let pub_req = sample_create_opportunity_request("Public Active Challenge", OpportunityStatus::Active);
    let draft_req = sample_create_opportunity_request("Confidential Draft Challenge", OpportunityStatus::Draft);

    let admin = AdminIdentity::for_test(Uuid::new_v4());
    let pub_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &pub_req, "Curator")
        .await
        .expect("Admin create published failed");

    let _draft_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &draft_req, "Curator")
        .await
        .expect("Admin create draft failed");

    // 2. Anonymous public listing query
    let query = OpportunityListQuery::default();
    let (items, total) = opportunity_repo::list_public_opportunities(&pool, &query, None)
        .await
        .expect("Public list failed");

    // 3. Assert draft record is completely excluded
    assert!(total >= 1);
    assert!(items.iter().any(|item| item.id == pub_opp.id));
    assert!(
        !items.iter().any(|item| item.status == OpportunityStatus::Draft),
        "Public opportunity list must NEVER contain draft records"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_opportunity_privacy_boundary(pool: PgPool) {
    // Create draft opportunity
    let admin = AdminIdentity::for_test(Uuid::new_v4());
    let draft_req = sample_create_opportunity_request("Internal Draft 2027", OpportunityStatus::Draft);
    let draft = opportunity_repo::admin_create_opportunity(&pool, &admin, &draft_req, "Curator")
        .await
        .expect("Create draft failed");

    // Public user query by ID must return None (404 Not Found without leaking existence)
    let public_result = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &draft.id.to_string(),
        None,
        None, // Not admin
    )
    .await
    .expect("Query failed");

    assert!(
        public_result.is_none(),
        "Public consumer must receive None for draft opportunity"
    );

    // Admin query for the same ID must successfully resolve the draft record
    let admin_result = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &draft.id.to_string(),
        None,
        Some(&admin), // Verified admin identity
    )
    .await
    .expect("Admin query failed");

    assert!(
        admin_result.is_some(),
        "Admin user must be able to view draft opportunity"
    );
    assert_eq!(admin_result.unwrap().opportunity.id, draft.id);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_saved_opportunities_user_isolation(pool: PgPool) {
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    sqlx::query("INSERT INTO auth.users (id, email) VALUES ($1, $2), ($3, $4) ON CONFLICT (id) DO NOTHING")
        .bind(user_a)
        .bind(format!("user_a_{}@hackforge.dev", user_a))
        .bind(user_b)
        .bind(format!("user_b_{}@hackforge.dev", user_b))
        .execute(&pool)
        .await
        .expect("Seed test users failed");

    // Create a published opportunity
    let admin = AdminIdentity::for_test(Uuid::new_v4());
    let pub_req = sample_create_opportunity_request("Bookmarkable Hackathon", OpportunityStatus::Active);
    let opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &pub_req, "Curator")
        .await
        .expect("Create opp failed");

    // User A saves the opportunity
    let saved = opportunity_repo::save_opportunity(
        &pool,
        user_a,
        opp.id,
        Some("Top target for my team".to_string()),
        Some("high".to_string()),
    )
    .await
    .expect("User A save failed");

    assert_eq!(saved.user_id, user_a);
    assert_eq!(saved.opportunity_id, opp.id);
    assert_eq!(saved.priority, "high");

    // User A can list their saved opportunities
    let user_a_saved = opportunity_repo::list_saved_opportunities(&pool, user_a)
        .await
        .expect("User A list failed");
    assert_eq!(user_a_saved.len(), 1);
    assert_eq!(user_a_saved[0].opportunity_id, opp.id);

    // User B lists saved opportunities - must be completely empty
    let user_b_saved = opportunity_repo::list_saved_opportunities(&pool, user_b)
        .await
        .expect("User B list failed");
    assert_eq!(
        user_b_saved.len(),
        0,
        "User B must not see User A's saved opportunities"
    );

    // User B attempts to delete User A's saved bookmark - must return false (0 rows deleted)
    let b_delete_attempt = opportunity_repo::remove_saved_opportunity(&pool, user_b, opp.id)
        .await
        .expect("Delete call failed");
    assert!(!b_delete_attempt, "User B cannot remove User A's saved bookmark");

    // User A removes their saved bookmark
    let a_delete = opportunity_repo::remove_saved_opportunity(&pool, user_a, opp.id)
        .await
        .expect("User A delete failed");
    assert!(a_delete, "User A must be able to remove own saved bookmark");

    // User A list is now empty
    let user_a_saved_after = opportunity_repo::list_saved_opportunities(&pool, user_a)
        .await
        .expect("List after delete failed");
    assert_eq!(user_a_saved_after.len(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_cannot_save_draft_opportunity(pool: PgPool) {
    let user_a = Uuid::new_v4();

    // Create a draft opportunity
    let admin = AdminIdentity::for_test(Uuid::new_v4());
    let draft_req = sample_create_opportunity_request("Secret Draft Challenge", OpportunityStatus::Draft);
    let draft_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &draft_req, "Curator")
        .await
        .expect("Create draft failed");

    // User A attempts to save the draft opportunity - must fail
    let save_attempt = opportunity_repo::save_opportunity(
        &pool,
        user_a,
        draft_opp.id,
        Some("Should fail".to_string()),
        Some("medium".to_string()),
    )
    .await;

    assert!(
        save_attempt.is_err(),
        "Saving a draft opportunity must be rejected"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn test_source_and_evidence_curation_lifecycle(pool: PgPool) {
    let admin = AdminIdentity::for_test(Uuid::new_v4());

    // 1. Create published opportunity
    let pub_req = sample_create_opportunity_request("Evidence Verified Challenge", OpportunityStatus::Active);
    let opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &pub_req, "Curator")
        .await
        .expect("Create opp failed");

    // 2. Attach an official source
    let source_req = CreateSourceRequest {
        source_type: SourceType::OfficialRules,
        canonical_url: "https://example.com/rules-2026".to_string(),
        source_title: "Official Hackathon Rulebook".to_string(),
        source_publisher: Some("Organizing Committee".to_string()),
        verification_status: Some(SourceVerificationStatus::Verified),
        notes: Some("Primary source for eligibility clauses".to_string()),
    };

    let source = opportunity_repo::admin_add_source(&pool, &admin, opp.id, &source_req)
        .await
        .expect("Add source failed");

    assert_eq!(source.opportunity_id, opp.id);
    assert_eq!(source.source_type, SourceType::OfficialRules);

    // 3. Attach requirement evidence linked to that source
    let evidence_req = CreateEvidenceRequest {
        source_id: source.id,
        eligibility_rule_id: None,
        verbatim_text: "Participants must be at least 18 years old on the start date.".to_string(),
        section_reference: Some("Section 4.1".to_string()),
        confidence_level: Some("high".to_string()),
    };

    let evidence = opportunity_repo::admin_add_evidence(&pool, &admin, opp.id, &evidence_req)
        .await
        .expect("Add evidence failed");

    assert_eq!(evidence.source_id, source.id);
    assert_eq!(evidence.opportunity_id, Some(opp.id));

    // 4. Retrieve complete opportunity detail and verify sources and evidence are populated
    let detail = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &opp.id.to_string(),
        None,
        None,
    )
    .await
    .expect("Get detail failed")
    .expect("Opportunity should be found");

    assert_eq!(detail.sources.len(), 1);
    assert_eq!(detail.sources[0].id, source.id);
    assert_eq!(detail.evidence.len(), 1);
    assert_eq!(detail.evidence[0].id, evidence.id);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_admin_publish_and_archive_lifecycle(pool: PgPool) {
    let admin = AdminIdentity::for_test(Uuid::new_v4());

    // 1. Create a draft opportunity
    let draft_req = sample_create_opportunity_request("Lifecycle Opportunity", OpportunityStatus::Draft);
    let opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &draft_req, "Curator")
        .await
        .expect("Create draft failed");

    assert_eq!(opp.status, OpportunityStatus::Draft);
    assert!(opp.published_at.is_none());

    // 2. Admin publishes opportunity
    let published = opportunity_repo::admin_set_status(&pool, &admin, opp.id, OpportunityStatus::Published)
        .await
        .expect("Publish failed")
        .expect("Opportunity should exist");

    assert_eq!(published.status, OpportunityStatus::Published);
    assert!(published.published_at.is_some());

    // 3. Admin archives opportunity
    let archived = opportunity_repo::admin_set_status(&pool, &admin, opp.id, OpportunityStatus::Archived)
        .await
        .expect("Archive failed")
        .expect("Opportunity should exist");

    assert_eq!(archived.status, OpportunityStatus::Archived);

    // 4. Public query for archived opportunity must return None
    let public_res = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &opp.id.to_string(),
        None,
        None,
    )
    .await
    .expect("Public query failed");

    assert!(public_res.is_none(), "Archived opportunity must not be visible to public users");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_list_public_opportunities_location_and_remote_filters(pool: PgPool) {
    let admin = AdminIdentity::for_test(Uuid::new_v4());

    // 1. Create online opportunity in Tokyo, JP
    let mut tokyo_req = sample_create_opportunity_request("Tokyo AI Hack", OpportunityStatus::Published);
    tokyo_req.location_city = Some("Tokyo".to_string());
    tokyo_req.location_country_code = Some("JP".to_string());
    tokyo_req.format = OpportunityFormat::Online;
    let tokyo_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &tokyo_req, "Curator")
        .await
        .expect("Create Tokyo opp failed");

    // 2. Create in-person opportunity in Berlin, DE
    let mut berlin_req = sample_create_opportunity_request("Berlin Rust Meet", OpportunityStatus::Published);
    berlin_req.location_city = Some("Berlin".to_string());
    berlin_req.location_country_code = Some("DE".to_string());
    berlin_req.format = OpportunityFormat::InPerson;
    let berlin_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &berlin_req, "Curator")
        .await
        .expect("Create Berlin opp failed");

    // 3. Filter by location = "Tokyo"
    let loc_query = OpportunityListQuery {
        location: Some("Tokyo".to_string()),
        ..Default::default()
    };
    let (loc_items, _loc_total) = opportunity_repo::list_public_opportunities(&pool, &loc_query, None)
        .await
        .expect("List location failed");
    assert!(loc_items.iter().any(|i| i.id == tokyo_opp.id));
    assert!(!loc_items.iter().any(|i| i.id == berlin_opp.id));

    // 4. Filter by remote = true (online/hybrid)
    let remote_query = OpportunityListQuery {
        remote: Some(true),
        ..Default::default()
    };
    let (remote_items, _) = opportunity_repo::list_public_opportunities(&pool, &remote_query, None)
        .await
        .expect("List remote failed");
    assert!(remote_items.iter().any(|i| i.id == tokyo_opp.id));
    assert!(!remote_items.iter().any(|i| i.id == berlin_opp.id));

    // 5. Filter by remote = false (in-person only)
    let inperson_query = OpportunityListQuery {
        remote: Some(false),
        ..Default::default()
    };
    let (inperson_items, _) = opportunity_repo::list_public_opportunities(&pool, &inperson_query, None)
        .await
        .expect("List inperson failed");
    assert!(!inperson_items.iter().any(|i| i.id == tokyo_opp.id));
    assert!(inperson_items.iter().any(|i| i.id == berlin_opp.id));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_list_public_opportunities_excludes_cancelled_and_archived(pool: PgPool) {
    let admin = AdminIdentity::for_test(Uuid::new_v4());

    // 1. Create active, cancelled, and archived opportunities
    let active_req = sample_create_opportunity_request("Active Event", OpportunityStatus::Active);
    let active_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &active_req, "Curator")
        .await
        .expect("Active opp failed");

    let cancelled_req = sample_create_opportunity_request("Cancelled Event", OpportunityStatus::Cancelled);
    let cancelled_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &cancelled_req, "Curator")
        .await
        .expect("Cancelled opp failed");

    let archived_req = sample_create_opportunity_request("Archived Event", OpportunityStatus::Archived);
    let archived_opp = opportunity_repo::admin_create_opportunity(&pool, &admin, &archived_req, "Curator")
        .await
        .expect("Archived opp failed");

    // 2. Query public listing
    let query = OpportunityListQuery::default();
    let (items, _) = opportunity_repo::list_public_opportunities(&pool, &query, None)
        .await
        .expect("Public list failed");

    assert!(items.iter().any(|i| i.id == active_opp.id));
    assert!(!items.iter().any(|i| i.id == cancelled_opp.id), "Cancelled opp must be excluded");
    assert!(!items.iter().any(|i| i.id == archived_opp.id), "Archived opp must be excluded");

    // 3. Query public detail for cancelled and archived
    let cancelled_detail = opportunity_repo::get_opportunity_by_id_or_slug(&pool, &cancelled_opp.id.to_string(), None, None)
        .await
        .expect("Get cancelled failed");
    assert!(cancelled_detail.is_none(), "Cancelled opp must return None to public");

    let archived_detail = opportunity_repo::get_opportunity_by_id_or_slug(&pool, &archived_opp.id.to_string(), None, None)
        .await
        .expect("Get archived failed");
    assert!(archived_detail.is_none(), "Archived opp must return None to public");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_database_enforced_admin_write_boundary(pool: PgPool) {
    let mut tx = pool.begin().await.unwrap();

    // 1. Ordinary authenticated transaction attempts direct INSERT into opportunities
    let user_id = Uuid::new_v4();
    api::db::set_transaction_identity(&mut tx, user_id).await.unwrap();

    let rogue_insert = sqlx::query(
        r#"
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'rogue-opp', 'Rogue', 'Org', 'Short', 'Full',
            'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published'
        )
        "#,
    )
    .execute(&mut *tx)
    .await;

    assert!(rogue_insert.is_err(), "Ordinary authenticated transaction MUST be rejected by database RLS");

    tx.rollback().await.unwrap();

    // 2. Verified admin transaction succeeds under database-enforced admin RLS using AdminIdentity
    let admin = AdminIdentity::for_test(Uuid::new_v4());
    let req = sample_create_opportunity_request("Authorized Admin Challenge", OpportunityStatus::Active);
    let created = opportunity_repo::admin_create_opportunity(&pool, &admin, &req, "Lead Curator")
        .await
        .expect("Admin transaction must succeed under admin RLS policy");

    assert_eq!(created.status, OpportunityStatus::Active);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_client_status_filter_cannot_expand_whitelist(pool: PgPool) {
    let admin = AdminIdentity::for_test(Uuid::new_v4());

    // 1. Provision active, submission_closed, draft, cancelled, archived records
    let active_req = sample_create_opportunity_request("Public Active 2026", OpportunityStatus::Active);
    let active = opportunity_repo::admin_create_opportunity(&pool, &admin, &active_req, "Curator").await.unwrap();

    let closed_req = sample_create_opportunity_request("Submission Closed 2026", OpportunityStatus::SubmissionClosed);
    let closed = opportunity_repo::admin_create_opportunity(&pool, &admin, &closed_req, "Curator").await.unwrap();

    let draft_req = sample_create_opportunity_request("Draft Canary", OpportunityStatus::Draft);
    let _draft = opportunity_repo::admin_create_opportunity(&pool, &admin, &draft_req, "Curator").await.unwrap();

    let cancelled_req = sample_create_opportunity_request("Cancelled Canary", OpportunityStatus::Cancelled);
    let _cancelled = opportunity_repo::admin_create_opportunity(&pool, &admin, &cancelled_req, "Curator").await.unwrap();

    let archived_req = sample_create_opportunity_request("Archived Canary", OpportunityStatus::Archived);
    let _archived = opportunity_repo::admin_create_opportunity(&pool, &admin, &archived_req, "Curator").await.unwrap();

    // 2. Querying explicitly for hidden statuses MUST return zero records (not all records)
    let draft_query = OpportunityListQuery {
        status: Some(OpportunityStatus::Draft),
        ..Default::default()
    };
    let (draft_items, draft_total) = opportunity_repo::list_public_opportunities(&pool, &draft_query, None).await.unwrap();
    assert_eq!(draft_total, 0, "Querying status=draft must return 0 records");
    assert!(draft_items.is_empty());

    let cancelled_query = OpportunityListQuery {
        status: Some(OpportunityStatus::Cancelled),
        ..Default::default()
    };
    let (cancelled_items, cancelled_total) = opportunity_repo::list_public_opportunities(&pool, &cancelled_query, None).await.unwrap();
    assert_eq!(cancelled_total, 0, "Querying status=cancelled must return 0 records");
    assert!(cancelled_items.is_empty());

    let archived_query = OpportunityListQuery {
        status: Some(OpportunityStatus::Archived),
        ..Default::default()
    };
    let (archived_items, archived_total) = opportunity_repo::list_public_opportunities(&pool, &archived_query, None).await.unwrap();
    assert_eq!(archived_total, 0, "Querying status=archived must return 0 records");
    assert!(archived_items.is_empty());

    // 3. Querying permitted status 'submission_closed' returns the submission_closed opportunity
    let closed_query = OpportunityListQuery {
        status: Some(OpportunityStatus::SubmissionClosed),
        ..Default::default()
    };
    let (closed_items, closed_total) = opportunity_repo::list_public_opportunities(&pool, &closed_query, None).await.unwrap();
    assert!(closed_total >= 1, "Querying status=submission_closed must find the closed record");
    assert!(closed_items.iter().any(|i| i.id == closed.id));

    // 4. Querying permitted status 'active' returns the active opportunity
    let active_query = OpportunityListQuery {
        status: Some(OpportunityStatus::Active),
        ..Default::default()
    };
    let (active_items, active_total) = opportunity_repo::list_public_opportunities(&pool, &active_query, None).await.unwrap();
    assert!(active_total >= 1, "Querying status=active must find the active record");
    assert!(active_items.iter().any(|i| i.id == active.id));
}

#[test]
fn test_ordinary_user_cannot_construct_admin_identity() {
    let regular_user = AuthenticatedUser {
        id: Uuid::new_v4(),
        email: Some("user@hackforge.dev".to_string()),
        role: "authenticated".to_string(),
        is_admin: false,
    };

    let identity = AdminIdentity::from_authenticated_user(&regular_user);
    assert!(identity.is_none(), "Ordinary user must not yield an AdminIdentity proof token");
}
