import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const BASE = "http://127.0.0.1:4173/viz-learner";

test.describe("Viz Learner smoke suite", () => {
  test("mobile home, subpath navigation, URL sync, docs primitives, and theme toggle", async ({
    page,
    context,
  }) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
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

    // No LeetCode category filter, and all live cards appear before planned cards
    await expect(page.getByRole("button", { name: "LeetCode" })).toHaveCount(0);
    const liveBeforePlanned = await page.evaluate(() => {
      const cards = [...document.querySelectorAll(".topic-card")];
      let seenPlanned = false;
      for (const card of cards) {
        if (card.classList.contains("topic-card-planned")) {
          seenPlanned = true;
        } else if (seenPlanned) {
          return false;
        }
      }
      return cards.length > 0 && seenPlanned;
    });
    expect(liveBeforePlanned).toBe(true);

    // Regression test for subpath 404 bug
    await page.getByRole("link", { name: /Sorting/i }).click();
    await expect(page).toHaveURL(/\/viz-learner\/topics\/sorting/);
    await expect(page.getByRole("heading", { name: "Bubble Sort" })).toBeVisible();

    // Default speed is 0.5× and cycling includes 0.25× (icon-only with dynamic aria-label)
    const speedBtn = page.locator(".dock-speed-btn");
    await expect(speedBtn).toHaveAttribute("aria-label", "Cycle playback speed, current 0.5×");
    await speedBtn.click(); // 1×
    await speedBtn.click(); // 2×
    await speedBtn.click(); // 4×
    await speedBtn.click(); // 0.25×
    await expect(speedBtn).toHaveAttribute("aria-label", "Cycle playback speed, current 0.25×");
    await speedBtn.click(); // back to 0.5×
    await expect(speedBtn).toHaveAttribute("aria-label", "Cycle playback speed, current 0.5×");

    // Synchronized Code card supports Rust, Java, and Python with syntax highlighting & icon-only copy
    const codeCard = page.locator(".code-card");
    await expect(codeCard).toBeVisible();
    await codeCard.getByRole("button", { name: "Java" }).click();
    await expect(codeCard).toContainText("boolean swapped");
    await codeCard.getByRole("button", { name: "Copy code" }).click();
    await expect(codeCard.locator(".copy-btn")).toHaveAttribute("aria-label", "Copied");
    await codeCard.getByRole("button", { name: "Python" }).click();
    await expect(codeCard).toContainText("swapped = False");
    await expect(
      await page.evaluate(() => localStorage.getItem("viz-learner-code-lang")),
    ).toBe("python");
    await codeCard.getByRole("button", { name: "Rust" }).click();
    await expect(codeCard).toContainText("let mut swapped");

    // Sound toggle enables Web Audio tones without runtime errors
    const soundButton = page.getByRole("button", { name: "Sound" });
    await soundButton.click();
    await expect(soundButton).toHaveAttribute("aria-pressed", "true");

    // Switch algorithm, step forward, verify URL query sync & hard reload fallback
    await page.getByRole("button", { name: "Quick", exact: true }).click();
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
    await expect(page.locator(".toc-card")).toHaveCount(25);
    await page.getByLabel("Search study guide").fill("proptest");
    await expect(page.locator(".toc-card")).not.toHaveCount(25);
    await expect.poll(() => page.locator(".toc-card").count()).toBeGreaterThan(0);
    await page.getByRole("button", { name: "Clear search" }).click();
    await expect(page.locator(".toc-card")).toHaveCount(25);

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
    await expect(page.locator(".copy-btn").first()).toHaveAttribute("aria-label", "Copied");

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

  test("a11y, mobile overflow, and CLS across live topics in both themes", async ({
    page,
  }) => {
    const routes = [
      "/",
      "/topics/sorting",
      "/topics/two-pointers",
      "/topics/graphs-trees",
      "/topics/dynamic-programming",
      "/topics/binary-search",
      "/topics/heaps",
      "/topics/monotonic-stack",
      "/topics/backtracking",
      "/topics/intervals",
      "/topics/linked-lists",
      "/topics/trie",
      "/topics/prefix-sums",
      "/docs",
    ];

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(`${BASE}/`, { waitUntil: "networkidle" });

    for (const theme of ["light", "dark"]) {
      await page.evaluate((t) => {
        window.localStorage.setItem("viz-learner-theme", t);
      }, theme);

      for (const route of routes) {
        await page.goto(`${BASE}${route}`, { waitUntil: "networkidle" });
        await expect(page.locator("html")).toHaveAttribute("data-theme", theme);

        const metrics = await page.evaluate(async () => {
          const overflow =
            document.documentElement.scrollWidth > window.innerWidth;
          let cls = 0;
          if (typeof PerformanceObserver === "function") {
            const entries = performance.getEntriesByType("layout-shift");
            for (const entry of entries) {
              if (!entry.hadRecentInput) cls += entry.value;
            }
          }
          let svgClipped = 0;
          for (const svg of document.querySelectorAll(".graph-svg")) {
            const sRect = svg.getBoundingClientRect();
            if (sRect.width === 0 || sRect.height === 0) continue;
            for (const rect of svg.querySelectorAll(".graph-node rect")) {
              const r = rect.getBoundingClientRect();
              if (
                r.left < sRect.left - 1 ||
                r.right > sRect.right + 1 ||
                r.top < sRect.top - 1 ||
                r.bottom > sRect.bottom + 1
              ) {
                svgClipped += 1;
              }
            }
          }
          return { overflow, cls, svgClipped };
        });

        expect(metrics.overflow, `overflow on ${route} (${theme})`).toBe(false);
        expect(metrics.svgClipped, `clipped SVG nodes on ${route} (${theme})`).toBe(0);
        expect(metrics.cls, `CLS on ${route} (${theme})`).toBeLessThanOrEqual(
          0.05,
        );

        const results = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa"])
          .analyze();
        const severe = results.violations.filter(
          (v) => v.impact === "critical" || v.impact === "serious",
        );
        expect(
          severe.map((v) => `${v.id}: ${v.help} (${v.nodes.length} nodes)`),
          `axe violations on ${route} (${theme})`,
        ).toEqual([]);

        if (theme === "light" && route.startsWith("/topics/")) {
          await expect(
            page.locator(".dock-speed-btn"),
            `default speed on ${route}`,
          ).toHaveAttribute("aria-label", "Cycle playback speed, current 0.5×");
          await expect(
            page.locator(".code-card"),
            `code card on ${route}`,
          ).toBeVisible();
          const minHeightsBad = await page.evaluate(() => {
            const selectors = [
              ".dock-btn",
              ".dock-speed-btn",
              ".copy-btn",
              ".stage-expand-btn",
              ".pill",
              ".chip",
              ".code-lang-btn",
              ".btn",
            ];
            const bad = [];
            for (const sel of selectors) {
              for (const el of document.querySelectorAll(sel)) {
                const r = el.getBoundingClientRect();
                if (r.width === 0 && r.height === 0) continue;
                if (r.height < 39.5) bad.push(`${sel}:${r.height.toFixed(1)}`);
              }
            }
            return bad;
          });
          expect(minHeightsBad, `button heights >=40px on ${route}`).toEqual([]);
          await page.getByRole("button", { name: "Next step" }).click();
          await expect(
            page.locator(".step-counter"),
            `step advance on ${route}`,
          ).toContainText("Step 2 /");
        }
      }
    }
  });

  test("all graph tabs render without SVG node clipping", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    const graphRoutes = [
      "/topics/graphs-trees",
      "/topics/heaps",
      "/topics/linked-lists",
      "/topics/backtracking",
      "/topics/trie",
    ];
    for (const route of graphRoutes) {
      await page.goto(`${BASE}${route}`, { waitUntil: "networkidle" });
      const tabs = page.locator('.pill-strip button[aria-pressed]');
      const count = await tabs.count();
      expect(count, `expected algorithm buttons on ${route}`).toBeGreaterThan(0);
      for (let i = 0; i < count; i++) {
        await tabs.nth(i).click();
        const clipped = await page.evaluate(() => {
          let bad = 0;
          for (const svg of document.querySelectorAll(".graph-svg")) {
            const sRect = svg.getBoundingClientRect();
            if (sRect.width === 0 || sRect.height === 0) continue;
            for (const rect of svg.querySelectorAll(".graph-node rect")) {
              const r = rect.getBoundingClientRect();
              if (
                r.left < sRect.left - 1 ||
                r.right > sRect.right + 1 ||
                r.top < sRect.top - 1 ||
                r.bottom > sRect.bottom + 1
              ) {
                bad += 1;
              }
            }
          }
          return bad;
        });
        expect(clipped, `clipped SVG nodes on ${route} tab ${i}`).toBe(0);
      }
    }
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

  test("docs term sheet, lifecycle steps, and annex", async ({ page }) => {
    const pageErrors = [];
    page.on("pageerror", (err) => pageErrors.push(err.message));

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(`${BASE}/docs/big-picture`, { waitUntil: "networkidle" });
    await expect(page.locator(".lifecycle-steps")).toBeVisible();
    await expect(page.locator(".lifecycle-step")).toHaveCount(5);

    const termTrigger = page.getByRole("button", { name: "WebAssembly" }).first();
    await termTrigger.click();
    await expect(page.getByRole("dialog", { name: "WebAssembly" })).toBeVisible();
    await expect(page.locator(".term-sheet-def")).toContainText("sandbox");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog", { name: "WebAssembly" })).toHaveCount(0);
    await expect(termTrigger).toBeFocused();

    // Re-open and close via icon-only Close button
    await termTrigger.click();
    await expect(page.getByRole("dialog", { name: "WebAssembly" })).toBeVisible();
    await page.getByRole("button", { name: "Close concept" }).click();
    await expect(page.getByRole("dialog", { name: "WebAssembly" })).toHaveCount(0);

    // Chapter tag links navigate to filtered /docs?q=
    const firstTag = page.locator(".cs-tag-link").first();
    await expect(firstTag).toBeVisible();
    await firstTag.click();
    await expect(page).toHaveURL(/\/viz-learner\/docs\?q=/);
    await expect.poll(() => page.locator(".toc-card").count()).toBeGreaterThan(0);

    await page.goto(`${BASE}/docs/annex`, { waitUntil: "networkidle" });
    await expect(
      page.getByRole("heading", { name: "Concept Index", exact: true }),
    ).toBeVisible();
    await page.getByLabel("Search concept index").fill("ownership");
    await expect(page.locator("#term-ownership")).toBeVisible();
    await expect(page.locator("#term-ownership")).toContainText("owns a value");
    await page.getByRole("button", { name: "Clear search" }).click();

    // Verify all icon-only controls on Annex/Docs meet >=40px height
    const docsHeightsBad = await page.evaluate(() => {
      const bad = [];
      for (const el of document.querySelectorAll(
        ".docs-search-clear, .term-sheet-close, .editor-icon-btn, .copy-btn, .editor-expand-bar",
      )) {
        const r = el.getBoundingClientRect();
        if (r.width === 0 && r.height === 0) continue;
        if (r.height < 39.5) bad.push(`${el.className}:${r.height.toFixed(1)}`);
      }
      return bad;
    });
    expect(docsHeightsBad, "docs control heights >=40px").toEqual([]);

    const annexOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    );
    expect(annexOverflow).toBe(true);
    expect(pageErrors).toEqual([]);
  });
});
