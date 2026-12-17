import { expect, test } from "@playwright/test";

test("given a typed premise when creating then the editable sheet opens and starts the scene", async ({
  page,
}) => {
  await page.goto("/#/playground");
  await page.getByLabel("Premissa", { exact: true }).fill("Uma taverna numa noite de chuva.");
  await page.getByLabel("Linhas de personagem").fill("Eu sou Lia: aprendiz\nBento: comerciante");
  await page.getByRole("button", { name: "Montar ficha pela premissa" }).click();

  await expect(page.getByRole("heading", { name: "Ficha da cena" })).toBeFocused();
  await expect(page.getByRole("row", { name: /Lia/ })).toContainText("jogador");
  await expect(page.getByText("Clima · 60%")).toBeVisible();
  await page.getByRole("button", { name: "Voltar e editar" }).click();
  await page.getByLabel("Clima").selectOption({ label: "limpo" });
  await page.getByRole("button", { name: "Revisar ficha" }).click();
  await page.getByRole("button", { name: "Começar cena" }).click();

  await expect(page).toHaveURL(/#\/scene$/);
  await expect(page.getByRole("heading", { name: "Cena", exact: true })).toBeVisible();
});
