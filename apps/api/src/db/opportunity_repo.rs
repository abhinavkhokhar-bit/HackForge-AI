//! PostgreSQL repository for opportunities, sources, requirement evidence, and saved bookmarks.

use super::{
    set_admin_transaction_identity, set_anonymous_transaction_identity, set_transaction_identity,
    DbError,
};
use crate::auth::AdminIdentity;
use chrono::{DateTime, Utc};
use domain::opportunity::OpportunitySource;
use domain::{
    CreateEvidenceRequest, CreateOpportunityRequest, CreateSourceRequest, Opportunity,
    OpportunityCategory, OpportunityDetail, OpportunityFormat, OpportunityListQuery,
    OpportunitySort, OpportunityStatus, OpportunitySummary,
    RequirementEvidence, SavedOpportunity, SavedOpportunityItem, SourceType,
    SourceVerificationStatus, UpdateOpportunityRequest,
};
use sqlx::{PgPool, Row};
use std::str::FromStr;
use uuid::Uuid;

/// Retrieves a paginated list of publicly visible opportunities with optional search and filters.
pub async fn list_public_opportunities(
    pool: &PgPool,
    query: &OpportunityListQuery,
    current_user_id: Option<Uuid>,
) -> Result<(Vec<OpportunitySummary>, u64), DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for public opportunity listing");
        DbError::TransactionError
    })?;

    if let Some(uid) = current_user_id {
        set_transaction_identity(&mut tx, uid).await?;
    } else {
        set_anonymous_transaction_identity(&mut tx).await?;
    }

    // Determine pagination bounds
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);
    let offset = ((page - 1) * per_page) as i64;
    let limit = per_page as i64;

    // Determine status filter: default to public statuses
    let permitted_statuses = vec!["published", "active", "submission_closed"];
    if let Some(requested_status) = query.status {
        if !permitted_statuses.contains(&requested_status.as_str()) {
            // Client explicitly requested a non-public status (e.g. draft, cancelled, archived).
            // A client-supplied status filter cannot expand the public whitelist or bypass it.
            // Return 0 records immediately.
            return Ok((Vec::new(), 0));
        }
    }
    let filter_status = query.status.map(|s| s.as_str().to_string());

    let category_str = query.category.map(|c| c.as_str().to_string());
    let format_str = query.format.map(|f| f.as_str().to_string());
    let search_term = query.q.as_ref().map(|q| format!("%{}%", q.trim()));
    let technology_term = query.technology.as_ref().map(|t| t.trim().to_string());
    let location_term = query.location.as_ref().map(|l| format!("%{}%", l.trim()));
    let remote_filter = query.remote;

    // 1. Fetch total count
    let count_row = sqlx::query(
        r#"
        SELECT COUNT(*) as total
        FROM public.opportunities o
        WHERE o.status = ANY($1)
          AND ($2::TEXT IS NULL OR o.status = $2)
          AND ($3::TEXT IS NULL OR o.category = $3)
          AND ($4::TEXT IS NULL OR o.format = $4)
          AND ($5::TEXT IS NULL OR (o.title ILIKE $5 OR o.organization_name ILIKE $5 OR o.short_description ILIKE $5))
          AND ($6::TEXT IS NULL OR $6 = ANY(o.technologies))
          AND ($7::TIMESTAMPTZ IS NULL OR o.submission_deadline_at <= $7)
          AND ($8::TIMESTAMPTZ IS NULL OR o.submission_deadline_at >= $8)
          AND ($9::TEXT IS NULL OR (o.location_city ILIKE $9 OR o.location_country_code ILIKE $9))
          AND (
              $10::BOOLEAN IS NULL 
              OR ($10 = TRUE AND o.format IN ('online', 'hybrid'))
              OR ($10 = FALSE AND o.format = 'in_person')
          )
        "#,
    )
    .bind(&permitted_statuses)
    .bind(&filter_status)
    .bind(&category_str)
    .bind(&format_str)
    .bind(&search_term)
    .bind(&technology_term)
    .bind(query.deadline_before)
    .bind(query.deadline_after)
    .bind(&location_term)
    .bind(remote_filter)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to query opportunity count");
        DbError::QueryError
    })?;

    let total: i64 = count_row.try_get("total").unwrap_or(0);

    // 2. Determine sorting
    let sort = query.sort.unwrap_or_default();
    let order_clause = match sort {
        OpportunitySort::DeadlineAsc => "o.submission_deadline_at ASC, o.title ASC",
        OpportunitySort::DeadlineDesc => "o.submission_deadline_at DESC, o.title ASC",
        OpportunitySort::PrizeDesc => "o.total_prize_pool_usd DESC, o.submission_deadline_at ASC",
        OpportunitySort::Newest => "o.published_at DESC NULLS LAST, o.created_at DESC",
        OpportunitySort::Featured => "o.is_featured DESC, o.submission_deadline_at ASC",
    };

    // 3. Fetch paginated records
    let is_saved_expr = if current_user_id.is_some() {
        "EXISTS (SELECT 1 FROM public.saved_opportunities s WHERE s.opportunity_id = o.id AND s.user_id = $9)"
    } else {
        "($9::UUID IS NOT NULL AND FALSE)"
    };
    let select_sql = format!(
        r#"
        SELECT 
            o.id, o.slug, o.title, o.organization_name, o.short_description,
            o.format, o.category, o.website_url, o.application_url,
            o.location_city, o.location_country_code, o.total_prize_pool_usd::float8 as total_prize_pool_usd,
            o.submission_deadline_at, o.is_featured, o.status,
            o.verified_at, o.confidence_score::float8 as confidence_score,
            o.technologies,
            {is_saved_expr} as is_saved
        FROM public.opportunities o
        WHERE o.status = ANY($1)
          AND ($2::TEXT IS NULL OR o.status = $2)
          AND ($3::TEXT IS NULL OR o.category = $3)
          AND ($4::TEXT IS NULL OR o.format = $4)
          AND ($5::TEXT IS NULL OR (o.title ILIKE $5 OR o.organization_name ILIKE $5 OR o.short_description ILIKE $5))
          AND ($6::TEXT IS NULL OR $6 = ANY(o.technologies))
          AND ($7::TIMESTAMPTZ IS NULL OR o.submission_deadline_at <= $7)
          AND ($8::TIMESTAMPTZ IS NULL OR o.submission_deadline_at >= $8)
          AND ($10::TEXT IS NULL OR (o.location_city ILIKE $10 OR o.location_country_code ILIKE $10))
          AND (
              $11::BOOLEAN IS NULL 
              OR ($11 = TRUE AND o.format IN ('online', 'hybrid'))
              OR ($11 = FALSE AND o.format = 'in_person')
          )
        ORDER BY {order_clause}
        LIMIT $12 OFFSET $13
        "#
    );

    let rows = sqlx::query(&select_sql)
        .bind(&permitted_statuses)
        .bind(&filter_status)
        .bind(&category_str)
        .bind(&format_str)
        .bind(&search_term)
        .bind(&technology_term)
        .bind(query.deadline_before)
        .bind(query.deadline_after)
        .bind(current_user_id)
        .bind(&location_term)
        .bind(remote_filter)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to execute opportunity list query");
            DbError::QueryError
        })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit transaction for opportunity listing");
        DbError::TransactionError
    })?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let format_raw: String = row.try_get("format").unwrap_or_default();
        let category_raw: String = row.try_get("category").unwrap_or_default();
        let status_raw: String = row.try_get("status").unwrap_or_default();

        items.push(OpportunitySummary {
            id: row.try_get("id").map_err(|_| DbError::QueryError)?,
            slug: row.try_get("slug").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            organization_name: row.try_get("organization_name").unwrap_or_default(),
            short_description: row.try_get("short_description").unwrap_or_default(),
            format: OpportunityFormat::from_str(&format_raw).unwrap_or(OpportunityFormat::Online),
            category: OpportunityCategory::from_str(&category_raw)
                .unwrap_or(OpportunityCategory::Hackathon),
            website_url: row.try_get("website_url").ok(),
            application_url: row.try_get("application_url").ok(),
            location_city: row.try_get("location_city").ok(),
            location_country_code: row.try_get("location_country_code").ok(),
            total_prize_pool_usd: row.try_get("total_prize_pool_usd").unwrap_or(0.0),
            submission_deadline_at: row.try_get("submission_deadline_at").map_err(|_| DbError::QueryError)?,
            is_featured: row.try_get("is_featured").unwrap_or(false),
            status: OpportunityStatus::from_str(&status_raw).unwrap_or(OpportunityStatus::Active),
            verified_at: row.try_get("verified_at").ok(),
            confidence_score: row.try_get("confidence_score").unwrap_or(1.0),
            technologies: row.try_get("technologies").unwrap_or_default(),
            is_saved: row.try_get("is_saved").unwrap_or(false),
        });
    }

    Ok((items, total as u64))
}

