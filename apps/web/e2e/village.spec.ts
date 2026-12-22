import { expect, test, type Page } from "@playwright/test";
import { prepareTwoPeople, startReviewedScene } from "./scene-fixture.ts";

async function enter(page: Page, name: string) {
  const button = page.getByRole("button", { name, exact: true });
  await expect(button).toBeEnabled();
  await button.press("Enter");
}

async function heldRevision(page: Page) {
  const reached = Promise.withResolvers<true>();
  const allowed = Promise.withResolvers<true>();
  await page.route(
    "**/api/village/campaigns/*/revisions",
    async (route) => {
      reached.resolve(true);
      await allowed.promise;
      await route.continue();
    },
    { times: 1 },
  );
  return {
    pending: reached.promise,
    release: () => {
      allowed.resolve(true);
    },
  };
}

test("given no key when stopping in flight then the confirmed date is the only progress and the target can resume", async ({
  page,
  request,
}) => {
  expect(await (await request.get("/api/health")).json()).toMatchObject({ aiKeyConfigured: false });
  const requests: string[] = [];
  page.on("request", (req) => requests.push(req.url()));
  await page.goto("/#/village");
  await page.getByLabel("Tema", { exact: true }).selectOption("light");
  await enter(page, "Criar vila");
  const date = page.getByLabel("Última data confirmada");
  await expect(date).toHaveText("01/01/0001");
  const first = await heldRevision(page);
  await enter(page, "Avançar");
  await first.pending;
  await expect(date).toHaveText("01/01/0001");
  await enter(page, "Pausar avanço");
  first.release();
  await expect(date).toHaveText("01/04/0001");
  await expect(page.getByText("Avanço pausado.", { exact: true })).toBeVisible();
  const second = await heldRevision(page);
  await enter(page, "Retomar avanço");
  await second.pending;
  await enter(page, "Cancelar avanço");
  second.release();
  await expect(date).toHaveText("30/06/0001");
  await expect(page.getByText("Avanço cancelado.", { exact: true })).toBeVisible();
  await page.reload();
  await enter(page, "Reabrir última vila");
  await expect(date).toHaveText("30/06/0001");
  await enter(page, "Retomar avanço");
  await expect(date).toHaveText("01/01/0002");
  await expect(page.getByRole("progressbar", { name: "Progresso confirmado" })).toHaveAttribute(
    "value",
    "365",
  );
  expect(requests.filter((url) => url.includes("/api/ai/"))).toEqual([]);
});

test("given a dark mobile viewport when freezing the panel then the saved clock advances and the view catches up without a write", async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto("/#/village");
  await page.getByLabel("Tema", { exact: true }).selectOption("dark");
  await page.getByLabel("Moradores", { exact: true }).fill("300");
  await page.getByLabel("Semente", { exact: true }).fill("713");
  await enter(page, "Criar vila");
  const calendar = page.getByRole("region", { name: "Calendário da vila" });
  await expect(calendar).toBeFocused();
  await expect(page.getByLabel("Última data confirmada")).toBeInViewport();
  await page.keyboard.press("Tab");
  await expect(page.getByLabel("Data de destino")).toBeFocused();
  await enter(page, "Pausar painel");
  const input = page.getByLabel("Data de destino");
  await input.fill("31/02/0001");
  await enter(page, "Avançar");
  await expect(page.getByRole("alert")).toContainText("data");
  await input.fill("02/01/0001");
  await enter(page, "Avançar");
  await expect(page.getByLabel("Última data confirmada")).toHaveText("02/01/0001");
  await expect(page.getByLabel("Data do painel")).toHaveText("01/01/0001");
  await enter(page, "Atualizar painel");
  await expect(page.getByLabel("Data do painel")).toHaveText("02/01/0001");
  await expect(page.getByLabel("Revisão confirmada")).toHaveText("2");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
});

test("given another active mode when reopening the village then keyboard navigation preserves the conversation", async ({
  page,
}) => {
  await page.goto("/#/village");
  await enter(page, "Criar vila");
  await expect(page.getByLabel("Última data confirmada")).toHaveText("01/01/0001");
  await prepareTwoPeople(page);
  await startReviewedScene(page);
  const hash = page.getByLabel("Hash do estado");
  await expect(hash).toBeVisible();
  const before = await hash.textContent();
  await page.getByRole("link", { name: "Vila", exact: true }).press("Enter");
  await enter(page, "Reabrir última vila");
  await expect(page.getByLabel("Última data confirmada")).toHaveText("01/01/0001");
  await page.getByRole("link", { name: "Cena", exact: true }).press("Enter");
  await expect(hash).toHaveText(before ?? "");
});
