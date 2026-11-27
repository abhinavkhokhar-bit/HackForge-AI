//! Opportunity intelligence domain models, invariants, and validation rules.

use crate::DomainError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// Controlled opportunity category taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityCategory {
    Hackathon,
    Competition,
    Fellowship,
    Grant,
    DeveloperProgram,
    Internship,
    Other,
}

impl OpportunityCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hackathon => "hackathon",
            Self::Competition => "competition",
            Self::Fellowship => "fellowship",
            Self::Grant => "grant",
            Self::DeveloperProgram => "developer_program",
            Self::Internship => "internship",
            Self::Other => "other",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Hackathon => "Hackathon",
            Self::Competition => "Competition",
            Self::Fellowship => "Fellowship",
            Self::Grant => "Grant",
            Self::DeveloperProgram => "Developer Program",
            Self::Internship => "Internship",
            Self::Other => "Other",
        }
    }
}

impl fmt::Display for OpportunityCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for OpportunityCategory {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "hackathon" => Ok(Self::Hackathon),
            "competition" => Ok(Self::Competition),
            "fellowship" => Ok(Self::Fellowship),
            "grant" => Ok(Self::Grant),
            "developer_program" | "developer-program" | "developer program" => {
                Ok(Self::DeveloperProgram)
            }
            "internship" => Ok(Self::Internship),
            "other" => Ok(Self::Other),
            unknown => Err(DomainError::Validation(format!(
                "Invalid opportunity category: '{unknown}'"
            ))),
        }
    }
}

/// Lifecycle status for opportunities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityStatus {
    Draft,
    Published,
    Active,
    SubmissionClosed,
    Archived,
    Cancelled,
}

impl OpportunityStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
            Self::Active => "active",
            Self::SubmissionClosed => "submission_closed",
            Self::Archived => "archived",
            Self::Cancelled => "cancelled",
        }
    }

    /// Whether this status is accessible to anonymous public catalog consumers.
    pub fn is_publicly_visible(&self) -> bool {
        matches!(self, Self::Published | Self::Active | Self::SubmissionClosed)
    }
}

impl fmt::Display for OpportunityStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for OpportunityStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "draft" => Ok(Self::Draft),
            "published" => Ok(Self::Published),
            "active" => Ok(Self::Active),
            "submission_closed" | "submission-closed" => Ok(Self::SubmissionClosed),
            "archived" => Ok(Self::Archived),
            "cancelled" | "canceled" => Ok(Self::Cancelled),
            unknown => Err(DomainError::Validation(format!(
                "Invalid opportunity status: '{unknown}'"
            ))),
        }
    }
}

/// Participation format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityFormat {
    Online,
    InPerson,
    Hybrid,
}

impl OpportunityFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::InPerson => "in_person",
            Self::Hybrid => "hybrid",
        }
    }
}

impl fmt::Display for OpportunityFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for OpportunityFormat {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "online" => Ok(Self::Online),
            "in_person" | "in-person" => Ok(Self::InPerson),
            "hybrid" => Ok(Self::Hybrid),
            unknown => Err(DomainError::Validation(format!(
                "Invalid opportunity format: '{unknown}'"
            ))),
        }
    }
}

/// Official source classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    OfficialRules,
    PortalPage,
    Tos,
    SponsorGuide,
    Announcement,
    OfficialAnnouncement,
    Other,
}

impl SourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OfficialRules => "official_rules",
            Self::PortalPage => "portal_page",
            Self::Tos => "tos",
            Self::SponsorGuide => "sponsor_guide",
            Self::Announcement => "announcement",
            Self::OfficialAnnouncement => "official_announcement",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for SourceType {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "official_rules" | "official-rules" => Ok(Self::OfficialRules),
            "portal_page" | "portal-page" => Ok(Self::PortalPage),
            "tos" => Ok(Self::Tos),
            "sponsor_guide" | "sponsor-guide" => Ok(Self::SponsorGuide),
            "announcement" => Ok(Self::Announcement),
            "official_announcement" | "official-announcement" => Ok(Self::OfficialAnnouncement),
            "other" => Ok(Self::Other),
            unknown => Err(DomainError::Validation(format!(
                "Invalid source type: '{unknown}'"
            ))),
        }
    }
}

/// Evidence and source verification status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceVerificationStatus {
    Verified,
    Unconfirmed,
    Outdated,
    Rejected,
}