/// Retrieves complete opportunity detail including sources and evidence.
pub async fn get_opportunity_by_id_or_slug(
    pool: &PgPool,
    id_or_slug: &str,
    current_user_id: Option<Uuid>,
    admin: Option<&AdminIdentity>,
) -> Result<Option<OpportunityDetail>, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for opportunity detail");
        DbError::TransactionError
    })?;

    let is_admin = admin.is_some();
    if let Some(admin_ident) = admin {
        set_admin_transaction_identity(&mut tx, admin_ident).await?;
    } else {
        if let Some(uid) = current_user_id {
        set_transaction_identity(&mut tx, uid).await?;
    } else {
        set_anonymous_transaction_identity(&mut tx).await?;
    }
    }

    let parsed_uuid = Uuid::parse_str(id_or_slug).ok();

    let is_saved_detail_expr = if current_user_id.is_some() {
        "EXISTS (SELECT 1 FROM public.saved_opportunities s WHERE s.opportunity_id = o.id AND s.user_id = $3)"
    } else {
        "($3::UUID IS NOT NULL AND FALSE)"
    };
    let detail_sql = format!(
        r#"
        SELECT 
            o.id, o.slug, o.title, o.organization_name, o.short_description, o.full_description,
            o.format, o.category, o.website_url, o.application_url,
            o.location_city, o.location_country_code, o.total_prize_pool_usd::float8 as total_prize_pool_usd,
            o.registration_start_at, o.submission_deadline_at, o.event_start_at, o.event_end_at,
            o.is_featured, o.status, o.verified_at, o.verified_by,
            o.confidence_score::float8 as confidence_score, o.technologies, o.timezone,
            o.published_at, o.created_at, o.updated_at,
            {is_saved_detail_expr} as is_saved
        FROM public.opportunities o
        WHERE (o.id = $1 OR o.slug = $2)
          AND ($4::BOOLEAN = TRUE OR o.status IN ('published', 'active', 'submission_closed'))
        "#
    );

    // Query parent opportunity
    let row_opt = sqlx::query(&detail_sql)
    .bind(parsed_uuid)
    .bind(id_or_slug)
    .bind(current_user_id)
    .bind(is_admin)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to query opportunity detail");
        DbError::QueryError
    })?;

    let row = match row_opt {
        Some(r) => r,
        None => return Ok(None),
    };

    let opp_id: Uuid = row.try_get("id").map_err(|_| DbError::QueryError)?;
    let format_raw: String = row.try_get("format").unwrap_or_default();
    let category_raw: String = row.try_get("category").unwrap_or_default();
    let status_raw: String = row.try_get("status").unwrap_or_default();
    let is_saved: bool = row.try_get("is_saved").unwrap_or(false);

    let opportunity = Opportunity {
        id: opp_id,
        slug: row.try_get("slug").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        organization_name: row.try_get("organization_name").unwrap_or_default(),
        short_description: row.try_get("short_description").unwrap_or_default(),
        full_description: row.try_get("full_description").unwrap_or_default(),
        format: OpportunityFormat::from_str(&format_raw).unwrap_or(OpportunityFormat::Online),
        category: OpportunityCategory::from_str(&category_raw)
            .unwrap_or(OpportunityCategory::Hackathon),
        website_url: row.try_get("website_url").ok(),
        application_url: row.try_get("application_url").ok(),
        location_city: row.try_get("location_city").ok(),
        location_country_code: row.try_get("location_country_code").ok(),
        total_prize_pool_usd: row.try_get("total_prize_pool_usd").unwrap_or(0.0),
        registration_start_at: row.try_get("registration_start_at").map_err(|_| DbError::QueryError)?,
        submission_deadline_at: row.try_get("submission_deadline_at").map_err(|_| DbError::QueryError)?,
        event_start_at: row.try_get("event_start_at").map_err(|_| DbError::QueryError)?,
        event_end_at: row.try_get("event_end_at").map_err(|_| DbError::QueryError)?,
        is_featured: row.try_get("is_featured").unwrap_or(false),
        status: OpportunityStatus::from_str(&status_raw).unwrap_or(OpportunityStatus::Active),
        verified_at: row.try_get("verified_at").ok(),
        verified_by: row.try_get("verified_by").ok(),
        confidence_score: row.try_get("confidence_score").unwrap_or(1.0),
        technologies: row.try_get("technologies").unwrap_or_default(),
        timezone: row.try_get("timezone").unwrap_or_else(|_| "UTC".to_string()),
        published_at: row.try_get("published_at").ok(),
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    };

    // Query public sources
    let source_rows = sqlx::query(
        r#"
        SELECT id, opportunity_id, source_type, canonical_url, source_title,
               source_publisher, retrieved_at, verification_status, notes, created_at
        FROM public.opportunity_sources
        WHERE opportunity_id = $1
        ORDER BY retrieved_at DESC
        "#,
    )
    .bind(opp_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to query opportunity sources");
        DbError::QueryError
    })?;

    let mut sources = Vec::with_capacity(source_rows.len());
    for s_row in source_rows {
        let st_raw: String = s_row.try_get("source_type").unwrap_or_default();
        let vs_raw: String = s_row.try_get("verification_status").unwrap_or_default();
        sources.push(OpportunitySource {
            id: s_row.try_get("id").map_err(|_| DbError::QueryError)?,
            opportunity_id: s_row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
            source_type: SourceType::from_str(&st_raw).unwrap_or(SourceType::Other),
            canonical_url: s_row.try_get("canonical_url").unwrap_or_default(),
            source_title: s_row.try_get("source_title").unwrap_or_default(),
            source_publisher: s_row.try_get("source_publisher").ok(),
            retrieved_at: s_row.try_get("retrieved_at").map_err(|_| DbError::QueryError)?,
            verification_status: SourceVerificationStatus::from_str(&vs_raw)
                .unwrap_or(SourceVerificationStatus::Verified),
            notes: s_row.try_get("notes").ok(),
            created_at: s_row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        });
    }

    // Query public requirement evidence
    let evidence_rows = sqlx::query(
        r#"
        SELECT e.id, e.eligibility_rule_id, e.source_id, e.opportunity_id,
               e.verbatim_text, e.section_reference, e.confidence_level,
               e.verified_at, e.created_at
        FROM public.requirement_evidence e
        WHERE e.opportunity_id = $1
           OR EXISTS (
               SELECT 1 FROM public.eligibility_rules r
               WHERE r.id = e.eligibility_rule_id AND r.opportunity_id = $1
           )
        ORDER BY e.created_at ASC
        "#,
    )
    .bind(opp_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to query requirement evidence");
        DbError::QueryError
    })?;

    let mut evidence = Vec::with_capacity(evidence_rows.len());
    for e_row in evidence_rows {
        evidence.push(RequirementEvidence {
            id: e_row.try_get("id").map_err(|_| DbError::QueryError)?,
            eligibility_rule_id: e_row.try_get("eligibility_rule_id").ok(),
            source_id: e_row.try_get("source_id").map_err(|_| DbError::QueryError)?,
            opportunity_id: e_row.try_get("opportunity_id").ok(),
            verbatim_text: e_row.try_get("verbatim_text").unwrap_or_default(),
            section_reference: e_row.try_get("section_reference").ok(),
            confidence_level: e_row.try_get("confidence_level").unwrap_or_else(|_| "high".to_string()),
            verified_at: e_row.try_get("verified_at").map_err(|_| DbError::QueryError)?,
            created_at: e_row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        });
    }

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit transaction for opportunity detail");
        DbError::TransactionError
    })?;

    Ok(Some(OpportunityDetail {
        opportunity,
        sources,
        evidence,
        is_saved,
    }))
}

