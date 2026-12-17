import { expect, test } from "@playwright/test";

import { prepareTwoPeople, startReviewedScene } from "./scene-fixture.ts";

test("given a forced turn draw when advancing then the inspector shows the force and Bruno acts", async ({
  page,
}) => {
  await prepareTwoPeople(page);
  await startReviewedScene(page);
  await page.getByRole("button", { name: "Abrir inspetor" }).click();
  await page.getByLabel("Finalidade do sorteio").fill("TURN_ACTOR");
  await page.getByLabel("Resultado forçado").fill("1");

  await page.getByRole("button", { name: "Forçar sorteio e avançar" }).click();

  const draw = page
    .getByRole("table", { name: "Sorteios do passo" })
    .getByRole("row", { name: /TURN_ACTOR/ });
  await expect(draw).toContainText("Forçado");
  await expect(page.getByRole("list", { name: "Transcrição" })).toContainText("Bruno");
});
