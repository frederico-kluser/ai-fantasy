import { serializeSessionLog, startSession } from "@ai-fantasy/engine";
import { fireEvent, render, renderHook, screen, within } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

import { aSetup, inProcessEngine, valueOf } from "../../test/support.ts";
import { PRESETS } from "../engine/presets.ts";
import { useSceneRun } from "../scene/useSceneRun.ts";
import { EvaluationPage } from "./EvaluationPage.tsx";
import { summarize } from "./metrics.ts";
import { MetricsPanel } from "./MetricsPanel.tsx";
import { blankRatings } from "./ratings.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

function ratedArchive(natural = 5): string {
  const { seeds, cast, place, weather, startMinute } = aSetup();
  const { log } = valueOf(startSession(PRESETS, { seeds, cast, place, weather, startMinute }));
  const evaluation = {
    ...blankRatings(),
    scene: { interest: 4, consequences: 3 },
    lines: [{ id: "act-0", natural, human: 4, coherent: true, invented: false, comment: "" }],
  };
  return serializeSessionLog({ ...log, header: { ...log.header, presentation: { evaluation } } });
}

it("given saved ratings when choosing their campaign then the aggregate includes those observations", async () => {
  const fetch = vi
    .fn<typeof globalThis.fetch>()
    .mockResolvedValueOnce(Response.json({ campaigns: [{ id: "round", sliceIds: ["1"] }] }))
    .mockResolvedValueOnce(Response.json({ formatVersion: 1, title: "Rodada" }))
    .mockResolvedValueOnce(new Response(ratedArchive()));
  vi.stubGlobal("fetch", fetch);
  const { result } = renderHook(() => useSceneRun(inProcessEngine()));
  render(<EvaluationPage run={result.current} />);
  fireEvent.click(await screen.findByText("Campanhas gravadas"));
  fireEvent.click(screen.getByRole("checkbox", { name: "Rodada" }));

  const metrics = await screen.findByRole("region", { name: "Métricas" });
  expect((await within(metrics).findByText("5", { exact: true })).tagName).toBe("DD");
});

it("given two saved campaigns when choosing the full set then the panel weighs both slices", async () => {
  const fetch = vi
    .fn<typeof globalThis.fetch>()
    .mockResolvedValueOnce(
      Response.json({
        campaigns: [
          { id: "first", sliceIds: ["1"] },
          { id: "second", sliceIds: ["1"] },
        ],
      }),
    )
    .mockResolvedValueOnce(Response.json({ formatVersion: 1, title: "Primeira cena" }))
    .mockResolvedValueOnce(Response.json({ formatVersion: 1, title: "Segunda cena" }))
    .mockResolvedValueOnce(new Response(ratedArchive(5)))
    .mockResolvedValueOnce(new Response(ratedArchive(1)));
  vi.stubGlobal("fetch", fetch);
  const { result } = renderHook(() => useSceneRun(inProcessEngine()));
  render(<EvaluationPage run={result.current} />);

  fireEvent.click(await screen.findByText("Campanhas gravadas"));
  fireEvent.click(screen.getByRole("button", { name: "Selecionar todas" }));

  const region = await screen.findByRole("region", { name: "Métricas" });
  expect(within(region).getByText("Soa natural").parentElement?.textContent).toBe("Soa natural3");
  expect(within(region).getByText("Fatias").parentElement?.textContent).toBe("Fatias2");
});

it("given a local benchmark sample when measuring the engine then the panel shows its millisecond results", async () => {
  const response = Response.json({ characters: 8, steps: 200, meanMs: 9, p95Ms: 14 });
  vi.stubGlobal("fetch", vi.fn<typeof fetch>().mockResolvedValue(response));
  render(<MetricsPanel totals={summarize([])} />);

  fireEvent.click(screen.getByRole("button", { name: "Medir passo com 8 personagens" }));

  expect((await screen.findByRole("status")).textContent).toContain("Média de 9 ms e p95 de 14 ms");
});