/// Saves an opportunity to the user's workspace.
pub async fn save_opportunity(
    pool: &PgPool,
    user_id: Uuid,
    opportunity_id: Uuid,
    notes: Option<String>,
    priority: Option<String>,
) -> Result<SavedOpportunity, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to begin transaction for save_opportunity");
        DbError::TransactionError
    })?;

    set_transaction_identity(&mut tx, user_id).await?;

    // Verify opportunity exists and is publicly accessible
    let exists = sqlx::query(
        r#"
        SELECT 1 FROM public.opportunities 
        WHERE id = $1 AND status IN ('published', 'active', 'submission_closed')
        "#,
    )
    .bind(opportunity_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to verify opportunity before saving");
        DbError::QueryError
    })?;

    if exists.is_none() {
        return Err(DbError::QueryError);
    }

    let p = priority.unwrap_or_else(|| "medium".to_string());

    let row = sqlx::query(
        r#"
        INSERT INTO public.saved_opportunities (id, user_id, opportunity_id, notes, priority, created_at)
        VALUES (gen_random_uuid(), $1, $2, $3, $4, NOW())
        ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
            notes = COALESCE(EXCLUDED.notes, public.saved_opportunities.notes),
            priority = EXCLUDED.priority
        RETURNING id, user_id, opportunity_id, notes, priority, created_at
        "#,
    )
    .bind(user_id)
    .bind(opportunity_id)
    .bind(notes)
    .bind(p)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to insert or update saved_opportunity");
        DbError::QueryError
    })?;

    let saved = SavedOpportunity {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
        opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
        notes: row.try_get("notes").ok(),
        priority: row.try_get("priority").unwrap_or_else(|_| "medium".to_string()),
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
    };

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit save_opportunity transaction");
        DbError::TransactionError
    })?;

    Ok(saved)
}

