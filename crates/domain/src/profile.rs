//! User profile domain models and server-side validation.

use crate::DomainError;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Educational degree level matching PostgreSQL enum constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DegreeLevel {
    HighScore,
    HighSchool,
    Undergraduate,
    Masters,
    Phd,
    Bootcamp,
    None,
}

impl DegreeLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HighScore | Self::HighSchool => "high_school",
            Self::Undergraduate => "undergraduate",
            Self::Masters => "masters",
            Self::Phd => "phd",
            Self::Bootcamp => "bootcamp",
            Self::None => "none",
        }
    }
}

impl std::str::FromStr for DegreeLevel {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "high_school" => Ok(Self::HighSchool),
            "undergraduate" => Ok(Self::Undergraduate),
            "masters" => Ok(Self::Masters),
            "phd" => Ok(Self::Phd),
            "bootcamp" => Ok(Self::Bootcamp),
            "none" => Ok(Self::None),
            other => Err(DomainError::Validation(format!(
                "Invalid degree_level: '{other}'. Expected high_school, undergraduate, masters, phd, bootcamp, or none."
            ))),
        }
    }
}

/// Professional/technical experience level matching PostgreSQL constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperienceLevel {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

impl ExperienceLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Beginner => "beginner",
            Self::Intermediate => "intermediate",
            Self::Advanced => "advanced",
            Self::Expert => "expert",
        }
    }
}

impl std::str::FromStr for ExperienceLevel {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "beginner" => Ok(Self::Beginner),
            "intermediate" => Ok(Self::Intermediate),
            "advanced" => Ok(Self::Advanced),
            "expert" => Ok(Self::Expert),
            other => Err(DomainError::Validation(format!(
                "Invalid experience_level: '{other}'. Expected beginner, intermediate, advanced, or expert."
            ))),
        }
    }
}

/// Fully populated user profile representing the database entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    pub user_id: Uuid,
    pub full_name: String,
    pub country_code: String,
    pub residence_region: Option<String>,
    pub birth_date: NaiveDate,
    pub is_student: bool,
    pub academic_institution: Option<String>,
    pub graduation_year: Option<i32>,
    pub degree_level: Option<DegreeLevel>,
    pub skills: Vec<String>,
    pub primary_technologies: Vec<String>,
    pub experience_level: ExperienceLevel,
    pub available_hours_per_week: i32,
    pub portfolio_url: Option<String>,
    pub github_handle: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Server-side validated payload for creating or upserting a profile.
/// Strictly rejects unknown or client-injected fields (e.g. `user_id`, `role`, `is_admin`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateProfileRequest {
    pub full_name: String,
    pub country_code: String,
    pub residence_region: Option<String>,
    pub birth_date: NaiveDate,
    pub is_student: bool,
    pub academic_institution: Option<String>,
    pub graduation_year: Option<i32>,
    pub degree_level: Option<DegreeLevel>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub primary_technologies: Vec<String>,
    pub experience_level: ExperienceLevel,
    #[serde(default = "default_available_hours")]
    pub available_hours_per_week: i32,
    pub portfolio_url: Option<String>,
    pub github_handle: Option<String>,
}

fn default_available_hours() -> i32 {
    15
}

impl CreateProfileRequest {
    /// Validates all field invariants server-side before database mutation.
    pub fn validate(&self) -> Result<(), DomainError> {
        let trimmed_name = self.full_name.trim();
        if trimmed_name.is_empty() || trimmed_name.len() > 100 {
            return Err(DomainError::Validation(
                "Field 'full_name' must be between 1 and 100 characters.".into(),
            ));
        }
        if trimmed_name.chars().any(|c| c.is_control()) {
            return Err(DomainError::Validation(
                "Field 'full_name' cannot contain control characters.".into(),
            ));
        }

        validate_country_code(&self.country_code)?;
        validate_birth_date(self.birth_date)?;
        validate_hours(self.available_hours_per_week)?;

        if let Some(ref region) = self.residence_region {
            validate_bounded_text(region, "residence_region", 100)?;
        }

        if let Some(ref inst) = self.academic_institution {
            validate_bounded_text(inst, "academic_institution", 100)?;
        }

        if let Some(year) = self.graduation_year {
            if !(1950..=2100).contains(&year) {
                return Err(DomainError::Validation(
                    "Field 'graduation_year' must be between 1950 and 2100.".into(),
                ));
            }
        }

        validate_string_array(&self.skills, "skills")?;
        validate_string_array(&self.primary_technologies, "primary_technologies")?;

        if let Some(ref url) = self.portfolio_url {
            validate_url(url, "portfolio_url")?;
        }

        if let Some(ref handle) = self.github_handle {
            validate_github_handle(handle)?;
        }

        Ok(())
    }
}

