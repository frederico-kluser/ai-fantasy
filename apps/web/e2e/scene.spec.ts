import { expect, test, type Page } from "@playwright/test";

async function addCharacter(page: Page, archetype: string, name: string, card: string) {
  await page.getByLabel("Arquétipo do novo personagem").selectOption(archetype);
  await page.getByRole("button", { name: "Adicionar personagem" }).click();
  await page.getByRole("group", { name: card }).getByLabel("Nome", { exact: true }).fill(name);
}

async function prepare(page: Page) {
  await page.goto("/#/playground");
  await page.getByLabel("Seed do elenco").fill("20261123");
  await page.getByLabel("Seed da cena").fill("7");
  await addCharacter(page, "caretaker", "Ana", "Personagem 1");
  await addCharacter(page, "rebel", "Bruno", "Personagem 2");
  await page.getByLabel("Posição de Ana").selectOption("1,1");
  await page.getByLabel("Posição de Bruno").selectOption("2,1");
}

async function start(page: Page) {
  await page.getByRole("button", { name: "Revisar ficha" }).click();
  await page.getByRole("button", { name: "Começar cena" }).click();
}

test("given a review sheet when starting then the scene opens with the chosen cast", async ({
  page,
}) => {
  await prepare(page);
  await start(page);

  const cast = page.getByRole("list", { name: "Personagens na grade" });
  await expect(cast).toContainText("Ana (1, 1)");
  await expect(cast).toContainText("Bruno (2, 1)");
});

test("given a manual player when submitting a question then the next step voices the NPC reply", async ({
  page,
}) => {
  await prepare(page);
  await page.getByLabel("Personagem do jogador").selectOption("0");
  await start(page);
  await page.getByRole("button", { name: "Tomar a vez" }).click();
  await page.getByLabel("Ato", { exact: true }).selectOption("ASK");
  await page.getByLabel("Alvo", { exact: true }).selectOption("1");
  await page.getByLabel("Tópico", { exact: true }).selectOption({ label: "Pessoa: Bruno" });
  await page.getByRole("button", { name: "Enviar ato" }).click();

  await page.getByRole("button", { name: "Dar um passo" }).click();

  const transcript = page.getByRole("list", { name: "Transcrição" });
  await expect(transcript.getByRole("listitem").nth(0)).toContainText("Ana");
  await expect(transcript.getByRole("listitem").nth(1)).toContainText("Bruno");
  const reply = transcript.getByRole("listitem").nth(1);
  await expect(reply).toContainText("Estou ouvindo.");
  await expect(reply).toContainText("Inclina a cabeça.");
});

test("given a scene with only NPCs when playing automatically then the farewell remains after the NPC leaves", async ({
  page,
}) => {
  await prepare(page);
  await page
    .getByRole("group", { name: "Personagem 1" })
    .getByLabel("Estado do dia")
    .selectOption("hungry");
  await page.getByLabel("Posição de Ana").selectOption("7,10");
  await page.getByLabel("Posição de Bruno").selectOption("8,10");
  await start(page);
  await page.getByLabel("Velocidade").selectOption("fast");

  await page.getByRole("button", { name: "Reproduzir automaticamente" }).click();

  await expect(page.getByRole("status")).toContainText("Fatia encerrada", { timeout: 30_000 });
  await expect(page.getByRole("list", { name: "Personagens na grade" })).not.toContainText("Ana");
  await expect(page.getByRole("list", { name: "Transcrição" })).toContainText("Ana saiu da cena");
});
