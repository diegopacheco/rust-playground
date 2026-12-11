import { expect, test } from "@playwright/test";

test("the overview shows both projects with tests per type so the team sees quality at a glance", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Backend (Rust)" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Admin UI (TypeScript)" })).toBeVisible();
  const backendTests = page.getByRole("table", { name: "Backend (Rust) tests by type" });
  await expect(backendTests.getByRole("row", { name: /Property based/ })).toContainText("all passed");
});

test("a team member opens the backend unit tests from the overview and finds a pricing test by name", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("table", { name: "Backend (Rust) tests by type" }).getByRole("link", { name: "Unit" }).click();
  await page.getByRole("searchbox", { name: "Search tests" }).fill("first_half_kilo");
  await expect(page.getByRole("table", { name: "Test cases" })).toContainText("the_first_half_kilo_costs_only_the_zone_base");
});

test("the coverage page lists backend source files so untested files can be found", async ({ page }) => {
  await page.goto("/coverage?project=backend");
  await expect(page.getByRole("table", { name: "Coverage per file" })).toContainText("src/shipping/quote.rs");
});

test("the complexity page of the admin ui shows the gate result so a complex component is caught", async ({ page }) => {
  await page.goto("/complexity?project=frontend");
  await expect(page.getByText("Over gate (15)")).toBeVisible();
  await expect(page.getByText("gate passed")).toBeVisible();
});
