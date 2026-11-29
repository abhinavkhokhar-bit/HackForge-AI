//! Server-side Gemini API client for optional strategy concept enrichment.

use domain::opportunity::Opportunity;
use domain::strategy::{DifferentiationAnalysis, ProjectConcept};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct GeminiStrategyClient {
    api_key: String,
    client: reqwest::Client,
}

#[derive(Serialize)]
struct GeminiGenerateRequest<'a> {
    contents: Vec<GeminiContent<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GeminiGenerationConfig>,
}

#[derive(Serialize)]
struct GeminiContent<'a> {
    parts: Vec<GeminiPart<'a>>,
}

#[derive(Serialize)]
struct GeminiPart<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct GeminiGenerationConfig {
    response_mime_type: String,
    temperature: f32,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: Option<GeminiResponseContent>,
}

#[derive(Deserialize)]
struct GeminiResponseContent {
    parts: Option<Vec<GeminiResponsePart>>,
}

#[derive(Deserialize)]
struct GeminiResponsePart {
    text: Option<String>,
}

#[derive(Deserialize)]
struct EnrichedAiPayload {
    concepts: Vec<AiConceptItem>,
    differentiation: Vec<AiDifferentiationItem>,
}

#[derive(Deserialize)]
struct AiConceptItem {
    name: String,
    pitch: String,
    problem_statement: String,
    target_user: String,
    proposed_solution: String,
    core_workflow: Vec<String>,
    fit_rationale: String,
    differentiator: String,
    technical_challenge: String,
    feasibility_assessment: String,
    addressed_requirements: Vec<String>,
    validation_assumptions: Vec<String>,
}

#[derive(Deserialize)]
struct AiDifferentiationItem {
    conventional_aspects: Vec<String>,
    distinctive_aspects: Vec<String>,
    evidence_basis: Vec<String>,
    competing_approaches: Vec<String>,
    unknown_factors: Vec<String>,
}

impl GeminiStrategyClient {
    /// Initializes client if GEMINI_API_KEY or GOOGLE_API_KEY environment variable is present.
    pub fn from_env() -> Option<Self> {
        let key = std::env::var("GEMINI_API_KEY")
            .or_else(|_| std::env::var("GOOGLE_API_KEY"))
            .ok()?;

        if key.trim().is_empty() {
            return None;
        }

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .ok()?;

        Some(Self {
            api_key: key.trim().to_string(),
            client,
        })
    }

    /// Attempts to enrich strategy concepts using Gemini 1.5 Flash.
    /// Falls back immediately on timeout, error, or unparseable JSON.
    pub async fn enrich_concepts(
        &self,
        opp: &Opportunity,
        user_tech_stack: Option<&str>,
    ) -> Result<Option<(Vec<ProjectConcept>, Vec<DifferentiationAnalysis>)>, ()> {
        let prompt = format!(
            "You are a technical strategy architect for hackathons and software competitions.\n\
             Generate up to 3 distinct, technically feasible project concepts for the following opportunity:\n\
             Title: {}\nCategory: {:?}\nOrganizer: {}\nDescription: {}\nTechnologies: {:?}\n\
             Competitor primary skills/tech: {}\n\n\
             CRITICAL INVARIANTS:\n\
             - Prioritize small, demonstrable MVPs with defensible differentiators.\n\
             - Do not claim ideas are unique or guaranteed to win.\n\
             - Use careful language: 'Proposed advantage', 'Potential differentiator'.\n\
             - Return strictly valid JSON matching this schema:\n\
             {{\n\
               \"concepts\": [\n\
                 {{\n\
                   \"name\": \"string\",\n\
                   \"pitch\": \"string\",\n\
                   \"problem_statement\": \"string\",\n\
                   \"target_user\": \"string\",\n\
                   \"proposed_solution\": \"string\",\n\
                   \"core_workflow\": [\"step 1\", \"step 2\", \"step 3\"],\n\
                   \"fit_rationale\": \"string\",\n\
                   \"differentiator\": \"string\",\n\
                   \"technical_challenge\": \"string\",\n\
                   \"feasibility_assessment\": \"string\",\n\
                   \"addressed_requirements\": [\"req 1\"],\n\
                   \"validation_assumptions\": [\"assumption 1\"]\n\
                 }}\n\
               ],\n\
               \"differentiation\": [\n\
                 {{\n\
                   \"conventional_aspects\": [\"string\"],\n\
                   \"distinctive_aspects\": [\"string\"],\n\
                   \"evidence_basis\": [\"string\"],\n\
                   \"competing_approaches\": [\"string\"],\n\
                   \"unknown_factors\": [\"string\"]\n\
                 }}\n\
               ]\n\
             }}",
            opp.title,
            opp.category,
            opp.organization_name,
            opp.short_description,
            opp.technologies,
            user_tech_stack.unwrap_or("Standard Web & Backend Stack")
        );

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
            self.api_key
        );

        let req_body = GeminiGenerateRequest {
            contents: vec![GeminiContent {
                parts: vec![GeminiPart { text: &prompt }],
            }],
            generation_config: Some(GeminiGenerationConfig {
                response_mime_type: "application/json".to_string(),
                temperature: 0.3,
            }),
        };

        let response = match self.client.post(&url).json(&req_body).send().await {
            Ok(res) => res,
            Err(e) => {
                tracing::warn!(error = %e, "Gemini API request failed; falling back to deterministic engine");
                return Ok(None);
            }
        };

        if !response.status().is_success() {
            tracing::warn!(
                status = %response.status(),
                "Gemini API returned error status; falling back to deterministic engine"
            );
            return Ok(None);
        }

        let gemini_res: GeminiResponse = match response.json().await {
            Ok(parsed) => parsed,
            Err(e) => {
                tracing::warn!(error = %e, "Failed to parse Gemini response wrapper; falling back");
                return Ok(None);
            }
        };

        let raw_text = gemini_res
            .candidates
            .and_then(|c| c.into_iter().next())
            .and_then(|c| c.content)
            .and_then(|c| c.parts)
            .and_then(|p| p.into_iter().next())
            .and_then(|p| p.text);

        let Some(text_content) = raw_text else {
            return Ok(None);
        };

        let parsed_payload: EnrichedAiPayload = match serde_json::from_str(&text_content) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(error = %e, "Failed to parse AI JSON payload; falling back");
                return Ok(None);
            }
        };

        if parsed_payload.concepts.is_empty() {
            return Ok(None);
        }

        let mut concepts = Vec::new();
        let mut diff_list = Vec::new();

        for (idx, (c, d)) in parsed_payload.concepts.into_iter().zip(parsed_payload.differentiation.into_iter()).enumerate().take(3) {
            let concept_id = format!("concept-{}", idx + 1);
            concepts.push(ProjectConcept {
                id: concept_id.clone(),
                name: c.name,
                pitch: c.pitch,
                problem_statement: c.problem_statement,
                target_user: c.target_user,
                proposed_solution: c.proposed_solution,
                core_workflow: c.core_workflow,
                fit_rationale: c.fit_rationale,
                differentiator: c.differentiator,
                technical_challenge: c.technical_challenge,
                feasibility_assessment: c.feasibility_assessment,
                addressed_requirements: c.addressed_requirements,
                validation_assumptions: c.validation_assumptions,
            });

            diff_list.push(DifferentiationAnalysis {
                concept_id,
                conventional_aspects: d.conventional_aspects,
                distinctive_aspects: d.distinctive_aspects,
                evidence_basis: d.evidence_basis,
                competing_approaches: d.competing_approaches,
                unknown_factors: d.unknown_factors,
            });
        }

        Ok(Some((concepts, diff_list)))
    }
}
