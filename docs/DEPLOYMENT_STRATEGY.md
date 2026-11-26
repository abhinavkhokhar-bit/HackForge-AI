# HackForge AI — Deployment & Infrastructure Strategy

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: This document defines the deployment options, container specifications, and operational cost trade-offs. No cloud infrastructure has been provisioned and the final backend hosting target remains an intentionally open decision to be validated in Phase 5.*

---

## 1. Hosting Architecture & Realistic Infrastructure Analysis

HackForge AI requires reliable, low-latency infrastructure for public demonstrations and hackathon evaluation. Cloud provider pricing, free allowances, credit-card requirements, and auto-sleep policies change frequently and are treated here as **time-sensitive facts that must be validated at deployment time**.

### 1.1 Provider Comparison & Evaluation Matrix

| Component | Provider Option | Pricing Model | Resource Limits | Sleep / Cold-Start Behavior | Hackathon Evaluation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Rust Backend** | **Fly.io** | Usage-based with monthly credit (Card required) | ~$5/mo free credit; shared-cpu-1x (256MB–512MB RAM) | Auto-stop/start can introduce 1–3s cold start unless configured to keep machines warm (`min_machines_running = 1`). | **Candidate Option (Free-Credit)** |
| | **Koyeb** | Free Hobby Tier | 1 nano service (512MB RAM, shared CPU) | **Scales to zero after inactivity on free tier.** Cold starts occur upon incoming traffic. | **Candidate Option (Free, with cold start)** |
| | **Railway** | Usage-based ($5 trial credit or subscription) | Scalable RAM/CPU | Active execution while credits remain; paid billing thereafter. | **Candidate Option (Trial / Low Paid)** |
| | **Render** | Free Web Service | 512MB RAM, shared CPU | **Severe: Sleeps after 15m inactivity; 50–60s cold start.** Highly risky for live hackathon demo. | ❌ **High Risk for Live Judging** |
| | **Self-Hosted VPS (Hetzner / DO)** | Paid ($4.00–$5.00 / month) | 1–2GB RAM, 1 vCPU, 20GB SSD | Zero cold starts; zero auto-sleep; persistent Docker Compose control. | **Predictable Paid Fallback** |
| **Frontend** | **Vercel** | Free Hobby Tier | 100GB bandwidth, serverless edge execution | Fast global edge; zero cold start for static/ISR; <500ms for SSR. | **Recommended (Free)** |
| | **Cloudflare Pages**| Free Tier | Unlimited bandwidth, edge workers | Fast global deployment, 100k req/day edge worker limit. | Strong Alternative (Free) |
| **Database** | **Supabase** | Free Tier | 500MB storage, 50,000 MAU, Supavisor pooler | **Free projects auto-pause after 7 days of inactivity.** Must connect via Supavisor pooler (port 6543). | **Recommended (Free, requires monitoring)** |

### 1.2 Status of Final Backend Hosting Decision: UNRESOLVED
> [!NOTE]
> The final choice between **Fly.io** (free-credit model), **Koyeb** (free with scale-to-zero), or a **$4/mo VPS** (guaranteed zero sleep) is **intentionally left unresolved** until Phase 5. The engineering team will inspect actual account eligibility, credit-card requirements, current billing quotas, and live spin-up behavior before committing to a production host. The Docker container is standardized to run identically across all these targets.

---

## 2. Target Deployment Topology

```mermaid
flowchart LR
    subgraph Users ["Public Internet"]
        Judges["Judges & Competitors"]
    end

    subgraph VercelEdge ["Frontend Hosting (Vercel Free Tier)"]
        NextEdge["Next.js 15+ App Router<br/>(SSR, Edge Caching, Global CDN)"]
    end

    subgraph BackendHost ["Backend Service (Target to be Finalized in Phase 5)"]
        DockerAxum["Dockerized Rust Axum Binary<br/>(Linux Container: 1 shared CPU, 256MB–512MB RAM, ~35MB Image)"]
    end

    subgraph SupabaseCloud ["Database & Identity (Supabase Free Tier)"]
        SupabaseAuth["Supabase Auth (JWT Provider)"]
        PostgresDB[(PostgreSQL 16+ with FORCE RLS)]
        Supavisor["Supavisor Connection Pooler (Port 6543)"]
    end

    subgraph ExternalAI ["External AI Provider (Google AI Studio)"]
        GeminiAPI["Gemini API (Configurable Model)<br/>(Backend-Only Proxy with Fallback)"]
    end

    Judges -->|HTTPS| NextEdge
    NextEdge -->|Server-to-Server REST| DockerAxum
    NextEdge -->|Client Auth| SupabaseAuth
    DockerAxum -->|Transaction-Scoped Queries| Supavisor
    Supavisor --> PostgresDB
    DockerAxum -->|Backend Only| GeminiAPI
```

