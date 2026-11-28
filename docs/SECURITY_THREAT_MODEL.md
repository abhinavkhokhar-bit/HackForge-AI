# HackForge AI — Security Architecture & Threat Model

> **Status: PARTIALLY IMPLEMENTED (Database Layer in Prompt 03 & Auth/Identity Layer in Prompt 04)**  
> *Notice: Database-layer security controls (non-bypass login role `hackforge_backend`, FORCE ROW LEVEL SECURITY, transaction-local identity scoping), Supabase JWT verification (algorithm confusion prevention, JWKS key discovery, claims validation), and Axum authentication middleware (`require_auth`) are IMPLEMENTED and TESTED. Application opportunity CRUD and AI adapters remain scheduled for subsequent prompts.*

---

## 1. Threat Modeling Methodology

HackForge AI applies the **STRIDE** model (Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege) combined with the **OWASP Top 10 (2021)** and **OWASP API Security Top 10 (2023)** standards.

We operate under a **Zero-Trust Network Model**: All client inputs, external API payloads, and third-party web content are treated as untrusted and actively hostile.

---

## 2. Threat Vector Analysis & Mitigation Matrix

| Threat Category | Specific Attack Vector | Severity | Architectural Mitigation | Defense Layer |
| :--- | :--- | :--- | :--- | :--- |
| **Spoofing** | Forged JWTs, tampered claims, or algorithm confusion attack | Critical | Deployment-specific JWT signing mode (`symmetric` vs `asymmetric`). Verifier strictly rejects algorithm substitution and never trusts the token `alg` header. Exact claims validation (`iss`, `aud`, `exp`, `nbf`, `sub`). | Backend (Axum Middleware) |
| **Tampering** | Parameter tampering on Project/Milestones (IDOR/BOLA) | High | Dual enforcement: explicit `WHERE user_id = $1` application queries AND transaction-scoped PostgreSQL RLS (`hackforge_backend` non-bypass role + `FORCE ROW LEVEL SECURITY`). | Backend + Database |
| **Repudiation** | Denying critical configuration changes or rule edits | Medium | Immutable, append-only `audit_events` table capturing actor ID, timestamp, IP, action, and JSON snapshot payload. No UPDATE or DELETE policies. | Database |
| **Information Disclosure** | Cross-tenant data leakage in multi-user workspace | Critical | PostgreSQL Row-Level Security policies with transaction-local context (`SELECT set_config(..., true)`). Zero connection pool identity leakage. | Database + Backend |
| **Denial of Service** | API flooding & resource exhaustion | High | Token-bucket rate limiting via `tower-governor` (100 req/min general, 10 req/min for AI generation). Request body size limited to 2MB. | Edge / Backend |
| **Elevation of Privilege** | Regular user accessing curator/admin ingestion endpoints | Critical | Role-Based Access Control (RBAC) enforced in Axum middleware checking `app_metadata.role == 'admin'` from verified JWT claims. | Backend |
| **Injection (SQL)** | SQL injection via search or filter inputs | Critical | SQLx parameterized queries with typed bindings. Zero dynamic string concatenation for user parameters. | Backend |
| **Injection (XSS)** | Stored XSS in opportunity descriptions or markdown | High | Next.js automatic React JSX text node escaping. Markdown rendered via strictly sanitized pipeline (`rehype-sanitize` with restrictive schema). | Frontend |
| **Injection (Prompt)** | Prompt injection via opportunity titles/rules into Gemini | Medium | Strict delimiter encapsulation, schema-constrained structured outputs (`response_schema`), and input length truncation. AI outputs never execute as code. | Backend AI Adapter |
| **SSRF** | Server-Side Request Forgery via future URL ingestion | Critical | Strict egress proxy: URL scheme whitelist (`https://`), DNS resolution pre-check blocking private IP ranges (`10.0.0.0/8`, `127.0.0.0/8`, `169.254.169.254`, etc.), redirect following disabled or bounded. | Backend Ingestion Service |
| **Secret Exposure** | Leaking API keys or database credentials | Critical | Zero secrets stored in client bundles or Git. Production secrets injected exclusively via environment variables. Automated pre-commit secret scanners. | Infrastructure / CI |
| **Insecure CORS** | Malicious cross-origin requests from rogue domains | High | Dedicated origin predicate parsing scheme, domain suffix, and port; no arbitrary wildcards (`*`); credentials never combined with open origins. | Edge / Backend |

