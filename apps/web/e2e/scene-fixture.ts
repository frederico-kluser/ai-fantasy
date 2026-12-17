import type { Page } from "@playwright/test";

async function addCharacter(page: Page, archetype: string, name: string, card: string) {
  await page.getByLabel("Arquétipo do novo personagem").selectOption(archetype);
  await page.getByRole("button", { name: "Adicionar personagem" }).click();
  await page.getByRole("group", { name: card }).getByLabel("Nome", { exact: true }).fill(name);
}

/** Two named NPCs with stable seeds, next to each other on the map. */
export async function prepareTwoPeople(page: Page): Promise<void> {
  await page.goto("/#/playground");
  await page.getByLabel("Seed do elenco").fill("20261123");
  await page.getByLabel("Seed da cena").fill("7");
  await addCharacter(page, "caretaker", "Ana", "Personagem 1");
  await addCharacter(page, "rebel", "Bruno", "Personagem 2");
  await page.getByLabel("Posição de Ana").selectOption("1,1");
  await page.getByLabel("Posição de Bruno").selectOption("2,1");
}

/** Confirms the current playground and starts the scene. */
export async function startReviewedScene(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Revisar ficha" }).click();
  await page.getByRole("button", { name: "Começar cena" }).click();
}