### 2.1 Critical Operational Caveats
1. **Supabase Inactivity Pausing:** Supabase free projects automatically pause after 7 consecutive days of inactivity.  
   *Caution:* Automated synthetic health pings are **not guaranteed** to prevent pausing, as Supabase heuristics monitor active dashboard access and genuine user activity. The team must monitor project status in the Supabase management console during the competition and be prepared to manually unpause if necessary.
2. **Connection Exhaustion:** Supabase free tier limits direct database connections to 60. All backend connections from SQLx **must connect to the Supavisor connection pooler on port 6543 (transaction mode)** with `max_connections = 10` in the backend pool.
3. **Cold Starts:** Providers that scale to zero (such as Render or Koyeb free instances) introduce latency spikes on the first request. If deployed on a scale-to-zero provider, the demo workflow must include a pre-demo warm-up request.

---

## 3. Multi-Stage Dockerfile Specification (Rust)

A production-hardened multi-stage Docker build utilizing `cargo-chef` produces a minimal distroless/slim container:

```dockerfile
# Stage 1: Dependency Recipe Planner
FROM lukemathwalker/cargo-chef:latest-rust-1.82-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Stage 2: Dependency Cacher & Builder
FROM chef AS builder
WORKDIR /app
COPY --from=planner /app/recipe.json recipe.json
# Build and cache dependencies only
RUN cargo chef cook --release --recipe-path recipe.json
# Copy actual source code
COPY . .
# Compile release binary
RUN cargo build --release --bin hackforge-server

# Stage 3: Minimal Production Runtime
FROM debian:bookworm-slim AS runtime
WORKDIR /app

# Install SSL root certificates and curl for healthchecks
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Run as non-privileged system user
RUN groupadd -g 10001 appgroup && \
    useradd -u 10001 -g appgroup -s /bin/false appuser

COPY --from=builder --chown=appuser:appgroup /app/target/release/hackforge-server /app/hackforge-server

USER appuser

EXPOSE 8080
ENV RUST_LOG=info
ENV SERVER_PORT=8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/api/v1/health || exit 1

ENTRYPOINT ["/app/hackforge-server"]
```

---

## 4. Environment Configuration & Secret Hygiene

### 4.1 `.env.example` Template
```bash
# Server Configuration
SERVER_PORT=8080
SERVER_HOST=0.0.0.0
RUST_LOG=info,hackforge_server=debug

# Frontend Origin for CORS
FRONTEND_ORIGIN=https://hackforge.dev

# Database Connection (Supavisor Transaction Pooler on port 6543)
# Uses dedicated non-privileged login role hackforge_backend
DATABASE_URL=postgres://hackforge_backend:[PASSWORD]@aws-0-[REGION].pooler.supabase.com:6543/postgres

# Supabase Auth Configuration
SUPABASE_URL=https://[PROJECT_REF].supabase.co
SUPABASE_JWT_SIGNING_MODE=symmetric # Options: symmetric, asymmetric
SUPABASE_JWT_ALGORITHM=HS256        # Options: HS256, RS256, ES256
SUPABASE_JWT_SECRET=[SECRET]        # Required if signing mode is symmetric

# External AI Provider (Backend-Only)
GEMINI_API_KEY=[GOOGLE_GEMINI_API_KEY]
GEMINI_MODEL=gemini-1.5-flash # Model identifier must be verified against current Google catalogue
AI_FALLBACK_ENABLED=true
```

---

## 5. CI/CD Deployment Pipeline & Observability

```mermaid
flowchart TD
    Push[Git Push to 'main'] --> CI[GitHub Actions Quality Gate]
    CI --> Lint[cargo clippy & npm run lint]
    CI --> Test[cargo test & npm test]
    CI --> TypeCheck[tsc --noEmit]
    
    Lint --> GateCheck{All Passed?}
    Test --> GateCheck
    TypeCheck --> GateCheck

    GateCheck -->|Yes| Deploy[Deploy Phase]
    GateCheck -->|No| Reject[Block Merge & Notify]

    Deploy --> BuildDocker[Build Multi-Stage Image]
    Deploy --> DeployFE[Deploy Next.js to Vercel]
    BuildDocker --> RolloutBE[Deploy Container to Validated Target Host]
    RolloutBE --> HealthVerify[Verify /api/v1/health]
```

### 5.1 Graceful Shutdown Specification
The Axum server captures `SIGINT` and `SIGTERM` signals. Upon receipt, it:
1. Stops accepting incoming TCP connections.
2. Allows active in-flight requests 10 seconds to finish.
3. Explicitly flushes and closes the `sqlx::PgPool` before process termination.