/// Helper deserializer to distinguish omitted fields from explicit null in PATCH requests.
/// - Omitted from JSON: `None`
/// - Explicit null in JSON (`"field": null`): `Some(None)`
/// - Valid value in JSON (`"field": "val"`): `Some(Some(val))`
pub fn deserialize_tri_state<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}

/// Request body for updating permitted profile fields via `PATCH /api/v1/me`.
/// Strictly rejects unknown or client-injected fields (e.g. `user_id`, `role`, `created_at`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfileRequest {
    pub full_name: Option<String>,
    pub country_code: Option<String>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub residence_region: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub birth_date: Option<Option<NaiveDate>>,
    pub is_student: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub academic_institution: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub graduation_year: Option<Option<i32>>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub degree_level: Option<Option<DegreeLevel>>,
    pub skills: Option<Vec<String>>,
    pub primary_technologies: Option<Vec<String>>,
    pub experience_level: Option<ExperienceLevel>,
    pub available_hours_per_week: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub portfolio_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_tri_state")]
    pub github_handle: Option<Option<String>>,
}

impl UpdateProfileRequest {
    /// Validates partial update fields server-side.
    pub fn validate(&self) -> Result<(), DomainError> {
        // Enforce that PATCH payload is non-empty
        if self.full_name.is_none()
            && self.country_code.is_none()
            && self.residence_region.is_none()
            && self.birth_date.is_none()
            && self.is_student.is_none()
            && self.academic_institution.is_none()
            && self.graduation_year.is_none()
            && self.degree_level.is_none()
            && self.skills.is_none()
            && self.primary_technologies.is_none()
            && self.experience_level.is_none()
            && self.available_hours_per_week.is_none()
            && self.portfolio_url.is_none()
            && self.github_handle.is_none()
        {
            return Err(DomainError::Validation(
                "PATCH request payload must contain at least one field to update.".into(),
            ));
        }

        if let Some(ref name) = self.full_name {
            let trimmed = name.trim();
            if trimmed.is_empty() || trimmed.len() > 100 {
                return Err(DomainError::Validation(
                    "Field 'full_name' must be between 1 and 100 characters.".into(),
                ));
            }
            if trimmed.chars().any(|c| c.is_control()) {
                return Err(DomainError::Validation(
                    "Field 'full_name' cannot contain control characters.".into(),
                ));
            }
        }

        if let Some(ref cc) = self.country_code {
            validate_country_code(cc)?;
        }

        if let Some(Some(bd)) = self.birth_date {
            validate_birth_date(bd)?;
        } else if let Some(None) = self.birth_date {
            return Err(DomainError::Validation(
                "Field 'birth_date' cannot be null because it is required.".into(),
            ));
        }

        if let Some(hours) = self.available_hours_per_week {
            validate_hours(hours)?;
        }

        if let Some(Some(ref region)) = self.residence_region {
            validate_bounded_text(region, "residence_region", 100)?;
        }

        if let Some(Some(ref inst)) = self.academic_institution {
            validate_bounded_text(inst, "academic_institution", 100)?;
        }

        if let Some(Some(year)) = self.graduation_year {
            if !(1950..=2100).contains(&year) {
                return Err(DomainError::Validation(
                    "Field 'graduation_year' must be between 1950 and 2100.".into(),
                ));
            }
        }

        if let Some(ref skills) = self.skills {
            validate_string_array(skills, "skills")?;
        }

        if let Some(ref techs) = self.primary_technologies {
            validate_string_array(techs, "primary_technologies")?;
        }

        if let Some(Some(ref url)) = self.portfolio_url {
            validate_url(url, "portfolio_url")?;
        }

        if let Some(Some(ref handle)) = self.github_handle {
            validate_github_handle(handle)?;
        }

        Ok(())
    }
}

// -----------------------------------------------------------------------------
// Validation Helpers
// -----------------------------------------------------------------------------

fn validate_country_code(cc: &str) -> Result<(), DomainError> {
    let bytes = cc.as_bytes();
    if bytes.len() != 2 || !bytes[0].is_ascii_uppercase() || !bytes[1].is_ascii_uppercase() {
        return Err(DomainError::Validation(format!(
            "Field 'country_code' must be a valid 2-letter uppercase ISO 3166-1 alpha-2 code (got '{cc}')."
        )));
    }
    Ok(())
}

