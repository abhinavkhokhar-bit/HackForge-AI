import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "HackForge AI — Opportunity & Eligibility Intelligence",
  description:
    "Find the right opportunities. Prove your eligibility. Build a winning strategy.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="min-h-screen flex flex-col bg-background text-foreground antialiased selection:bg-accent selection:text-accent-foreground">
        <header className="border-b border-border sticky top-0 z-50 bg-background/80 backdrop-blur-md">
          <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between">
            <div className="flex items-center space-x-3">
              <span className="font-semibold text-lg tracking-tight">
                HackForge <span className="font-mono text-xs px-1.5 py-0.5 rounded border border-border bg-muted">AI</span>
              </span>
            </div>
            <nav className="flex items-center space-x-6 text-sm text-muted-foreground">
              <span className="hover:text-foreground transition-colors cursor-pointer">Architecture</span>
              <span className="hover:text-foreground transition-colors cursor-pointer">Roadmap</span>
              <span className="inline-flex items-center px-2 py-0.5 text-xs font-mono font-medium rounded-full bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20">
                Foundation v0.1.0
              </span>
            </nav>
          </div>
        </header>

        <main className="flex-1 max-w-6xl w-full mx-auto px-6 py-12">
          {children}
        </main>

        <footer className="border-t border-border py-8 text-center text-xs text-muted-foreground">
          <div className="max-w-6xl mx-auto px-6 flex flex-col sm:flex-row items-center justify-between gap-4">
            <p>HackForge AI &copy; 2026. Evidence-First Hackathon Intelligence Platform.</p>
            <p className="font-mono">Kiroween 2026 Foundation Scaffold</p>
          </div>
        </footer>
      </body>
    </html>
  );
}