/// Removes a saved opportunity bookmark for the authenticated user.
pub async fn remove_saved_opportunity(
    pool: &PgPool,
    user_id: Uuid,
    opportunity_id: Uuid,
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to begin transaction for remove_saved_opportunity");
        DbError::TransactionError
    })?;

    set_transaction_identity(&mut tx, user_id).await?;

    let res = sqlx::query(
        r#"
        DELETE FROM public.saved_opportunities
        WHERE user_id = $1 AND opportunity_id = $2
        "#,
    )
    .bind(user_id)
    .bind(opportunity_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to execute delete saved opportunity");
        DbError::QueryError
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit remove_saved_opportunity transaction");
        DbError::TransactionError
    })?;

    Ok(res.rows_affected() > 0)
}

/// Lists all saved opportunities for the authenticated user with joined details.
pub async fn list_saved_opportunities(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<SavedOpportunityItem>, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to begin transaction for list_saved_opportunities");
        DbError::TransactionError
    })?;

    set_transaction_identity(&mut tx, user_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT 
            s.id, s.opportunity_id, s.notes, s.priority, s.created_at,
            o.slug, o.title, o.organization_name, o.short_description,
            o.format, o.category, o.website_url, o.application_url,
            o.location_city, o.location_country_code, o.total_prize_pool_usd::float8 as total_prize_pool_usd,
            o.submission_deadline_at, o.is_featured, o.status,
            o.verified_at, o.confidence_score::float8 as confidence_score,
            o.technologies
        FROM public.saved_opportunities s
        JOIN public.opportunities o ON o.id = s.opportunity_id
        WHERE s.user_id = $1
        ORDER BY s.created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch user saved opportunities");
        DbError::QueryError
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit list_saved_opportunities transaction");
        DbError::TransactionError
    })?;

    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let format_raw: String = row.try_get("format").unwrap_or_default();
        let category_raw: String = row.try_get("category").unwrap_or_default();
        let status_raw: String = row.try_get("status").unwrap_or_default();

        let opp_id: Uuid = row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?;

        let opp = OpportunitySummary {
            id: opp_id,
            slug: row.try_get("slug").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            organization_name: row.try_get("organization_name").unwrap_or_default(),
            short_description: row.try_get("short_description").unwrap_or_default(),
            format: OpportunityFormat::from_str(&format_raw).unwrap_or(OpportunityFormat::Online),
            category: OpportunityCategory::from_str(&category_raw)
                .unwrap_or(OpportunityCategory::Hackathon),
            website_url: row.try_get("website_url").ok(),
            application_url: row.try_get("application_url").ok(),
            location_city: row.try_get("location_city").ok(),
            location_country_code: row.try_get("location_country_code").ok(),
            total_prize_pool_usd: row.try_get("total_prize_pool_usd").unwrap_or(0.0),
            submission_deadline_at: row.try_get("submission_deadline_at").map_err(|_| DbError::QueryError)?,
            is_featured: row.try_get("is_featured").unwrap_or(false),
            status: OpportunityStatus::from_str(&status_raw).unwrap_or(OpportunityStatus::Active),
            verified_at: row.try_get("verified_at").ok(),
            confidence_score: row.try_get("confidence_score").unwrap_or(1.0),
            technologies: row.try_get("technologies").unwrap_or_default(),
            is_saved: true,
        };

        items.push(SavedOpportunityItem {
            id: row.try_get("id").map_err(|_| DbError::QueryError)?,
            opportunity_id: opp_id,
            notes: row.try_get("notes").ok(),
            priority: row.try_get("priority").unwrap_or_else(|_| "medium".to_string()),
            created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
            opportunity: opp,
        });
    }

    Ok(items)
}

