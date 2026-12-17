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

async function waitForPlayer(page: Page) {
  await prepare(page);
  await page.getByLabel("Personagem do jogador").selectOption("0");
  await start(page);
  await page.getByRole("button", { name: "Tomar a vez" }).click();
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
  await waitForPlayer(page);
  await page.getByRole("button", { name: "Usar menu de atos" }).click();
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

test("given confident and doubtful fake readings when sending then only the confident one goes straight to the engine", async ({
  page,
}) => {
  await waitForPlayer(page);
  await page.getByLabel("Sua fala").fill("Bom dia, Bruno!");
  await page.getByRole("button", { name: "Enviar fala" }).click();

  const transcript = page.getByRole("list", { name: "Transcrição" });
  await expect(transcript).toContainText("Bom dia, Bruno!");
  await page.getByRole("button", { name: "Tomar a vez" }).click();
  await page.getByLabel("Sua fala").fill("Como vai?");
  await page.getByRole("button", { name: "Enviar fala" }).click();

  await expect(page.getByText(/Entendido como/)).toBeVisible();
  await expect(transcript.getByRole("listitem")).toHaveCount(1);
  await page.getByRole("button", { name: "Corrigir no menu" }).click();
  await page.getByLabel("Tom", { exact: true }).selectOption("NEUTRAL");
  await page.getByRole("button", { name: "Enviar ato" }).click();
  await expect(transcript.getByRole("listitem")).toHaveCount(2);
  await expect(transcript.getByRole("listitem").nth(1)).toContainText("Estou ouvindo.");
});

test("given a missing key when sending a line then the act menu opens without advancing the scene", async ({
  page,
}) => {
  await page.route("**/api/som/player-line", (route) =>
    route.fulfill({
      status: 503,
      json: {
        error: {
          code: "AI_KEY_MISSING",
          message: "Configure a chave do OpenRouter e escolha o ato no menu.",
        },
      },
    }),
  );
  await waitForPlayer(page);

  await page.getByLabel("Sua fala").fill("Bom dia, Bruno.");
  await page.getByRole("button", { name: "Enviar fala" }).click();

  await expect(page.getByRole("alert")).toContainText("Configure a chave");
  await expect(page.getByRole("button", { name: "Enviar ato" })).toBeVisible();
  await expect(page.getByText("Tempo simulado 00:00")).toBeVisible();
  await expect(page.getByRole("list", { name: "Transcrição" }).getByRole("listitem")).toHaveCount(
    0,
  );
});

test("given a move without a destination when confirming then a passable tile supplies the cell", async ({
  page,
}) => {
  await page.route("**/api/som/player-line", (route) =>
    route.fulfill({
      json: {
        outcome: "READ",
        reading: {
          act: "MOVE",
          candidate: {
            act: "MOVE",
            tone: "NEUTRAL",
            targets: [],
            topic: { type: "NONE" },
            intensity: 3000,
            volume: "NORMAL",
            isFalse: false,
          },
          confidence: 9000,
          needsConfirmation: true,
          gaps: ["DESTINATION"],
          answers: {},
        },
        record: null,
      },
    }),
  );
  await waitForPlayer(page);
  await page.getByLabel("Sua fala").fill("Vou para ali.");
  await page.getByRole("button", { name: "Enviar fala" }).click();
  const confirm = page.getByRole("button", { name: "Confirmar fala" });
  await expect(confirm).toBeDisabled();

  await page.getByRole("button", { name: "Célula (1, 2)", exact: true }).click();
  await confirm.click();

  await expect(page.getByRole("list", { name: "Transcrição" }).getByRole("listitem")).toHaveCount(
    1,
  );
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
