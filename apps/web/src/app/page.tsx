// HackForge AI — Landing & Foundation Dashboard Placeholder
// React Server Component (RSC) by default.

export default function HomePage() {
  const apiBaseUrl =
    process.env.API_BASE_URL ||
    process.env.NEXT_PUBLIC_API_BASE_URL ||
    "http://localhost:8080";

  return (
    <div className="space-y-12 max-w-4xl">
      <section className="space-y-4">
        <div className="inline-flex items-center gap-2 px-3 py-1 text-xs font-mono rounded-full border border-border bg-muted/60 text-muted-foreground">
          <span className="w-2 h-2 rounded-full bg-emerald-500 animate-pulse"></span>
          Repository Foundation Scaffolded
        </div>

        <h1 className="text-4xl sm:text-5xl font-bold tracking-tight text-foreground">
          Find the right opportunities.<br />
          Prove your eligibility.<br />
          <span className="text-muted-foreground font-normal">Build a winning strategy.</span>
        </h1>

        <p className="text-lg text-muted-foreground max-w-2xl leading-relaxed">
          HackForge AI is an evidence-first hackathon and opportunity intelligence platform.
          Pairing deterministic Rust-powered verification with explainable matching and an execution workspace.
        </p>
      </section>

      <section className="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div className="p-6 rounded-lg border border-border bg-card/50 space-y-2">
          <div className="text-xs font-mono uppercase tracking-wider text-muted-foreground">Backend API</div>
          <p className="text-sm text-muted-foreground">
            Configured Endpoint: <code className="font-mono text-xs text-foreground bg-muted px-1.5 py-0.5 rounded">{apiBaseUrl}</code>
          </p>
          <p className="text-xs text-muted-foreground">
            Health Check: <code className="font-mono text-xs">{apiBaseUrl}/api/v1/health</code>
          </p>
        </div>

        <div className="p-6 rounded-lg border border-border bg-card/50 space-y-2">
          <div className="text-xs font-mono uppercase tracking-wider text-muted-foreground">Architecture Status</div>
          <p className="text-sm text-foreground font-medium">Modular Monolith Core</p>
          <p className="text-xs text-muted-foreground">
            Next.js 15 App Router &bull; Rust Axum Engine &bull; Domain Isolation
          </p>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-sm font-mono uppercase tracking-wider text-muted-foreground">Foundation Modules Status</h2>
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
          {[
            { name: "Repository Monorepo", status: "IMPLEMENTED" },
            { name: "Axum Health API", status: "IMPLEMENTED" },
            { name: "Next.js Web Scaffold", status: "IMPLEMENTED" },
            { name: "Eligibility Engine", status: "DESIGNED" },
            { name: "Matching Engine", status: "DESIGNED" },
            { name: "Execution Workspace", status: "DESIGNED" },
          ].map((item) => (
            <div key={item.name} className="flex items-center justify-between p-3 rounded border border-border text-xs">
              <span className="font-medium text-foreground">{item.name}</span>
              <span
                className={`font-mono px-2 py-0.5 rounded text-[10px] ${
                  item.status === "IMPLEMENTED"
                    ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20"
                    : "bg-muted text-muted-foreground border border-border"
                }`}
              >
                {item.status}
              </span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