/// Administrative operation to create a new opportunity record.
pub async fn admin_create_opportunity(
    pool: &PgPool,
    admin: &AdminIdentity,
    req: &CreateOpportunityRequest,
    curator_name: &str,
) -> Result<Opportunity, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for admin_create_opportunity");
        DbError::TransactionError
    })?;

    set_admin_transaction_identity(&mut tx, admin).await?;

    let id = Uuid::new_v4();
    let slug = req.generate_slug();
    let status = req.status.unwrap_or(OpportunityStatus::Draft);
    let prize = req.total_prize_pool_usd.unwrap_or(0.0);
    let is_featured = req.is_featured.unwrap_or(false);
    let tags = req.technologies.clone().unwrap_or_default();
    let tz = req.timezone.clone().unwrap_or_else(|| "UTC".to_string());
    let now = Utc::now();
    let published_at = if status.is_publicly_visible() { Some(now) } else { None };

    let row = sqlx::query(
        r#"
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, website_url, application_url, location_city, location_country_code,
            total_prize_pool_usd, registration_start_at, submission_deadline_at, event_start_at, event_end_at,
            is_featured, status, verified_at, verified_by, confidence_score, technologies, timezone,
            published_at, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19,
            $20, $21, 1.00, $22, $23, $24, $25, $26
        )
        RETURNING 
            id, slug, title, organization_name, short_description, full_description,
            format, category, website_url, application_url, location_city, location_country_code,
            total_prize_pool_usd::float8 as total_prize_pool_usd,
            registration_start_at, submission_deadline_at, event_start_at, event_end_at,
            is_featured, status, verified_at, verified_by, confidence_score::float8 as confidence_score,
            technologies, timezone, published_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(&slug)
    .bind(&req.title)
    .bind(&req.organization_name)
    .bind(&req.short_description)
    .bind(&req.full_description)
    .bind(req.format.as_str())
    .bind(req.category.as_str())
    .bind(&req.website_url)
    .bind(&req.application_url)
    .bind(&req.location_city)
    .bind(&req.location_country_code)
    .bind(prize)
    .bind(req.registration_start_at)
    .bind(req.submission_deadline_at)
    .bind(req.event_start_at)
    .bind(req.event_end_at)
    .bind(is_featured)
    .bind(status.as_str())
    .bind(now)
    .bind(curator_name)
    .bind(&tags)
    .bind(&tz)
    .bind(published_at)
    .bind(now)
    .bind(now)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to create opportunity in database");
        DbError::QueryError
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit admin_create_opportunity transaction");
        DbError::TransactionError
    })?;

    let format_raw: String = row.try_get("format").unwrap_or_default();
    let category_raw: String = row.try_get("category").unwrap_or_default();
    let status_raw: String = row.try_get("status").unwrap_or_default();

    Ok(Opportunity {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        slug: row.try_get("slug").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        organization_name: row.try_get("organization_name").unwrap_or_default(),
        short_description: row.try_get("short_description").unwrap_or_default(),
        full_description: row.try_get("full_description").unwrap_or_default(),
        format: OpportunityFormat::from_str(&format_raw).unwrap_or(OpportunityFormat::Online),
        category: OpportunityCategory::from_str(&category_raw)
            .unwrap_or(OpportunityCategory::Hackathon),
        website_url: row.try_get("website_url").ok(),
        application_url: row.try_get("application_url").ok(),
        location_city: row.try_get("location_city").ok(),
        location_country_code: row.try_get("location_country_code").ok(),
        total_prize_pool_usd: row.try_get("total_prize_pool_usd").unwrap_or(0.0),
        registration_start_at: row.try_get("registration_start_at").map_err(|_| DbError::QueryError)?,
        submission_deadline_at: row.try_get("submission_deadline_at").map_err(|_| DbError::QueryError)?,
        event_start_at: row.try_get("event_start_at").map_err(|_| DbError::QueryError)?,
        event_end_at: row.try_get("event_end_at").map_err(|_| DbError::QueryError)?,
        is_featured: row.try_get("is_featured").unwrap_or(false),
        status: OpportunityStatus::from_str(&status_raw).unwrap_or(OpportunityStatus::Draft),
        verified_at: row.try_get("verified_at").ok(),
        verified_by: row.try_get("verified_by").ok(),
        confidence_score: row.try_get("confidence_score").unwrap_or(1.0),
        technologies: row.try_get("technologies").unwrap_or_default(),
        timezone: row.try_get("timezone").unwrap_or_else(|_| "UTC".to_string()),
        published_at: row.try_get("published_at").ok(),
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    })
}