impl SourceVerificationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Unconfirmed => "unconfirmed",
            Self::Outdated => "outdated",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for SourceVerificationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for SourceVerificationStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "verified" => Ok(Self::Verified),
            "unconfirmed" => Ok(Self::Unconfirmed),
            "outdated" => Ok(Self::Outdated),
            "rejected" => Ok(Self::Rejected),
            unknown => Err(DomainError::Validation(format!(
                "Invalid verification status: '{unknown}'"
            ))),
        }
    }
}

/// Controlled sorting options for discovery listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunitySort {
    DeadlineAsc,
    DeadlineDesc,
    PrizeDesc,
    Newest,
    Featured,
}

impl Default for OpportunitySort {
    fn default() -> Self {
        Self::DeadlineAsc
    }
}

impl FromStr for OpportunitySort {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "deadline_asc" | "deadline" => Ok(Self::DeadlineAsc),
            "deadline_desc" => Ok(Self::DeadlineDesc),
            "prize_desc" | "prize" => Ok(Self::PrizeDesc),
            "newest" | "created_at" => Ok(Self::Newest),
            "featured" => Ok(Self::Featured),
            unknown => Err(DomainError::Validation(format!(
                "Invalid sort option: '{unknown}'. Supported: deadline_asc, deadline_desc, prize_desc, newest, featured."
            ))),
        }
    }
}

/// Full opportunity entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub organization_name: String,
    pub short_description: String,
    pub full_description: String,
    pub format: OpportunityFormat,
    pub category: OpportunityCategory,
    pub website_url: Option<String>,
    pub application_url: Option<String>,
    pub location_city: Option<String>,
    pub location_country_code: Option<String>,
    pub total_prize_pool_usd: f64,
    pub registration_start_at: DateTime<Utc>,
    pub submission_deadline_at: DateTime<Utc>,
    pub event_start_at: DateTime<Utc>,
    pub event_end_at: DateTime<Utc>,
    pub is_featured: bool,
    pub status: OpportunityStatus,
    pub verified_at: Option<DateTime<Utc>>,
    pub verified_by: Option<String>,
    pub confidence_score: f64,
    pub technologies: Vec<String>,
    pub timezone: String,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Compact opportunity summary card for public search and discovery.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunitySummary {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub organization_name: String,
    pub short_description: String,
    pub format: OpportunityFormat,
    pub category: OpportunityCategory,
    pub website_url: Option<String>,
    pub application_url: Option<String>,
    pub location_city: Option<String>,
    pub location_country_code: Option<String>,
    pub total_prize_pool_usd: f64,
    pub submission_deadline_at: DateTime<Utc>,
    pub is_featured: bool,
    pub status: OpportunityStatus,
    pub verified_at: Option<DateTime<Utc>>,
    pub confidence_score: f64,
    pub technologies: Vec<String>,
    #[serde(default)]
    pub is_saved: bool,
}

/// Official source record documenting claims.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpportunitySource {
    pub id: Uuid,
    pub opportunity_id: Uuid,
    pub source_type: SourceType,
    pub canonical_url: String,
    pub source_title: String,
    pub source_publisher: Option<String>,
    pub retrieved_at: DateTime<Utc>,
    pub verification_status: SourceVerificationStatus,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Atomic requirement evidence excerpt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementEvidence {
    pub id: Uuid,
    pub eligibility_rule_id: Option<Uuid>,
    pub source_id: Uuid,
    pub opportunity_id: Option<Uuid>,
    pub verbatim_text: String,
    pub section_reference: Option<String>,
    pub confidence_level: String,
    pub verified_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Detailed opportunity view with all verified evidence and sources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunityDetail {
    #[serde(flatten)]
    pub opportunity: Opportunity,
    pub sources: Vec<OpportunitySource>,
    pub evidence: Vec<RequirementEvidence>,
    #[serde(default)]
    pub is_saved: bool,
}

/// User saved opportunity bookmark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedOpportunity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub notes: Option<String>,
    pub priority: String,
    pub created_at: DateTime<Utc>,
}

/// Saved opportunity with joined opportunity summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedOpportunityItem {
    pub id: Uuid,
    pub opportunity_id: Uuid,
    pub notes: Option<String>,
    pub priority: String,
    pub created_at: DateTime<Utc>,
    pub opportunity: OpportunitySummary,
}

