import Link from "next/link";

export default function NotFound() {
  return (
    <div className="max-w-xl mx-auto py-16 text-center space-y-4">
      <p className="font-mono text-xs uppercase tracking-wider text-muted-foreground">
        404 — Not Found
      </p>
      <h1 className="text-2xl font-bold tracking-tight">
        Opportunity or Page Not Found
      </h1>
      <p className="text-sm text-muted-foreground">
        The requested route or opportunity ID is not available. In static demo
        mode, only the curated sample opportunities and their execution plans
        are pre-rendered.
      </p>
      <div className="flex items-center justify-center gap-3 pt-2">
        <Link
          href="/opportunities"
          className="px-4 py-2 text-xs font-semibold rounded-lg bg-foreground text-background hover:opacity-90 transition-opacity"
        >
          Browse Opportunities
        </Link>
        <Link
          href="/"
          className="px-4 py-2 text-xs font-semibold rounded-lg border border-border hover:bg-muted transition-colors"
        >
          Back to Dashboard
        </Link>
      </div>
    </div>
  );
}