/// Administrative operation to update status (publish or archive).
pub async fn admin_set_status(
    pool: &PgPool,
    admin: &AdminIdentity,
    id: Uuid,
    status: OpportunityStatus,
) -> Result<Option<Opportunity>, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for admin_set_status");
        DbError::TransactionError
    })?;

    set_admin_transaction_identity(&mut tx, admin).await?;

    let now = Utc::now();
    let is_pub = status.is_publicly_visible();

    let row = sqlx::query(
        r#"
        UPDATE public.opportunities
        SET status = $2,
            published_at = CASE 
                WHEN $3::BOOLEAN = TRUE AND published_at IS NULL THEN $4 
                ELSE published_at 
            END,
            updated_at = $4
        WHERE id = $1
        RETURNING 
            id, slug, title, organization_name, short_description, full_description,
            format, category, website_url, application_url, location_city, location_country_code,
            total_prize_pool_usd::float8 as total_prize_pool_usd,
            registration_start_at, submission_deadline_at, event_start_at, event_end_at,
            is_featured, status, verified_at, verified_by, confidence_score::float8 as confidence_score,
            technologies, timezone, published_at, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status.as_str())
    .bind(is_pub)
    .bind(now)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to update opportunity status");
        DbError::QueryError
    })?;

    let row = match row {
        Some(r) => r,
        None => return Ok(None),
    };

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit admin_set_status transaction");
        DbError::TransactionError
    })?;

    let format_raw: String = row.try_get("format").unwrap_or_default();
    let category_raw: String = row.try_get("category").unwrap_or_default();
    let status_raw: String = row.try_get("status").unwrap_or_default();

    Ok(Some(Opportunity {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        slug: row.try_get("slug").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        organization_name: row.try_get("organization_name").unwrap_or_default(),
        short_description: row.try_get("short_description").unwrap_or_default(),
        full_description: row.try_get("full_description").unwrap_or_default(),
        format: OpportunityFormat::from_str(&format_raw).unwrap_or(OpportunityFormat::Online),
        category: OpportunityCategory::from_str(&category_raw)
            .unwrap_or(OpportunityCategory::Hackathon),
        website_url: row.try_get("website_url").ok(),
        application_url: row.try_get("application_url").ok(),
        location_city: row.try_get("location_city").ok(),
        location_country_code: row.try_get("location_country_code").ok(),
        total_prize_pool_usd: row.try_get("total_prize_pool_usd").unwrap_or(0.0),
        registration_start_at: row.try_get("registration_start_at").map_err(|_| DbError::QueryError)?,
        submission_deadline_at: row.try_get("submission_deadline_at").map_err(|_| DbError::QueryError)?,
        event_start_at: row.try_get("event_start_at").map_err(|_| DbError::QueryError)?,
        event_end_at: row.try_get("event_end_at").map_err(|_| DbError::QueryError)?,
        is_featured: row.try_get("is_featured").unwrap_or(false),
        status: OpportunityStatus::from_str(&status_raw).unwrap_or(OpportunityStatus::Active),
        verified_at: row.try_get("verified_at").ok(),
        verified_by: row.try_get("verified_by").ok(),
        confidence_score: row.try_get("confidence_score").unwrap_or(1.0),
        technologies: row.try_get("technologies").unwrap_or_default(),
        timezone: row.try_get("timezone").unwrap_or_else(|_| "UTC".to_string()),
        published_at: row.try_get("published_at").ok(),
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    }))
}