/// Query parameters for listing opportunities.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpportunityListQuery {
    pub q: Option<String>,
    pub category: Option<OpportunityCategory>,
    pub format: Option<OpportunityFormat>,
    pub location: Option<String>,
    pub remote: Option<bool>,
    pub status: Option<OpportunityStatus>,
    pub technology: Option<String>,
    pub deadline_before: Option<DateTime<Utc>>,
    pub deadline_after: Option<DateTime<Utc>>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub sort: Option<OpportunitySort>,
}

/// Validated URL string enforcing HTTP or HTTPS schemes.
pub fn validate_http_url(field_name: &str, url_str: &str) -> Result<String, DomainError> {
    let trimmed = url_str.trim();
    if trimmed.is_empty() {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' must not be empty"
        )));
    }
    if trimmed.len() > 2048 {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' exceeds maximum length of 2048 characters"
        )));
    }
    // Check for control characters or whitespace
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' contains invalid characters or whitespace"
        )));
    }
    // Whitelist only HTTP and HTTPS schemes
    let lower = trimmed.to_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' must use an http:// or https:// scheme (received: '{trimmed}')"
        )));
    }
    // Reject dangerous pseudowired protocols
    if lower.contains("javascript:") || lower.contains("data:") || lower.contains("file:") {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' contains disallowed protocol prefix"
        )));
    }
    Ok(trimmed.to_string())
}

/// Validates technology tag list.
pub fn validate_technologies(tags: &[String]) -> Result<Vec<String>, DomainError> {
    if tags.len() > 30 {
        return Err(DomainError::Validation(
            "An opportunity cannot exceed 30 technology tags".to_string(),
        ));
    }
    let mut cleaned = Vec::new();
    for tag in tags {
        let t = tag.trim();
        if t.is_empty() {
            continue;
        }
        if t.len() > 50 {
            return Err(DomainError::Validation(format!(
                "Technology tag '{t}' exceeds 50 character limit"
            )));
        }
        if !cleaned.contains(&t.to_string()) {
            cleaned.push(t.to_string());
        }
    }
    Ok(cleaned)
}

/// Request DTO for administrative opportunity creation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOpportunityRequest {
    pub title: String,
    pub organization_name: String,
    pub short_description: String,
    pub full_description: String,
    pub format: OpportunityFormat,
    pub category: OpportunityCategory,
    pub website_url: Option<String>,
    pub application_url: Option<String>,
    pub location_city: Option<String>,
    pub location_country_code: Option<String>,
    pub total_prize_pool_usd: Option<f64>,
    pub registration_start_at: DateTime<Utc>,
    pub submission_deadline_at: DateTime<Utc>,
    pub event_start_at: DateTime<Utc>,
    pub event_end_at: DateTime<Utc>,
    pub is_featured: Option<bool>,
    pub status: Option<OpportunityStatus>,
    pub technologies: Option<Vec<String>>,
    pub timezone: Option<String>,
}

impl CreateOpportunityRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        let title = self.title.trim();
        if title.len() < 3 || title.len() > 200 {
            return Err(DomainError::Validation(
                "Title must be between 3 and 200 characters".to_string(),
            ));
        }

        let org = self.organization_name.trim();
        if org.len() < 2 || org.len() > 100 {
            return Err(DomainError::Validation(
                "Organization name must be between 2 and 100 characters".to_string(),
            ));
        }

        let short_desc = self.short_description.trim();
        if short_desc.len() < 10 || short_desc.len() > 500 {
            return Err(DomainError::Validation(
                "Short description must be between 10 and 500 characters".to_string(),
            ));
        }

        let full_desc = self.full_description.trim();
        if full_desc.len() < 10 || full_desc.len() > 15000 {
            return Err(DomainError::Validation(
                "Full description must be between 10 and 15000 characters".to_string(),
            ));
        }

        if let Some(ref url) = self.website_url {
            validate_http_url("website_url", url)?;
        }
        if let Some(ref url) = self.application_url {
            validate_http_url("application_url", url)?;
        }

        if let Some(prize) = self.total_prize_pool_usd {
            if prize < 0.0 {
                return Err(DomainError::Validation(
                    "Total prize pool cannot be negative".to_string(),
                ));
            }
        }

        // Date consistency
        if self.registration_start_at > self.submission_deadline_at {
            return Err(DomainError::Validation(
                "Registration start date must precede submission deadline".to_string(),
            ));
        }
        if self.submission_deadline_at > self.event_end_at {
            return Err(DomainError::Validation(
                "Submission deadline must not exceed event end date".to_string(),
            ));
        }
        if self.event_start_at > self.event_end_at {
            return Err(DomainError::Validation(
                "Event start date must precede or match event end date".to_string(),
            ));
        }

        if let Some(ref tags) = self.technologies {
            validate_technologies(tags)?;
        }

        Ok(())
    }

    /// Generates a clean URL slug from title.
    pub fn generate_slug(&self) -> String {
        let base: String = self
            .title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let compressed: String = base
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        if compressed.is_empty() {
            format!("opp-{}", Uuid::new_v4().simple())
        } else {
            compressed
        }
    }
}

