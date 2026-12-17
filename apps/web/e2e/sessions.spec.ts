import { expect, test } from "@playwright/test";

import { prepareTwoPeople, startReviewedScene } from "./scene-fixture.ts";

test("given a saved slice when replaying after reload then the final hash matches and a fork keeps both slices", async ({
  page,
}) => {
  await prepareTwoPeople(page);
  await startReviewedScene(page);
  await page.getByRole("button", { name: "Dar um passo" }).click();
  await page.getByRole("button", { name: "Dar um passo" }).click();
  await page.getByText("Passo 2", { exact: true }).waitFor();
  const hash = await page.getByLabel("Hash do estado").textContent();
  const transcript = page.getByRole("list", { name: "Transcrição" }).getByRole("listitem");
  const lines = await transcript.allTextContents();
  expect(lines.length).toBeGreaterThan(0);
  await page.getByRole("link", { name: "Sessões" }).click();
  await page.getByLabel("Nome da campanha").fill("Campanha de replay");
  const campaign = page.getByRole("region", { name: "Campanha de replay", exact: true });
  const replay = campaign.getByRole("button", { name: "Reproduzir fatia 1", exact: true });

  await page.getByRole("button", { name: "Salvar fatia atual" }).click();
  await expect(replay).toBeVisible();
  await page.reload();
  const replayRequests: string[] = [];
  page.on("request", (request) => replayRequests.push(new URL(request.url()).pathname));
  await replay.click();
  await expect(page.getByText("Passo 0", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Avançar replay" }).click();
  await page.getByRole("button", { name: "Avançar replay" }).click();

  await expect(page.getByLabel("Hash do estado")).toHaveText(hash ?? "");
  await expect(transcript).toHaveText(lines);
  expect(replayRequests).not.toContain("/api/text/render");
  await page.getByRole("button", { name: "Ramificar deste passo" }).click();
  await expect(page.getByRole("group", { name: "Reproduzir gravação" })).toHaveCount(0);
  await page.getByRole("link", { name: "Sessões" }).click();
  await expect(
    campaign.getByRole("list", { name: "Fatias gravadas" }).getByRole("listitem"),
  ).toHaveCount(2);
});

test("given a finished slice when continuing after 72 hours then the cast is back in a new slice", async ({
  page,
}) => {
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
  await expect(page.getByRole("status")).toContainText("Fatia encerrada", { timeout: 20_000 });

  await page.getByRole("button", { name: "Continuar campanha" }).click();
  await page.getByLabel("Horas de intervalo").fill("72");
  await page.getByRole("button", { name: "Começar próxima fatia" }).click();

  const cast = page.getByRole("list", { name: "Personagens na grade" });
  await expect(cast).toContainText("Ana");
  await expect(cast).toContainText("Bruno");
  await expect(page.getByText("Tempo simulado 00:00")).toBeVisible();
});