/// Administrative operation to attach an official source to an opportunity.
pub async fn admin_add_source(
    pool: &PgPool,
    admin: &AdminIdentity,
    opportunity_id: Uuid,
    req: &CreateSourceRequest,
) -> Result<OpportunitySource, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for admin_add_source");
        DbError::TransactionError
    })?;

    set_admin_transaction_identity(&mut tx, admin).await?;

    let id = Uuid::new_v4();
    let v_status = req.verification_status.unwrap_or(SourceVerificationStatus::Verified);
    let now = Utc::now();

    let row = sqlx::query(
        r#"
        INSERT INTO public.opportunity_sources (
            id, opportunity_id, source_type, canonical_url, source_title,
            source_publisher, retrieved_at, verification_status, notes, created_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $7)
        RETURNING id, opportunity_id, source_type, canonical_url, source_title,
                  source_publisher, retrieved_at, verification_status, notes, created_at
        "#,
    )
    .bind(id)
    .bind(opportunity_id)
    .bind(req.source_type.as_str())
    .bind(&req.canonical_url)
    .bind(&req.source_title)
    .bind(&req.source_publisher)
    .bind(now)
    .bind(v_status.as_str())
    .bind(&req.notes)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to insert opportunity source");
        DbError::QueryError
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit admin_add_source transaction");
        DbError::TransactionError
    })?;

    let st_raw: String = row.try_get("source_type").unwrap_or_default();
    let vs_raw: String = row.try_get("verification_status").unwrap_or_default();

    Ok(OpportunitySource {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
        source_type: SourceType::from_str(&st_raw).unwrap_or(SourceType::Other),
        canonical_url: row.try_get("canonical_url").unwrap_or_default(),
        source_title: row.try_get("source_title").unwrap_or_default(),
        source_publisher: row.try_get("source_publisher").ok(),
        retrieved_at: row.try_get("retrieved_at").map_err(|_| DbError::QueryError)?,
        verification_status: SourceVerificationStatus::from_str(&vs_raw)
            .unwrap_or(SourceVerificationStatus::Verified),
        notes: row.try_get("notes").ok(),
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
    })
}