/// Request DTO for updating an opportunity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateOpportunityRequest {
    pub title: Option<String>,
    pub organization_name: Option<String>,
    pub short_description: Option<String>,
    pub full_description: Option<String>,
    pub format: Option<OpportunityFormat>,
    pub category: Option<OpportunityCategory>,
    pub website_url: Option<Option<String>>,
    pub application_url: Option<Option<String>>,
    pub location_city: Option<Option<String>>,
    pub location_country_code: Option<Option<String>>,
    pub total_prize_pool_usd: Option<f64>,
    pub registration_start_at: Option<DateTime<Utc>>,
    pub submission_deadline_at: Option<DateTime<Utc>>,
    pub event_start_at: Option<DateTime<Utc>>,
    pub event_end_at: Option<DateTime<Utc>>,
    pub is_featured: Option<bool>,
    pub status: Option<OpportunityStatus>,
    pub technologies: Option<Vec<String>>,
    pub timezone: Option<String>,
}

impl UpdateOpportunityRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if let Some(ref title) = self.title {
            let t = title.trim();
            if t.len() < 3 || t.len() > 200 {
                return Err(DomainError::Validation(
                    "Title must be between 3 and 200 characters".to_string(),
                ));
            }
        }
        if let Some(ref org) = self.organization_name {
            let o = org.trim();
            if o.len() < 2 || o.len() > 100 {
                return Err(DomainError::Validation(
                    "Organization name must be between 2 and 100 characters".to_string(),
                ));
            }
        }
        if let Some(Some(ref url)) = self.website_url {
            validate_http_url("website_url", url)?;
        }
        if let Some(Some(ref url)) = self.application_url {
            validate_http_url("application_url", url)?;
        }
        if let Some(prize) = self.total_prize_pool_usd {
            if prize < 0.0 {
                return Err(DomainError::Validation(
                    "Prize pool cannot be negative".to_string(),
                ));
            }
        }
        if let Some(ref tags) = self.technologies {
            validate_technologies(tags)?;
        }
        Ok(())
    }
}

/// Request DTO for saving/bookmarking an opportunity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SaveOpportunityRequest {
    pub opportunity_id: Option<Uuid>,
    pub notes: Option<String>,
    pub priority: Option<String>,
}

impl SaveOpportunityRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if let Some(ref p) = self.priority {
            match p.to_lowercase().as_str() {
                "low" | "medium" | "high" | "critical" => {}
                other => {
                    return Err(DomainError::Validation(format!(
                        "Invalid priority '{other}'. Expected low, medium, high, or critical."
                    )))
                }
            }
        }
        if let Some(ref n) = self.notes {
            if n.len() > 2000 {
                return Err(DomainError::Validation(
                    "Notes cannot exceed 2000 characters".to_string(),
                ));
            }
        }
        Ok(())
    }
}

/// Request DTO for creating an official source record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSourceRequest {
    pub source_type: SourceType,
    pub canonical_url: String,
    pub source_title: String,
    pub source_publisher: Option<String>,
    pub verification_status: Option<SourceVerificationStatus>,
    pub notes: Option<String>,
}

impl CreateSourceRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        validate_http_url("canonical_url", &self.canonical_url)?;
        let title = self.source_title.trim();
        if title.len() < 3 || title.len() > 300 {
            return Err(DomainError::Validation(
                "Source title must be between 3 and 300 characters".to_string(),
            ));
        }
        Ok(())
    }
}

/// Request DTO for adding requirement evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEvidenceRequest {
    pub source_id: Uuid,
    pub eligibility_rule_id: Option<Uuid>,
    pub verbatim_text: String,
    pub section_reference: Option<String>,
    pub confidence_level: Option<String>,
}

