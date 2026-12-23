import { test, expect } from "@playwright/test";

const BASE = "http://127.0.0.1:4173/viz-learner";

test.describe("Viz Learner smoke suite", () => {
  test("mobile home, subpath navigation, URL sync, docs primitives, and theme toggle", async ({
    page,
  }) => {
    const consoleErrors = [];
    const pageErrors = [];
    page.on("console", (msg) => {
      if (msg.type() === "error") consoleErrors.push(msg.text());
    });
    page.on("pageerror", (err) => pageErrors.push(err.message));

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(`${BASE}/`, { waitUntil: "networkidle" });

    const homeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    );
    expect(homeOverflow).toBe(true);

    // Regression test for subpath 404 bug
    await page.getByRole("link", { name: /Sorting/i }).click();
    await expect(page).toHaveURL(/\/viz-learner\/topics\/sorting/);
    await expect(page.getByRole("heading", { name: "Bubble Sort" })).toBeVisible();

    // Sound toggle enables Web Audio tones without runtime errors
    const soundButton = page.getByRole("button", { name: "Sound" });
    await soundButton.click();
    await expect(soundButton).toHaveAttribute("aria-pressed", "true");

    // Switch algorithm, step forward, verify URL query sync & hard reload fallback
    await page.getByRole("tab", { name: "Quick" }).click();
    await expect(page.getByRole("heading", { name: "Quick Sort" })).toBeVisible();
    await page.getByRole("button", { name: "Next step" }).click();
    await page.getByRole("button", { name: "Next step" }).click();
    await expect(page).toHaveURL(/algo=quick/);
    await expect(page).toHaveURL(/step=2/);

    await page.reload({ waitUntil: "networkidle" });
    await expect(page.getByRole("heading", { name: "Quick Sort" })).toBeVisible();
    await expect(page.locator(".step-counter")).toContainText("Step 3 /");

    // Theme toggle switches data-theme and meta theme-color
    await page.getByRole("button", { name: /Switch to (dark|light) mode/i }).click();
    const theme = await page.evaluate(() =>
      document.documentElement.getAttribute("data-theme"),
    );
    const metaColor = await page.evaluate(() =>
      document.getElementById("theme-color-meta")?.getAttribute("content"),
    );
    expect(["light", "dark"]).toContain(theme);
    expect(metaColor).toBe(theme === "dark" ? "#0b0e14" : "#f8f9fa");

    // Navigate to Docs Study Guide TOC, test instant search, open Chapter 05 Primitives, test code editor & hard reload
    await page.getByRole("link", { name: "Docs" }).click();
    await expect(page).toHaveURL(/\/viz-learner\/docs/);
    await expect(page.getByRole("heading", { name: "Inside Viz Learner" })).toBeVisible();
    await expect(page.locator(".toc-card")).toHaveCount(14);
    await page.getByLabel("Search study guide").fill("proptest");
    await expect(page.locator(".toc-card")).not.toHaveCount(14);
    await expect.poll(() => page.locator(".toc-card").count()).toBeGreaterThan(0);
    await page.getByRole("button", { name: "Clear" }).click();
    await expect(page.locator(".toc-card")).toHaveCount(14);

    // Deep link from Sorting Algorithms chapter opens URL-synced state
    await page.locator('a[href$="/docs/sorting-algorithms"]').click();
    await expect(page).toHaveURL(/\/viz-learner\/docs\/sorting-algorithms/);
    await page.getByRole("link", { name: /Insertion on Nearly Sorted/i }).click();
    await expect(page).toHaveURL(/\/viz-learner\/topics\/sorting\?algo=insertion&preset=nearly-sorted/);
    await expect(page.getByRole("heading", { name: "Insertion Sort" })).toBeVisible();

    // Custom array input updates the stage bars without breaking slider state
    await page.getByLabel("Custom array values").fill("9, 1, 5, 5, 2");
    await page.getByRole("button", { name: "Apply" }).click();
    await expect(page.locator(".bar-rect")).toHaveCount(5);
    await expect(page.locator(".mini-slider")).toHaveValue("10");
    await page.getByRole("button", { name: "Clear" }).click();
    await expect(page.locator(".bar-rect")).toHaveCount(10);

    // Race Mode renders two side-by-side stages
    await page.getByRole("button", { name: "Race" }).click();
    await expect(page.locator(".sorting-svg")).toHaveCount(2);

    // Return to Docs Chapter 05 Primitives to verify diagrams and code editor
    await page.getByRole("link", { name: "Docs" }).click();
    await page.getByRole("link", { name: /Chapter 05/i }).click();
    await expect(page).toHaveURL(/\/viz-learner\/docs\/primitives/);
    await page.reload({ waitUntil: "networkidle" });
    await expect(
      page.getByRole("heading", { name: /Shared Primitives/i }),
    ).toBeVisible();
    await expect(page.locator(".graph-svg")).toBeVisible();
    await expect(page.locator(".strip-svg")).toBeVisible();
    await expect(page.locator(".editor-ln").first()).toBeVisible();

    // No raw backticks rendered in prose; inline code elements rendered cleanly
    const paragraphTexts = await page.locator(".docs-article p").allTextContents();
    expect(paragraphTexts.join(" ")).not.toContain("`");
    expect(await page.locator(".inline-code").count()).toBeGreaterThan(0);

    // Long code block starts collapsed and expands on click
    const firstExpandBar = page.locator(".editor-expand-bar").first();
    await expect(firstExpandBar).toContainText("Show all");
    await firstExpandBar.click();
    await expect(firstExpandBar).toContainText("Collapse code");

    await page.getByRole("button", { name: "Copy code" }).first().click();
    await expect(page.locator(".copy-btn").first()).toContainText("Copied");

    const docsOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    );
    expect(docsOverflow).toBe(true);

    // Filter out expected 404 console logs emitted by GitHub Pages SPA fallback simulation
    const fatalConsoleErrors = consoleErrors.filter(
      (msg) => !msg.includes("Failed to load resource: the server responded with a status of 404"),
    );
    expect(fatalConsoleErrors).toEqual([]);
    expect(pageErrors).toEqual([]);
  });

  test("race mode keeps a finished shorter stage in its final state", async ({
    page,
  }) => {
    await page.goto(
      `${BASE}/topics/sorting?algo=merge&algo2=bubble&race=1&preset=reversed&n=8&step=999`,
      { waitUntil: "networkidle" },
    );
    await expect(page.locator(".sorting-svg")).toHaveCount(2);
    await expect(page.locator(".finished-badge")).toHaveCount(2);

    const sortedStages = await page.evaluate(() =>
      [...document.querySelectorAll(".sorting-svg")].map((svg) => {
        const bars = [...svg.querySelectorAll(".bar-rect")]
          .map((el) => ({
            x: Number(el.getAttribute("x")),
            height: Number(el.getAttribute("height")),
          }))
          .sort((a, b) => a.x - b.x);
        return (
          bars.length > 0 &&
          bars.every((bar, i) => i === 0 || bar.height >= bars[i - 1].height)
        );
      }),
    );
    expect(sortedStages).toEqual([true, true]);
  });

  test("desktop layout and keyboard shortcuts", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto(`${BASE}/topics/sorting`, { waitUntil: "networkidle" });
    await expect(page.locator(".step-counter")).toContainText("Step 1 /");

    await page.keyboard.press("ArrowRight");
    await expect(page.locator(".step-counter")).toContainText("Step 2 /");
    await page.keyboard.press("ArrowLeft");
    await expect(page.locator(".step-counter")).toContainText("Step 1 /");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("r");
    await expect(page.locator(".step-counter")).toContainText("Step 1 /");
  });
});
