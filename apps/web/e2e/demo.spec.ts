import { expect, test } from "@playwright/test";

const DEMO_BASE_URL = process.env.DEMO_BASE_URL ?? "http://127.0.0.1:13001";

test.describe.serial("HackForge AI — Comprehensive Static Demo Acceptance", () => {
  test("1-11. Full static demo journeys, all eligibility outcomes & all 6 evidence statuses", async ({
    page,
  }) => {
    const backendRequests: string[] = [];
    page.on("request", (req) => {
      if (req.url().includes(":8080") || req.url().includes("/api/v1/")) {
        backendRequests.push(req.url());
      }
    });

    // 1. Landing page and navigation
    await page.goto(`${DEMO_BASE_URL}/`);
    await expect(
      page.getByRole("region", { name: "Public Demo Mode Notice" })
    ).toBeVisible();
    await expect(page.getByText("Static Demo Mode")).toBeVisible();

    // 2. Opportunity listing, search, and category filtering
    await page
      .getByRole("navigation")
      .getByRole("link", { name: "Opportunities", exact: true })
      .click();
    await expect(page).toHaveURL(/\/opportunities\/?$/);
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeVisible();

    const searchInput = page.getByPlaceholder(/Search/i).first();
    await searchInput.fill("Frankenstein");
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeVisible();
    await searchInput.fill("zzz_nonexistent_demo_query");
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeHidden();
    await searchInput.fill("");

    // Category filter: Fellowships
    await page.getByRole("button", { name: "Fellowships" }).click();
    await expect(
      page.getByText("[Sample Demo] Systems & Developer Tooling Fellowship")
    ).toBeVisible();
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeHidden();
    await page.getByRole("button", { name: "All Categories" }).click();

    // 3-4. Opportunity details & NEEDS_VERIFICATION + VERIFIED_FRESH
    await page
      .getByRole("link", {
        name: /Kiroween 2026: The Frankenstein Challenge/i,
      })
      .first()
      .click();
    await expect(page).toHaveURL(/\/opportunities\/kiroween-2026\/?$/);
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText(/NEEDS VERIFICATION/i).first()
    ).toBeVisible();
    await expect(
      page.locator("#eligibility").getByText("Verified Fresh").first()
    ).toBeVisible();

    // 4b. ELIGIBLE outcome (demo-climate-grid-impact)
    await page.goto(`${DEMO_BASE_URL}/opportunities/demo-climate-grid-impact/`);
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText(/^ELIGIBLE$/i).first()
    ).toBeVisible();

    // 4c. INELIGIBLE outcome (demo-student-campus-builders when is_student=false)
    await page.goto(
      `${DEMO_BASE_URL}/opportunities/demo-student-campus-builders/`
    );
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText(/^INELIGIBLE$/i).first()
    ).toBeVisible();

    // 5. Remaining 5 Evidence Statuses:
    // MISSING_EVIDENCE ("No Evidence")
    await page.goto(
      `${DEMO_BASE_URL}/opportunities/demo-ai-agents-sprint-2026/`
    );
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText("No Evidence").first()
    ).toBeVisible();

    // STALE_EVIDENCE ("Stale Evidence")
    await page.goto(
      `${DEMO_BASE_URL}/opportunities/demo-fintech-ledger-challenge/`
    );
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText("Stale Evidence").first()
    ).toBeVisible();

    // LOW_CONFIDENCE ("Low Confidence") & CONTRADICTORY_EVIDENCE ("Contradictory")
    await page.goto(
      `${DEMO_BASE_URL}/opportunities/demo-devtools-cli-fellowship/`
    );
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText("Low Confidence").first()
    ).toBeVisible();
    await expect(
      page.locator("#eligibility").getByText("Contradictory").first()
    ).toBeVisible();

    // INVALID_SOURCE ("Invalid Source")
    await page.goto(
      `${DEMO_BASE_URL}/opportunities/demo-oss-maintainer-grant/`
    );
    await page.getByRole("button", { name: /Evaluate My Eligibility/i }).click();
    await expect(
      page.locator("#eligibility").getByText("Invalid Source").first()
    ).toBeVisible();

    // 6-8. Matching, Deterministic Strategy, and Save/Unsave on Kiroween 2026
    await page.goto(`${DEMO_BASE_URL}/opportunities/kiroween-2026/`);
    await page
      .getByRole("button", { name: /Calculate Opportunity Fit/i })
      .click();
    await expect(
      page.getByRole("button", { name: /Re-calculate Fit Score/i })
    ).toBeVisible();
    await expect(
      page.locator("#matching").getByText(/Skills Overlap/i).first()
    ).toBeVisible();

    await page
      .getByRole("button", { name: /Generate Project Strategy/i })
      .click();
    await expect(
      page.getByRole("button", { name: /Re-generate Strategy/i })
    ).toBeVisible();
    await expect(page.getByText(/deterministic/i).first()).toBeVisible();

    await page.getByRole("button", { name: /Save Opportunity/i }).click();
    await expect(
      page.getByRole("button", { name: /Saved in Workspace/i })
    ).toBeVisible();
    await page.goto(`${DEMO_BASE_URL}/saved/`);
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeVisible();
    await page.getByRole("button", { name: /Remove|Unsave/i }).first().click();
    await expect(
      page.getByText("Kiroween 2026: The Frankenstein Challenge")
    ).toBeHidden();

    // 9-10. Execution plan creation, task update, hard refresh persistence, and reset
    await page.goto(`${DEMO_BASE_URL}/opportunities/kiroween-2026/`);
    await page
      .getByRole("button", { name: /Create Execution Plan/i })
      .first()
      .click();
    await page.waitForURL(
      /\/execution-plans\/demo-plan-c1f7b779-1bf4-4f68-98e3-0d5b4528148e\/?$/
    );

    const firstTaskSelect = page
      .locator("select")
      .filter({ has: page.locator('option[value="TODO"]') })
      .first();
    await firstTaskSelect.selectOption("COMPLETED");
    await expect(
      page.getByText(/Task Progress:\s*[1-9]\d*\s+of\s+\d+\s+completed/i)
    ).toBeVisible();

    await page.reload();
    await expect(
      page.getByText(/Task Progress:\s*[1-9]\d*\s+of\s+\d+\s+completed/i)
    ).toBeVisible();

    // Reset Demo Data clears localStorage
    await page.getByRole("button", { name: "Reset Demo Data" }).click();
    await page.getByRole("button", { name: "Confirm Reset" }).click();
    await page.waitForLoadState("networkidle");
    const savedKeys = await page.evaluate(() =>
      Object.keys(window.localStorage).filter((k) =>
        k.startsWith("hackforge_demo_v1")
      )
    );
    expect(savedKeys).toEqual([]);

    // 11. Unknown opportunity ID fails gracefully
    const res404 = await page.goto(
      `${DEMO_BASE_URL}/opportunities/nonexistent-demo-id/`
    );
    expect(res404?.status()).toBe(404);
    await expect(
      page.getByText(/Opportunity or Page Not Found/i)
    ).toBeVisible();

    expect(backendRequests).toEqual([]);
  });
});
