//! AI provider integration module for optional strategy enrichment.
//!
//! Enforces:
//! - Server-side only: API keys are NEVER exposed to client-side code.
//! - Resilient fallback: Immediate fallback to deterministic domain engine on timeout, quota, or network error.
//! - Zero mandatory paid models: Fully functional even without API keys.

pub mod gemini;

pub use gemini::GeminiStrategyClient;