---

## 3. Deep-Dive Security Controls

### 3.1 Deployment-Specific Supabase JWT Verification Specification

Rather than attempting to build a generic multi-algorithm framework that risks algorithm confusion, HackForge AI binds strictly to the **configured signing mode of the target Supabase deployment**:

```mermaid
flowchart TD
    Req["Incoming HTTP Request"] --> GetHeader["Extract 'Authorization: Bearer <token>'"]
    GetHeader --> CheckMode{"Deployment Mode Setting<br/>(SUPABASE_JWT_SIGNING_MODE)"}
    
    CheckMode -->|symmetric| EnforceHS256["Enforce Expected Algorithm: HS256<br/>(Reject if token header specifies RS256/ES256/none)"]
    CheckMode -->|asymmetric| EnforceAsym["Enforce Expected Algorithm: RS256 / ES256<br/>(Reject if token header specifies HS256/none)"]
    
    EnforceHS256 --> VerifyHS256["Verify HMAC Signature using SUPABASE_JWT_SECRET"]
    EnforceAsym --> LookupJWKS["Lookup Key in Cached JWKS by 'kid'"]
    
    LookupJWKS --> KeyInCache{"Key Found in Cache?"}
    KeyInCache -->|Yes| VerifyAsymSig["Verify Signature with Public RSA/EC Key"]
    KeyInCache -->|No| FetchJWKS{"Rate-limited JWKS Refresh<br/>(Max 1 fetch / 10s)"}
    FetchJWKS -->|Success & Key Present| VerifyAsymSig
    FetchJWKS -->|JWKS Down / Key Missing| Reject401["Reject: HTTP 401 Unauthorized<br/>(RFC 7807 Invalid / Unknown Key)"]
    
    VerifyHS256 --> ValidateClaims["Validate Claims:<br/>- iss == https://<ref>.supabase.co/auth/v1<br/>- aud == 'authenticated'<br/>- exp > current_timestamp (max 60s leeway)<br/>- nbf <= current_timestamp<br/>- sub is valid UUID"]
    VerifyAsymSig --> ValidateClaims
    
    ValidateClaims -->|Claims Valid| ExtractIdentity["Set Verified Subject UUID in Request Context"]
    ValidateClaims -->|Claims Invalid| Reject401
```