/// Administrative operation to attach requirement evidence.
pub async fn admin_add_evidence(
    pool: &PgPool,
    admin: &AdminIdentity,
    opportunity_id: Uuid,
    req: &CreateEvidenceRequest,
) -> Result<RequirementEvidence, DbError> {
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start transaction for admin_add_evidence");
        DbError::TransactionError
    })?;

    set_admin_transaction_identity(&mut tx, admin).await?;

    let id = Uuid::new_v4();
    let conf = req.confidence_level.clone().unwrap_or_else(|| "high".to_string());
    let now = Utc::now();

    let row = sqlx::query(
        r#"
        INSERT INTO public.requirement_evidence (
            id, eligibility_rule_id, source_id, opportunity_id,
            verbatim_text, section_reference, confidence_level, verified_at, created_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)
        RETURNING id, eligibility_rule_id, source_id, opportunity_id,
                  verbatim_text, section_reference, confidence_level, verified_at, created_at
        "#,
    )
    .bind(id)
    .bind(req.eligibility_rule_id)
    .bind(req.source_id)
    .bind(opportunity_id)
    .bind(&req.verbatim_text)
    .bind(&req.section_reference)
    .bind(conf)
    .bind(now)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to insert requirement evidence");
        DbError::QueryError
    })?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit admin_add_evidence transaction");
        DbError::TransactionError
    })?;

    Ok(RequirementEvidence {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        eligibility_rule_id: row.try_get("eligibility_rule_id").ok(),
        source_id: row.try_get("source_id").map_err(|_| DbError::QueryError)?,
        opportunity_id: row.try_get("opportunity_id").ok(),
        verbatim_text: row.try_get("verbatim_text").unwrap_or_default(),
        section_reference: row.try_get("section_reference").ok(),
        confidence_level: row.try_get("confidence_level").unwrap_or_else(|_| "high".to_string()),
        verified_at: row.try_get("verified_at").map_err(|_| DbError::QueryError)?,
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
    })
}
