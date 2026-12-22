/** An offline, aggregate-only browser surface. The reader never receives a cycle or a command. */
import { hashState } from "@ai-fantasy/engine";
import { chromium, type Browser, type Page } from "@playwright/test";
import type { AnnualSample } from "./pilot-year.ts";

export async function startViewer() {
  const start = performance.now();
  const browser = await chromium.launch({ channel: "chromium", headless: true });
  return { browser, launchMs: performance.now() - start, version: browser.version() };
}

function surface(sample: AnnualSample) {
  const { turns, operations, encounters, meals, deaths, end } = sample.proof;
  const { state } = sample.frames[1].state;
  const values: [string, number][] = [
    ["Dia", state.day],
    ["Moradores", state.people.length],
    ["Mortes", deaths],
    ["Pessoas-dia", turns],
    ["Operações", operations],
    ["Encontros", encounters],
    ["Compras", meals],
  ];
  const rows = values.map(([name, value]) => `<tr><th>${name}</th><td>${value}</td></tr>`).join("");
  return `<!doctype html><html lang="pt-BR"><title>Vila</title><main><h1>Revisão fechada</h1><output>${end.hash}</output><table>${rows}</table></main></html>`;
}

async function paint(page: Page, sample: AnnualSample) {
  const start = performance.now();
  await page.setContent(surface(sample));
  await page.evaluate(
    "new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))",
  );
  const renderMs = performance.now() - start;
  const hash = await page.locator("output").innerText();
  const turns = await page.locator("td").nth(3).innerText();
  if (hash !== sample.proof.end.hash || turns !== String(sample.proof.turns))
    throw new Error("VIEW");
  return { renderMs, readMs: performance.now() - start - renderMs };
}

/** Create a new page and context per pair in an already running browser. */
export async function inspectPilot(browser: Browser, sample: AnnualSample) {
  const start = performance.now();
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, offline: true });
  const openMs = performance.now() - start;
  const work = await paint(page, sample).finally(() => page.close());
  const wallMs = performance.now() - start;
  if (hashState(sample.frames[1].state.state) !== sample.proof.end.hash)
    throw new Error("OBSERVER");
  return { openMs, ...work, wallMs };
}
