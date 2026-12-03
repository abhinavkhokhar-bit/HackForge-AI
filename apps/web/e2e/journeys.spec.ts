import { expect, test } from "@playwright/test";
import { injectAuthToken } from "./helpers/auth";

const SEEDED_OPPORTUNITY_ID = "c1f7b779-1bf4-4f68-98e3-0d5b4528148e";
const SEEDED_OPPORTUNITY_TITLE = "Kiroween 2026: The Frankenstein Challenge";

test.describe.serial("HackForge AI — 10 Core E2E User Journeys", () => {
  let executionPlanUrl = "";

  test.beforeEach(async ({ page }) => {
    await injectAuthToken(page);
  });

  test("1. Application loading and navigation", async ({ page }) => {
    await page.goto("/");

    const nav = page.getByRole("navigation");
    await expect(nav.getByRole("link", { name: "Dashboard" })).toBeVisible();
    await expect(
      nav.getByRole("link", { name: "Opportunities", exact: true })
    ).toBeVisible();
    await expect(nav.getByRole("link", { name: "Saved" })).toBeVisible();
    await expect(
      nav.getByRole("link", { name: "Competitor Profile" })
    ).toBeVisible();

    await nav
      .getByRole("link", { name: "Opportunities", exact: true })
      .click();
    await expect(page).toHaveURL(/\/opportunities$/);
    await expect(
      page.getByRole("heading", { name: /Opportunity/i }).first()
    ).toBeVisible();
  });

  test("2. Profile creation and editing", async ({ page }) => {
    await page.goto("/profile");

    await page.getByPlaceholder("Jane Doe").fill("Ada Lovelace");
    await page.locator('input[type="date"]').fill("1999-05-15");
    await page.getByPlaceholder("US", { exact: true }).fill("US");
    await page
      .getByPlaceholder(/Full-Stack Engineering/i)
      .fill("Full-Stack Engineering, Distributed Systems, AI Agents");
    await page
      .getByPlaceholder(/Rust, TypeScript/i)
      .fill("Rust, TypeScript, Next.js, PostgreSQL");
    await page.getByPlaceholder("octocat").fill("adalovelace");
    await page
      .getByPlaceholder("https://janedoe.dev")
      .fill("https://adalovelace.dev");

    await page
      .getByRole("button", { name: /Save Competitor Profile/i })
      .click();

    await expect(
      page.getByText(/Competitor profile successfully saved/i).first()
    ).toBeVisible({ timeout: 15_000 });

    await page.reload();
    await expect(page.getByPlaceholder("Jane Doe")).toHaveValue(
      "Ada Lovelace"
    );
    await expect(page.getByPlaceholder("US", { exact: true })).toHaveValue("US");
  });

  test("3. Opportunity discovery and search", async ({ page }) => {
    await page.goto("/opportunities");

    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeVisible({
      timeout: 15_000,
    });

    const searchInput = page.getByPlaceholder(/Search/i).first();
    await searchInput.fill("Frankenstein");
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeVisible();

    await searchInput.fill("zzz_nonexistent_opportunity_999");
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeHidden({
      timeout: 10_000,
    });

    await searchInput.fill("");
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeVisible({
      timeout: 10_000,
    });

    await page
      .getByRole("link", { name: new RegExp(SEEDED_OPPORTUNITY_TITLE, "i") })
      .first()
      .click();
    await expect(page).toHaveURL(
      new RegExp(`/opportunities/(kiroween-2026|${SEEDED_OPPORTUNITY_ID})$`)
    );
  });

  test("4. Opportunity details and evidence", async ({ page }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    await expect(
      page.getByRole("heading", { name: SEEDED_OPPORTUNITY_TITLE })
    ).toBeVisible({ timeout: 15_000 });

    await expect(
      page.getByText("Kiroween 2026 Official Rules & Eligibility Guidelines")
    ).toBeVisible();
    await expect(
      page
        .locator("#evidence")
        .getByText(
          /Participants may compete individually or in teams of up to 4 members/i
        )
    ).toBeVisible();
  });

  test("5. Eligibility evaluation", async ({ page }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    const evalButton = page.getByRole("button", {
      name: /Evaluate My Eligibility|Re-evaluate Eligibility/i,
    });
    await expect(evalButton).toBeVisible({ timeout: 15_000 });
    await evalButton.click();

    await expect(
      page
        .getByText(/ELIGIBLE|CONDITIONAL|INELIGIBLE|NEEDS VERIFICATION/i)
        .first()
    ).toBeVisible({ timeout: 15_000 });
    await expect(
      page.getByRole("button", { name: /Re-evaluate Eligibility/i })
    ).toBeVisible();
    await expect(
      page
        .locator("#eligibility")
        .getByText(
          /Verified Fresh|No Evidence|Stale Evidence|Low Confidence|Invalid Source|Contradictory/i
        )
        .first()
    ).toBeVisible();
  });

  test("6. Explainable matching", async ({ page }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    const matchButton = page.getByRole("button", {
      name: /Calculate Opportunity Fit|Re-calculate Fit Score/i,
    });
    await expect(matchButton).toBeVisible({ timeout: 15_000 });
    await matchButton.click();

    await expect(
      page.getByRole("button", { name: /Re-calculate Fit Score/i })
    ).toBeVisible({ timeout: 15_000 });
    await expect(
      page.getByText(/Overall Fit|Compatibility|Skill/i).first()
    ).toBeVisible();
  });

  test("7. Strategy generation and deterministic fallback", async ({
    page,
  }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    const strategyButton = page.getByRole("button", {
      name: /Generate Project Strategy|Re-generate Strategy/i,
    });
    await expect(strategyButton).toBeVisible({ timeout: 15_000 });
    await strategyButton.click();

    await expect(
      page.getByRole("button", { name: /Re-generate Strategy/i })
    ).toBeVisible({ timeout: 20_000 });
    await expect(
      page.getByText(/deterministic/i).first()
    ).toBeVisible();
  });

  test("8. Saved opportunities toggle", async ({ page }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    const saveButton = page.getByRole("button", {
      name: /Save Opportunity|Saved in Workspace/i,
    });
    await expect(saveButton).toBeVisible({ timeout: 15_000 });
    const text = (await saveButton.textContent()) ?? "";
    if (/Save Opportunity/i.test(text)) {
      await saveButton.click();
      await expect(
        page.getByRole("button", { name: /Saved in Workspace/i })
      ).toBeVisible({ timeout: 10_000 });
    }

    await page.goto("/saved");
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeVisible({
      timeout: 15_000,
    });

    const removeButton = page
      .getByRole("button", { name: /Remove|Unsave/i })
      .first();
    await removeButton.click();
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeHidden({
      timeout: 10_000,
    });

    // Re-save so workspace remains populated for subsequent checks
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);
    await page.getByRole("button", { name: /Save Opportunity/i }).click();
    await expect(
      page.getByRole("button", { name: /Saved in Workspace/i })
    ).toBeVisible({ timeout: 10_000 });
  });

  test("9. Execution plan initialization and idempotency", async ({ page }) => {
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);

    const createPlanButton = page
      .getByRole("button", {
        name: /Create Execution Plan|Initialize Execution Workspace Now/i,
      })
      .first();
    await expect(createPlanButton).toBeVisible({ timeout: 15_000 });
    await createPlanButton.click();

    await page.waitForURL(/\/execution-plans\/[0-9a-f-]+$/i, {
      timeout: 20_000,
    });
    executionPlanUrl = page.url();

    // Verify idempotency: returning to the opportunity shows Open Execution Workspace
    await page.goto(`/opportunities/${SEEDED_OPPORTUNITY_ID}`);
    const openWorkspaceLink = page.getByRole("link", {
      name: /Open Execution Workspace/i,
    });
    await expect(openWorkspaceLink).toBeVisible({ timeout: 15_000 });
    await openWorkspaceLink.click();

    await expect(page).toHaveURL(executionPlanUrl);
  });

  test("10. Milestone/task progress and dashboard updates", async ({ page }) => {
    expect(executionPlanUrl).toMatch(/\/execution-plans\/[0-9a-f-]+$/i);
    await page.goto(executionPlanUrl);

    await expect(page.getByText(/Task Progress:/i)).toBeVisible({
      timeout: 15_000,
    });
    const initialTaskProgress = await page
      .getByText(/Task Progress:\s*\d+\s+of\s+\d+\s+completed/i)
      .textContent();

    // Change first task status select (has option value "COMPLETED" and "TODO")
    const firstTaskStatusSelect = page
      .locator("select")
      .filter({ has: page.locator('option[value="TODO"]') })
      .first();
    await firstTaskStatusSelect.selectOption("COMPLETED");

    await expect(
      page.getByText(/Task Progress:\s*[1-9]\d*\s+of\s+\d+\s+completed/i)
    ).toBeVisible({ timeout: 10_000 });
    const updatedTaskProgress = await page
      .getByText(/Task Progress:\s*\d+\s+of\s+\d+\s+completed/i)
      .textContent();
    expect(updatedTaskProgress).not.toEqual(initialTaskProgress);

    // Navigate to Dashboard and verify execution workspace summary reflects progress
    await page.goto("/");
    await expect(page.getByText(SEEDED_OPPORTUNITY_TITLE)).toBeVisible({
      timeout: 15_000,
    });
  });
});
