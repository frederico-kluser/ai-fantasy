import { expect, test, type Page } from "@playwright/test";

import { prepareTwoPeople, startReviewedScene } from "./scene-fixture.ts";

async function finishScene(page: Page) {
  await prepareTwoPeople(page);
  await page
    .getByRole("group", { name: "Personagem 1" })
    .getByLabel("Estado do dia")
    .selectOption("hungry");
  await page.getByLabel("Posição de Ana").selectOption("7,10");
  await page.getByLabel("Posição de Bruno").selectOption("8,10");
  await startReviewedScene(page);
  await page.getByLabel("Velocidade").selectOption("fast");
  await page.getByRole("button", { name: "Reproduzir automaticamente" }).click();
  await expect(page.getByText(/Fatia encerrada/)).toBeVisible({ timeout: 25_000 });
}

test("given a finished scene when recording ratings then the panel updates and the saved slice opens blind", async ({
  page,
}) => {
  await finishScene(page);
  await page.getByRole("link", { name: "Sessões" }).click();
  await page.getByLabel("Nome da campanha").fill("Rodada de avaliação");
  await page.getByRole("button", { name: "Salvar fatia atual" }).click();
  await expect(page.getByRole("region", { name: "Rodada de avaliação" })).toBeVisible();

  await page.getByRole("link", { name: "Avaliação" }).click();
  await page.getByRole("checkbox", { name: "Modo cego" }).check();
  await page.getByLabel("Soa natural?").selectOption("5");
  await page.getByLabel("Parece gente?").selectOption("4");
  await page.getByLabel("Combina com o personagem e a cena?").selectOption("true");
  await page.getByLabel("Cita um fato inventado ou desconhecido?").selectOption("false");
  await page.getByRole("button", { name: "Registrar notas da fala" }).click();
  await page.getByLabel("A cena foi interessante?").selectOption("3");
  await page.getByLabel("As consequências fizeram sentido?").selectOption("2");
  await page.getByRole("button", { name: "Registrar notas da cena" }).click();

  const metrics = page.getByRole("region", { name: "Métricas" });
  await expect(metrics.getByText("Soa natural").locator("..")).toContainText("5");
  await expect(metrics.getByText("Suspeitas na validação")).toHaveCount(0);
  await expect(metrics.getByRole("link", { name: "Exportar métricas" })).toHaveCount(0);
  await page.route(
    "**/api/sessions/campaigns/*/slices/*",
    (route) =>
      route.fulfill({
        status: 409,
        json: { error: { code: "SESSION_BUSY", message: "A fatia está em uso." } },
      }),
    { times: 1 },
  );
  await page.getByRole("button", { name: "Salvar avaliação" }).click();
  await expect(page.getByRole("alert")).toContainText("A fatia está em uso.");
  const pending = Promise.withResolvers<undefined>();
  await page.route("**/api/sessions/campaigns/*/slices/*", async (route) => {
    await pending.promise;
    await route.continue();
  });
  await page.getByRole("button", { name: "Salvar avaliação" }).click();
  await expect(page.getByRole("checkbox", { name: "Modo cego" }))
    .toBeDisabled()
    .finally(() => {
      pending.resolve(undefined);
    });
  await expect(page.getByText("Avaliação salva.")).toBeVisible();
  await page.getByText("Campanhas gravadas", { exact: true }).click();
  await page.getByRole("checkbox", { name: "Rodada de avaliação" }).check();
  await expect(metrics.getByText("Soa natural").locator("..")).toContainText("5");
  await expect(metrics.getByText("Suspeitas na validação")).toHaveCount(0);
  await page.getByRole("link", { name: "Sessões" }).click();
  await page.reload();
  await page
    .getByRole("region", { name: "Rodada de avaliação" })
    .getByRole("button", { name: "Carregar fatia 1" })
    .click();
  await expect(page.getByRole("button", { name: "Abrir inspetor" })).toBeDisabled();
  await page.getByRole("link", { name: "Avaliação" }).click();
  await expect(metrics.getByText("Soa natural").locator("..")).toContainText("5");
});

test("given a slice with further turns when reviewing the recorded part then the scene rubric is available", async ({
  page,
}) => {
  await prepareTwoPeople(page);
  await startReviewedScene(page);
  await page.getByRole("button", { name: "Dar um passo" }).click();
  await page.getByRole("link", { name: "Avaliação" }).click();

  await expect(page.getByLabel("A cena foi interessante?")).toBeVisible();
});