fn validate_birth_date(birth_date: NaiveDate) -> Result<(), DomainError> {
    let today = Utc::now().date_naive();
    if birth_date >= today {
        return Err(DomainError::Validation(
            "Field 'birth_date' cannot be in the future.".into(),
        ));
    }

    let age_years = today.year()
        - birth_date.year()
        - if (today.month(), today.day()) < (birth_date.month(), birth_date.day()) {
            1
        } else {
            0
        };

    if age_years < 13 {
        return Err(DomainError::Validation(
            "User must be at least 13 years old to register.".into(),
        ));
    }

    if age_years > 120 {
        return Err(DomainError::Validation(
            "Field 'birth_date' indicates an invalid age (>120 years).".into(),
        ));
    }

    Ok(())
}

fn validate_hours(hours: i32) -> Result<(), DomainError> {
    if !(0..=120).contains(&hours) {
        return Err(DomainError::Validation(
            "Field 'available_hours_per_week' must be between 0 and 120.".into(),
        ));
    }
    Ok(())
}

fn validate_bounded_text(val: &str, field_name: &str, max_len: usize) -> Result<(), DomainError> {
    let trimmed = val.trim();
    if trimmed.len() > max_len {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' exceeds maximum length of {max_len} characters."
        )));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' cannot contain control characters."
        )));
    }
    Ok(())
}

fn validate_string_array(items: &[String], field_name: &str) -> Result<(), DomainError> {
    if items.len() > 50 {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' cannot contain more than 50 elements."
        )));
    }
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() || trimmed.len() > 50 {
            return Err(DomainError::Validation(format!(
                "Each element in '{field_name}' must be between 1 and 50 characters."
            )));
        }
        if trimmed.chars().any(|c| c.is_control()) {
            return Err(DomainError::Validation(format!(
                "Elements in '{field_name}' cannot contain control characters."
            )));
        }
    }
    Ok(())
}

fn validate_url(url: &str, field_name: &str) -> Result<(), DomainError> {
    let trimmed = url.trim();
    if trimmed.len() > 500 {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' exceeds maximum length of 500 characters."
        )));
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("file:")
    {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' contains an insecure or disallowed URL scheme."
        )));
    }
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' must begin with 'http://' or 'https://'."
        )));
    }
    let after_scheme = if lower.starts_with("https://") {
        &trimmed[8..]
    } else {
        &trimmed[7..]
    };
    if after_scheme.trim().is_empty() || after_scheme.contains(char::is_whitespace) {
        return Err(DomainError::Validation(format!(
            "Field '{field_name}' must contain a valid domain/host without whitespace."
        )));
    }
    Ok(())
}

