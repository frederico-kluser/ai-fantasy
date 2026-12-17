import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

import { inProcessEngine, SEEDS } from "../../../test/support.ts";
import { PlaygroundPage } from "../PlaygroundPage.tsx";

const DRAFT = {
  place: "social_interior",
  naturalTag: null,
  weather: "rain",
  startMinute: 1200,
  player: null,
  cast: { characters: [{ archetype: "merchant", identity: { name: "Lia" } }] },
  lowConfidence: [{ id: "weather", confidence: 6000 }],
};

afterEach(() => vi.unstubAllGlobals());

it("given a suggestion with 6000 bp when reviewing then the field is marked and editable", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn().mockResolvedValue(Response.json({ outcome: "DRAFT", draft: DRAFT, records: [] })),
  );
  render(<PlaygroundPage engine={inProcessEngine()} seeds={SEEDS} />);
  fireEvent.change(screen.getByLabelText("Premissa"), { target: { value: "Cai uma chuva." } });
  fireEvent.click(screen.getByRole("button", { name: "Montar ficha pela premissa" }));

  const marked = await screen.findByText("Clima · 60%");
  fireEvent.click(screen.getByRole("button", { name: "Voltar e editar" }));

  expect({
    element: marked.tagName,
    field: screen.getByLabelText<HTMLSelectElement>("Clima").value,
  }).toEqual({ element: "MARK", field: "rain" });
});