#### Detailed JWT Validation Invariants:
1. **Never Trust the Token's `alg` Header:**
   The verification logic **never** dynamically switches verification algorithms based on the unverified incoming token header. The verification algorithm is strictly dictated by the backend configuration (`SUPABASE_JWT_SIGNING_MODE` and `SUPABASE_JWT_ALGORITHM`).
   - If configured for `asymmetric` (`RS256` or `ES256`): Any incoming token presenting an HMAC algorithm (e.g. `HS256`) is rejected immediately prior to signature evaluation. This completely neutralizes the **Algorithm Confusion Attack** (where an attacker signs a forged token using HMAC with the server's public key as the secret).
   - If configured for `symmetric` (`HS256`): Any incoming token presenting an asymmetric algorithm or `none` is rejected immediately.
2. **Symmetric Signing Mode (`HS256`):**
   - Verification uses `SUPABASE_JWT_SECRET`, which is maintained exclusively in backend environment variables.
   - *Secret Rotation Risk:* Rotating a symmetric secret immediately invalidates all issued active tokens. Staged secret rollout requires dual-key verification support during rotation windows.
3. **Asymmetric Signing Mode (`RS256` / `ES256` via JWKS):**
   - Verifies against public keys fetched from `https://<project-ref>.supabase.co/auth/v1/.well-known/jwks.json`.
   - Keys are cached in memory with a 1-hour TTL.
   - *Unknown Key ID (`kid`):* Triggers an on-demand cache refresh rate-limited to at most one fetch per 10 seconds (to prevent denial-of-service on the auth provider). If the `kid` remains unresolvable, the token is rejected.
   - *Unavailable JWKS:* If the JWKS endpoint is unreachable and the cached key set has expired, the verifier fails closed and returns HTTP 401 (or 503 if downstream dependency failure is surfaced).
4. **Claims Validation:**
   - `iss`: Exactly matches `https://<project-ref>.supabase.co/auth/v1`.
   - `aud`: Exactly matches `authenticated`.
   - `exp`: Timestamp strictly in the future (maximum clock skew leeway: 60 seconds).
   - `nbf`: Timestamp in the past (if present).
   - `sub`: Must parse as a valid RFC 4122 UUID representing the verified user.

---

### 3.2 PostgreSQL RLS, Role Boundaries & Connection Isolation

#### 3.2.1 The PostgreSQL Superuser and BYPASSRLS Reality
> [!CRITICAL]
> In PostgreSQL, **superusers and roles granted the `BYPASSRLS` attribute bypass Row-Level Security policies unconditionally**, **even when `FORCE ROW LEVEL SECURITY` is enabled on the table.**  
> `FORCE ROW LEVEL SECURITY` only forces the table owner to obey RLS; it does **not** protect against superusers or roles with `BYPASSRLS`.

#### 3.2.2 Backend Connection Role (`hackforge_backend`)
To establish a genuine security boundary at the database layer:
1. The backend connection pool logs in as **`hackforge_backend`**, configured as:
   `NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOINHERIT`.
2. `hackforge_backend` is granted membership in the `authenticated` role (`GRANT authenticated TO hackforge_backend;`).
3. Within an explicit transaction block, `hackforge_backend` executes:
   ```sql
   BEGIN;
   SET LOCAL ROLE authenticated;
   SELECT set_config('request.jwt.claim.sub', '<verified_user_uuid>', true);
   -- Queries executed here are restricted by RLS
   COMMIT;
   ```
4. **Transaction-Local Isolation (`is_local = true`):** The third argument to `set_config` is strictly set to `true`. This guarantees the setting is transaction-local. When the transaction commits or rolls back, PostgreSQL automatically clears the variable, eliminating connection pool identity contamination.
5. **Verified Identity Origin:** The identity value passed to `set_config` **must strictly originate from the verified `sub` claim of the validated JWT**. Client-supplied parameters or request body IDs are never accepted as proof of identity.

#### 3.2.3 Administrative Authorization & Database-Enforced Transaction Scoping
1. **Server-Controlled Claim Extraction:**
   Administrative authorization is strictly derived from server-managed Supabase `app_metadata` (`raw_app_meta_data` in `auth.users`).
   - Specifically: `app_metadata.role == "admin" | "curator"` or `app_metadata.roles` array containing `"admin" | "curator"`.
   - **User-Editable Metadata Rejection:** End-user editable `user_metadata` (`raw_user_meta_data`) can be mutated via client GoTrue `updateUser()` calls and is **never** checked or trusted for privilege escalation.
   - **Database Role & Service Role Rejection:** Tokens with `role == "service_role"` or `role == "admin"` do not grant human administrative rights; human administrative authority requires explicit user attribution through signed `app_metadata`.
2. **Administrative Database Call Path & Exact Trust Boundary (Hardened in Prompt 05.4):**
   `HTTP Request -> require_auth -> AdminUser extractor -> AdminIdentity capability token -> repository -> pool.begin() -> set_admin_transaction_identity(tx, &AdminIdentity) -> DML -> commit`.
   
   > [!IMPORTANT]
   > **Trust Boundary & Capability Token Pattern:**
   > - PostgreSQL does **not** independently verify cryptographic JWT signatures. The Rust Axum backend performs cryptographic verification of the incoming token, checks claims (`role == "authenticated"`, `iss`, `aud`, `exp`), and extracts the signed `app_metadata.roles` array.
   > - To close any ambiguity between the Rust application layer and the database, Prompt 05.4 introduced the `AdminIdentity` capability token. `AdminIdentity` has private fields and can only be instantiated from a verified `AdminUser` extractor or `AdminIdentity::from_authenticated_user` (which verifies `user.is_admin == true`). Ordinary application code cannot instantiate an `AdminIdentity` with an arbitrary UUID.
   > - The helper `set_admin_transaction_identity` is restricted to `pub(crate)` and strictly requires `&AdminIdentity`.
   > - PostgreSQL enforces the database authorization boundary: catalog write policies (`admin_manage_*`) strictly require `public.is_admin_transaction() == true`.
   
   The administrator transaction helper sets:
   - `SET LOCAL ROLE hackforge_backend;`
   - `SELECT set_config('request.jwt.claim.sub', '<admin_uuid>', true);`
   - `SELECT set_config('request.jwt.claim.role', 'admin', true);`
   
   Because `is_local = true` is enforced for all parameter bindings, PostgreSQL automatically clears both settings upon `COMMIT` or `ROLLBACK`. Subsequent queries on the same pooled connection run with no identity or role marker, guaranteeing that ordinary transactions cannot perform administrative writes or inherit residual privileges.
3. **Database-Enforced Policy Boundaries:**
   - `is_admin_transaction()`: Evaluated and verified across positive and negative cases. Returns true **only** when `request.jwt.claim.sub` is non-empty and `request.jwt.claim.role IN ('admin', 'curator')`. Direct negative tests verify that empty `sub`, empty `role`, `role = 'authenticated'`, and untrusted `role = 'guest'` all evaluate to `FALSE`.
   - Ordinary `hackforge_backend` transactions (or transactions with ordinary authenticated user identity `role = 'authenticated'`) evaluating `opportunities`, `opportunity_sources`, `eligibility_rules`, or `requirement_evidence` DML receive an RLS check violation.
   - `backend_read_published_*` policies permit ordinary backend transactions to read published catalog records without granting any write capabilities.
4. **Canonical Opportunity Status Model & Concealment:**
   Opportunities operate under a closed six-state model (`draft`, `published`, `active`, `submission_closed`, `cancelled`, `archived`).
   Records with statuses `draft`, `cancelled`, and `archived` are concealed from public discovery via triple defense:
   - **Fail-Closed Application Filtering:** Public listing queries enforce `status = ANY(['published', 'active', 'submission_closed'])`. If a client attempts to filter by a non-public status (e.g. `?status=draft` or `?status=cancelled`), the query handler returns zero records immediately rather than falling back to an unconstrained query or expanding the whitelist.
   - **Uniform 404 Parity:** Public detail requests (`/api/v1/opportunities/:id_or_slug`) for draft, cancelled, or archived opportunities return RFC 7807 `404 Not Found` with identical error semantics whether queried by UUID or slug, preventing enumeration oracle leaks.
   - **PostgreSQL Engine RLS:** Anonymous sessions run under `SET LOCAL ROLE anon`, authenticated sessions run under `SET LOCAL ROLE authenticated`, and ordinary backend transactions evaluate policies requiring `status IN ('published', 'active', 'submission_closed')`.
   - **Child-Table Cascade Concealment:** Child tables (`opportunity_sources`, `eligibility_rules`, `requirement_evidence`) join with parent `opportunities` in RLS policies to evaluate parent status, ensuring that child records of hidden opportunities can never leak to anonymous consumers.
   - **Archived Privacy Invariant:** Archived opportunities are strictly excluded from public visibility to protect against competitor reliance on outdated prizes, rules, or expired legal commitments.

---

### 3.3 CORS Configuration & Preview-Origin Handling

In modern deployments (such as Next.js on Vercel), pull request preview environments generate dynamic hostnames (e.g., `https://hackforge-git-feat-xyz-team.vercel.app`).

#### 3.3.1 Security Invariants
- **No Wildcard Origins (`*`):** Wildcard origins are strictly forbidden.
- **No Credentialed Wildcards:** Credentialed requests (`allow_credentials(true)`) are never combined with unrestricted origins.
- **Strict Origin Predicate:** Tower HTTP's CORS layer is configured with an explicit origin predicate function that parses and validates every incoming origin:

```rust
// Design specification for CORS origin predicate in Axum
fn is_permitted_origin(origin: &HeaderValue, allowed_production: &str) -> bool {
    let origin_str = match origin.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    // 1. Exact match for primary production and local development origins
    if origin_str == allowed_production || origin_str == "http://localhost:3000" {
        return true;
    }

    // 2. Controlled preview domain validation
    if let Ok(uri) = origin_str.parse::<http::Uri>() {
        // Enforce HTTPS scheme
        if uri.scheme_str() != Some("https") {
            return false;
        }

        // Validate hostname strictly against the authorized preview suffix
        if let Some(host) = uri.host() {
            // Must strictly end with the team's authorized Vercel preview domain
            // and must not contain embedded dots or traversal characters before the suffix
            if host.ends_with(".hackforge.dev") || 
               (host.starts_with("hackforge-") && host.ends_with(".vercel.app")) {
                // Ensure no port spoofing
                return uri.port_u16().is_none();
            }
        }
    }

    false
}
```

---

### 3.4 Server-Side Request Forgery (SSRF) Defense Specification
When ingesting external URLs (e.g., verifying an opportunity source URL):
1. **Scheme Validation:** Only `https://` is permitted. `file://`, `gopher://`, `http://`, `ftp://` are immediately rejected.
2. **DNS & IP Validation:**
   - Resolve hostname to IPv4/IPv6 addresses before connecting.
   - Assert resolved IP does **not** fall within:
     - `127.0.0.0/8` (Loopback)
     - `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16` (RFC 1918 Private)
     - `169.254.169.254` (Cloud Instance Metadata Service)
     - `::1` or `fc00::/7` (IPv6 local/private)
3. **Redirect Protection:** Disallow following redirects to differing hosts without re-executing DNS validation.
4. **Timeout & Size Caps:** Max request duration 5 seconds; maximum downloaded body 1MB.

---

### 3.5 Prompt Injection & AI Trust Boundaries
1. **The Isolation Axiom:** The LLM is **never** granted tool execution capabilities, database write access, or filesystem access.
2. **Schema Enforcement:** Gemini API requests utilize `response_mime_type: "application/json"` with a hard JSON Schema definition.
3. **Delimiter Boxing:** External opportunity content is enclosed inside distinct boundary tags:
   ```text
   <opportunity_context>
   {{untrusted_opportunity_text}}
   </opportunity_context>
   ```
4. **Deterministic Gatekeeping:** AI outputs are strictly treated as draft suggestions. They cannot override eligibility assessments or modify database schemas.

---

### 3.6 Sensitive Data Logging Prevention
- In the `tracing` setup, request headers for `Authorization`, `Cookie`, and `Set-Cookie` are explicitly masked (`[REDACTED]`).
- Error messages returned to client callers adhere to RFC 7807 and strip out raw database stack traces, SQL strings, or file paths.
- Internal errors are logged with unique UUID correlation IDs (`x-request-id`) so operators can inspect internal logs without leaking details to end users.

---

### 3.7 Opportunity Catalog & Evidence Access Control (Prompt 05)

#### 1. Administrative Authorization Boundary (`AdminUser` Extractor)
- In Axum middleware and route extractors, administrative routes (`/api/v1/admin/*`) require `AdminUser(pub AuthenticatedUser)`.
- `AdminUser` fails closed, emitting RFC 7807 `403 Forbidden` unless the user's cryptographically validated Supabase JWT claims satisfy:
  - `claims.app_metadata.role == "admin"` OR
  - `claims.app_metadata.roles.contains("admin")` OR
  - `claims.role == "service_role"`
- Client-supplied flags (e.g. `is_admin` in request body, headers, or query parameters) are strictly ignored.
- Ordinary authenticated users (e.g. students) cannot create, modify, publish, or archive opportunities.

#### 2. Database Least-Privilege & Public Isolation
- `anon` and `authenticated` roles hold strictly `SELECT` grants on catalog tables.
- `INSERT`, `UPDATE`, and `DELETE` on catalog tables (`opportunities`, `opportunity_sources`, `eligibility_rules`, `requirement_evidence`) are revoked from `PUBLIC`, `anon`, and `authenticated`.
- PostgreSQL RLS enforces that unauthenticated visitors and regular users can only read opportunities with status in `('published', 'active', 'submission_closed')`. Draft, archived, and cancelled records are filtered out at the engine level.
- Child tables (`opportunity_sources`, `requirement_evidence`) evaluate parent opportunity status in their RLS policies, preventing indirect information disclosure through direct ID lookups.

#### 3. URL Protocol Whitelist & SSRF Prevention
- All incoming URLs (`website_url`, `application_url`, `canonical_url`) are validated at both the Rust domain layer (`validate_http_url`) and PostgreSQL check constraints (`chk_opportunity_website_url_protocol`, `chk_opportunity_sources_url_protocol`).
- Only `http://` and `https://` schemes are permitted; maximum length is capped at 2048 characters.
- Dangerous pseudowired protocols (`javascript:`, `data:`, `file:`) and control characters are rejected before database persistence.
- Storing a URL is decoupled from network egress: no runtime crawling or preview fetching is executed in Prompt 05, eliminating SSRF attack surfaces in this layer.