fn validate_github_handle(handle: &str) -> Result<(), DomainError> {
    let bytes = handle.as_bytes();
    if bytes.is_empty() || bytes.len() > 39 {
        return Err(DomainError::Validation(
            "GitHub handle must be between 1 and 39 characters.".into(),
        ));
    }
    if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return Err(DomainError::Validation(
            "GitHub handle cannot start or end with a hyphen.".into(),
        ));
    }
    if handle.contains("--") {
        return Err(DomainError::Validation(
            "GitHub handle cannot contain consecutive hyphens.".into(),
        ));
    }
    for b in bytes {
        if !b.is_ascii_alphanumeric() && *b != b'-' {
            return Err(DomainError::Validation(
                "GitHub handle can only contain alphanumeric characters and hyphens.".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_profile_creation() {
        let req = CreateProfileRequest {
            full_name: "Alex Chen".to_string(),
            country_code: "US".to_string(),
            residence_region: Some("California".to_string()),
            birth_date: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
            is_student: true,
            academic_institution: Some("UC Berkeley".to_string()),
            graduation_year: Some(2026),
            degree_level: Some(DegreeLevel::Undergraduate),
            skills: vec!["Rust".to_string(), "PostgreSQL".to_string()],
            primary_technologies: vec!["Axum".to_string()],
            experience_level: ExperienceLevel::Intermediate,
            available_hours_per_week: 20,
            portfolio_url: Some("https://alexchen.dev".to_string()),
            github_handle: Some("alexchen".to_string()),
        };

        assert!(req.validate().is_ok());
    }

    #[test]
    fn test_invalid_country_code_rejected() {
        let mut req = CreateProfileRequest {
            full_name: "Alex Chen".to_string(),
            country_code: "USA".to_string(), // Invalid (3 letters)
            residence_region: None,
            birth_date: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
            is_student: false,
            academic_institution: None,
            graduation_year: None,
            degree_level: None,
            skills: vec![],
            primary_technologies: vec![],
            experience_level: ExperienceLevel::Beginner,
            available_hours_per_week: 15,
            portfolio_url: None,
            github_handle: None,
        };

        assert!(req.validate().is_err());

        req.country_code = "us".to_string(); // Invalid (lowercase)
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_underage_birth_date_rejected() {
        let today = Utc::now().date_naive();
        let underage_date = NaiveDate::from_ymd_opt(today.year() - 10, 1, 1).unwrap();

        let req = CreateProfileRequest {
            full_name: "Young Student".to_string(),
            country_code: "US".to_string(),
            residence_region: None,
            birth_date: underage_date,
            is_student: true,
            academic_institution: None,
            graduation_year: None,
            degree_level: None,
            skills: vec![],
            primary_technologies: vec![],
            experience_level: ExperienceLevel::Beginner,
            available_hours_per_week: 10,
            portfolio_url: None,
            github_handle: None,
        };

        let err = req.validate().unwrap_err();
        assert!(err.to_string().contains("at least 13 years old"));
    }

    #[test]
    fn test_invalid_hours_rejected() {
        let req = UpdateProfileRequest {
            available_hours_per_week: Some(150), // Exceeds 120 max
            ..Default::default()
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_invalid_github_handle_rejected() {
        let req = UpdateProfileRequest {
            github_handle: Some(Some("-invalid-handle".to_string())),
            ..Default::default()
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_empty_patch_rejected() {
        let req = UpdateProfileRequest::default();
        let err = req.validate().unwrap_err();
        assert!(err.to_string().contains("at least one field"));
    }

    #[test]
    fn test_deny_unknown_fields_deserialization() {
        // Unknown field 'user_id' in create profile
        let json_create = r#"{
            "full_name": "Test User",
            "country_code": "US",
            "birth_date": "2000-01-01",
            "is_student": false,
            "skills": [],
            "primary_technologies": [],
            "experience_level": "beginner",
            "available_hours_per_week": 10,
            "user_id": "00000000-0000-0000-0000-000000000001"
        }"#;
        let res_create: Result<CreateProfileRequest, _> = serde_json::from_str(json_create);
        assert!(res_create.is_err(), "Must reject unknown field 'user_id'");

        // Unknown field 'role' in update profile
        let json_update = r#"{
            "full_name": "Updated Name",
            "role": "admin"
        }"#;
        let res_update: Result<UpdateProfileRequest, _> = serde_json::from_str(json_update);
        assert!(res_update.is_err(), "Must reject unknown field 'role'");
    }

    #[test]
    fn test_dangerous_portfolio_schemes_rejected() {
        let dangerous_schemes = [
            "javascript:alert(1)",
            "javascript:void(0)",
            "data:text/html,<script>alert(1)</script>",
            "vbscript:msgbox(1)",
            "file:///etc/passwd",
        ];

        for url in dangerous_schemes {
            let req = UpdateProfileRequest {
                portfolio_url: Some(Some(url.to_string())),
                ..Default::default()
            };
            assert!(
                req.validate().is_err(),
                "Dangerous scheme '{}' should be rejected",
                url
            );
        }

        // Safe schemes: https and http
        let safe_https = UpdateProfileRequest {
            portfolio_url: Some(Some("https://example.com/portfolio".to_string())),
            ..Default::default()
        };
        assert!(safe_https.validate().is_ok());

        let safe_http = UpdateProfileRequest {
            portfolio_url: Some(Some("http://example.com/portfolio".to_string())),
            ..Default::default()
        };
        assert!(safe_http.validate().is_ok());
    }

    #[test]
    fn test_control_characters_in_full_name_rejected() {
        let req = CreateProfileRequest {
            full_name: "Evil\nUser\x00Injected".to_string(),
            country_code: "US".to_string(),
            residence_region: None,
            birth_date: NaiveDate::from_ymd_opt(1995, 1, 1).unwrap(),
            is_student: false,
            academic_institution: None,
            graduation_year: None,
            degree_level: None,
            skills: vec![],
            primary_technologies: vec![],
            experience_level: ExperienceLevel::Beginner,
            available_hours_per_week: 10,
            portfolio_url: None,
            github_handle: None,
        };
        assert!(req.validate().is_err());
    }

    #[test]
    fn test_oversized_fields_rejected() {
        let long_string = "a".repeat(101);

        let req = CreateProfileRequest {
            full_name: "Normal Name".to_string(),
            country_code: "US".to_string(),
            residence_region: Some(long_string.clone()), // > 100
            birth_date: NaiveDate::from_ymd_opt(1995, 1, 1).unwrap(),
            is_student: true,
            academic_institution: Some(long_string), // > 100
            graduation_year: Some(2026),
            degree_level: Some(DegreeLevel::Undergraduate),
            skills: vec![],
            primary_technologies: vec![],
            experience_level: ExperienceLevel::Beginner,
            available_hours_per_week: 10,
            portfolio_url: None,
            github_handle: None,
        };
        assert!(req.validate().is_err());

        // Graduation year boundaries
        let req_grad_low = UpdateProfileRequest {
            graduation_year: Some(Some(1940)),
            ..Default::default()
        };
        assert!(req_grad_low.validate().is_err());

        let req_grad_high = UpdateProfileRequest {
            graduation_year: Some(Some(2150)),
            ..Default::default()
        };
        assert!(req_grad_high.validate().is_err());

        // Skills bounds: > 50 skills
        let many_skills: Vec<String> = (0..51).map(|i| format!("Skill{}", i)).collect();
        let req_skills = UpdateProfileRequest {
            skills: Some(many_skills),
            ..Default::default()
        };
        assert!(req_skills.validate().is_err());
    }

    #[test]
    fn test_tri_state_patch_omitted_vs_null_vs_value() {
        // Case 1: All nullable fields omitted in JSON
        let json_omitted = r#"{"full_name": "Updated Name"}"#;
        let req_omitted: UpdateProfileRequest = serde_json::from_str(json_omitted).unwrap();
        assert_eq!(req_omitted.full_name, Some("Updated Name".into()));
        assert_eq!(req_omitted.residence_region, None);
        assert_eq!(req_omitted.birth_date, None);
        assert_eq!(req_omitted.academic_institution, None);
        assert_eq!(req_omitted.graduation_year, None);
        assert_eq!(req_omitted.degree_level, None);
        assert_eq!(req_omitted.portfolio_url, None);
        assert_eq!(req_omitted.github_handle, None);
        assert!(req_omitted.validate().is_ok());

        // Case 2: Explicit null in JSON (clear value)
        let json_null = r#"{
            "residence_region": null,
            "academic_institution": null,
            "graduation_year": null,
            "degree_level": null,
            "portfolio_url": null,
            "github_handle": null
        }"#;
        let req_null: UpdateProfileRequest = serde_json::from_str(json_null).unwrap();
        assert_eq!(req_null.residence_region, Some(None));
        assert_eq!(req_null.academic_institution, Some(None));
        assert_eq!(req_null.graduation_year, Some(None));
        assert_eq!(req_null.degree_level, Some(None));
        assert_eq!(req_null.portfolio_url, Some(None));
        assert_eq!(req_null.github_handle, Some(None));
        assert!(req_null.validate().is_ok());

        // Case 3: Explicit valid value in JSON (update value)
        let json_val = r#"{
            "residence_region": "Ontario",
            "academic_institution": "University of Waterloo",
            "graduation_year": 2026,
            "degree_level": "masters",
            "portfolio_url": "https://example.com/me",
            "github_handle": "alex-dev"
        }"#;
        let req_val: UpdateProfileRequest = serde_json::from_str(json_val).unwrap();
        assert_eq!(req_val.residence_region, Some(Some("Ontario".into())));
        assert_eq!(
            req_val.academic_institution,
            Some(Some("University of Waterloo".into()))
        );
        assert_eq!(req_val.graduation_year, Some(Some(2026)));
        assert_eq!(req_val.degree_level, Some(Some(DegreeLevel::Masters)));
        assert_eq!(
            req_val.portfolio_url,
            Some(Some("https://example.com/me".into()))
        );
        assert_eq!(req_val.github_handle, Some(Some("alex-dev".into())));
        assert!(req_val.validate().is_ok());

        // Case 4: Setting required non-nullable field (birth_date) to null must be rejected
        let json_birth_date_null = r#"{"birth_date": null}"#;
        let req_bd_null: UpdateProfileRequest = serde_json::from_str(json_birth_date_null).unwrap();
        assert_eq!(req_bd_null.birth_date, Some(None));
        let err = req_bd_null.validate().unwrap_err();
        assert!(err
            .to_string()
            .contains("cannot be null because it is required"));

        // Case 5: Setting valid birth_date in PATCH
        let json_bd_val = r#"{"birth_date": "2000-05-15"}"#;
        let req_bd_val: UpdateProfileRequest = serde_json::from_str(json_bd_val).unwrap();
        assert_eq!(
            req_bd_val.birth_date,
            Some(Some(NaiveDate::from_ymd_opt(2000, 5, 15).unwrap()))
        );
        assert!(req_bd_val.validate().is_ok());
    }

    #[test]
    fn test_birth_date_birthday_boundaries_and_leap_years() {
        let today = Utc::now().date_naive();

        // Exactly 13th birthday today -> Allowed
        let exactly_13 = NaiveDate::from_ymd_opt(today.year() - 13, today.month(), today.day())
            .unwrap_or_else(|| {
                NaiveDate::from_ymd_opt(today.year() - 13, today.month(), 28).unwrap()
            });
        assert!(
            validate_birth_date(exactly_13).is_ok(),
            "13th birthday today must be valid"
        );

        // 13th birthday yesterday -> Allowed
        let yesterday_13 = exactly_13 - chrono::Duration::days(1);
        assert!(
            validate_birth_date(yesterday_13).is_ok(),
            "13th birthday yesterday must be valid"
        );

        // 13th birthday tomorrow -> Rejected (12 years old)
        let tomorrow_13 = exactly_13 + chrono::Duration::days(1);
        assert!(
            validate_birth_date(tomorrow_13).is_err(),
            "13th birthday tomorrow must be rejected (<13)"
        );

        // 120th birthday today -> Allowed
        let exactly_120 = NaiveDate::from_ymd_opt(today.year() - 120, today.month(), today.day())
            .unwrap_or_else(|| {
                NaiveDate::from_ymd_opt(today.year() - 120, today.month(), 28).unwrap()
            });
        assert!(
            validate_birth_date(exactly_120).is_ok(),
            "120 years old today must be valid"
        );

        // 121st birthday today -> Rejected
        let older_than_120 =
            NaiveDate::from_ymd_opt(today.year() - 121, today.month(), today.day()).unwrap_or_else(
                || NaiveDate::from_ymd_opt(today.year() - 121, today.month(), 28).unwrap(),
            );
        assert!(
            validate_birth_date(older_than_120).is_err(),
            "121 years old today must be rejected (>120)"
        );

        // Future birth date -> Rejected
        let future_date = today + chrono::Duration::days(1);
        assert!(
            validate_birth_date(future_date).is_err(),
            "Future date must be rejected"
        );

        // Leap year birth date (Feb 29)
        let leap_birth = NaiveDate::from_ymd_opt(2004, 2, 29).unwrap();
        // Leap birth date evaluated today (user is > 20 years old) -> Allowed
        assert!(validate_birth_date(leap_birth).is_ok());

        // Month-end dates (valid calendar dates)
        assert!(validate_birth_date(NaiveDate::from_ymd_opt(2000, 1, 31).unwrap()).is_ok());
        assert!(validate_birth_date(NaiveDate::from_ymd_opt(2000, 4, 30).unwrap()).is_ok());
        assert!(validate_birth_date(NaiveDate::from_ymd_opt(2000, 12, 31).unwrap()).is_ok());
    }

    #[test]
    fn test_github_handle_validation_rules() {
        let valid_handles = ["alex-chen", "a", "user123", "hackforge-ai"];
        for handle in valid_handles {
            let req = UpdateProfileRequest {
                github_handle: Some(Some(handle.to_string())),
                ..Default::default()
            };
            assert!(
                req.validate().is_ok(),
                "Valid handle '{}' should pass",
                handle
            );
        }

        let invalid_handles = [
            "-starts-with-hyphen",
            "ends-with-hyphen-",
            "double--hyphens",
            "has space",
            "has_underscore",
            "has@symbol",
            "toolongtoolongtoolongtoolongtoolongtoolong40", // 40 chars > 39 max
            "",                                             // empty
        ];
        for handle in invalid_handles {
            let req = UpdateProfileRequest {
                github_handle: Some(Some(handle.to_string())),
                ..Default::default()
            };
            assert!(
                req.validate().is_err(),
                "Invalid handle '{}' should be rejected",
                handle
            );
        }
    }
}