impl CreateEvidenceRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        let text = self.verbatim_text.trim();
        if text.len() < 5 || text.len() > 5000 {
            return Err(DomainError::Validation(
                "Verbatim evidence text must be between 5 and 5000 characters".to_string(),
            ));
        }
        if let Some(ref conf) = self.confidence_level {
            match conf.to_lowercase().as_str() {
                "high" | "medium" | "low" | "unconfirmed" => {}
                other => {
                    return Err(DomainError::Validation(format!(
                        "Invalid confidence level '{other}'. Expected high, medium, low, or unconfirmed."
                    )))
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_parsing_and_serialization() {
        assert_eq!(
            OpportunityCategory::from_str("hackathon").unwrap(),
            OpportunityCategory::Hackathon
        );
        assert_eq!(
            OpportunityCategory::from_str("developer-program").unwrap(),
            OpportunityCategory::DeveloperProgram
        );
        assert_eq!(
            OpportunityCategory::from_str("grant").unwrap(),
            OpportunityCategory::Grant
        );
        assert!(OpportunityCategory::from_str("unknown_category").is_err());
    }

    #[test]
    fn test_status_public_visibility() {
        assert!(OpportunityStatus::Published.is_publicly_visible());
        assert!(OpportunityStatus::Active.is_publicly_visible());
        assert!(OpportunityStatus::SubmissionClosed.is_publicly_visible());
        assert!(!OpportunityStatus::Draft.is_publicly_visible());
        assert!(!OpportunityStatus::Archived.is_publicly_visible());
        assert!(!OpportunityStatus::Cancelled.is_publicly_visible());
    }

    #[test]
    fn test_url_validation_rejection_of_schemes() {
        assert!(validate_http_url("website_url", "https://kiroween.dev").is_ok());
        assert!(validate_http_url("website_url", "http://localhost:3000/apply").is_ok());

        assert!(validate_http_url("website_url", "javascript:alert(1)").is_err());
        assert!(validate_http_url("website_url", "data:text/html,<script>").is_err());
        assert!(validate_http_url("website_url", "file:///etc/passwd").is_err());
        assert!(validate_http_url("website_url", "ftp://example.com").is_err());
        assert!(validate_http_url("website_url", "   ").is_err());
    }

    #[test]
    fn test_date_ordering_validation() {
        let now = Utc::now();
        let req = CreateOpportunityRequest {
            title: "Test Hackathon".to_string(),
            organization_name: "Test Org".to_string(),
            short_description: "Short description for test hackathon".to_string(),
            full_description: "Full description containing more than ten chars".to_string(),
            format: OpportunityFormat::Online,
            category: OpportunityCategory::Hackathon,
            website_url: Some("https://example.com".to_string()),
            application_url: None,
            location_city: None,
            location_country_code: None,
            total_prize_pool_usd: Some(1000.0),
            registration_start_at: now + chrono::Duration::days(10),
            submission_deadline_at: now + chrono::Duration::days(5), // Invalid: deadline before start
            event_start_at: now + chrono::Duration::days(1),
            event_end_at: now + chrono::Duration::days(20),
            is_featured: Some(false),
            status: Some(OpportunityStatus::Active),
            technologies: Some(vec!["Rust".to_string()]),
            timezone: Some("UTC".to_string()),
        };

        assert!(req.validate().is_err());
    }

    #[test]
    fn test_slug_generation() {
        let now = Utc::now();
        let req = CreateOpportunityRequest {
            title: "Kiroween 2026: The Frankenstein Challenge!".to_string(),
            organization_name: "Kiro Community".to_string(),
            short_description: "Short description".to_string(),
            full_description: "Full description".to_string(),
            format: OpportunityFormat::Online,
            category: OpportunityCategory::Hackathon,
            website_url: None,
            application_url: None,
            location_city: None,
            location_country_code: None,
            total_prize_pool_usd: None,
            registration_start_at: now,
            submission_deadline_at: now + chrono::Duration::days(5),
            event_start_at: now,
            event_end_at: now + chrono::Duration::days(10),
            is_featured: None,
            status: None,
            technologies: None,
            timezone: None,
        };

        assert_eq!(
            req.generate_slug(),
            "kiroween-2026-the-frankenstein-challenge"
        );
    }
}
