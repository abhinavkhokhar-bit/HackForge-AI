import type { Metadata } from "next";
import Link from "next/link";
import { Navbar } from "@/components/Navbar";
import { DemoBanner } from "@/components/DemoBanner";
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
        <Navbar />
        <DemoBanner />

        <main className="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-12">
          {children}
        </main>

        <footer className="border-t border-border py-8 text-center text-xs text-muted-foreground bg-muted/20">
          <div className="max-w-6xl mx-auto px-4 sm:px-6 flex flex-col sm:flex-row items-center justify-between gap-4">
            <div className="flex flex-col sm:flex-row items-center gap-2 sm:gap-4 text-center sm:text-left">
              <p className="font-semibold text-foreground">HackForge AI</p>
              <span className="hidden sm:inline text-border">|</span>
              <p>Evidence-First Hackathon & Competition Intelligence Platform</p>
            </div>
            <div className="flex items-center gap-4">
              <Link href="/opportunities" className="hover:text-foreground transition-colors">
                Opportunities
              </Link>
              <Link href="/saved" className="hover:text-foreground transition-colors">
                Saved
              </Link>
              <Link href="/profile" className="hover:text-foreground transition-colors">
                Profile
              </Link>
            </div>
          </div>
        </footer>
      </body>
    </html>
  );
}
