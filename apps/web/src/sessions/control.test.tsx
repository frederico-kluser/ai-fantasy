import { act, renderHook } from "@testing-library/react";
import { describe, expect, it, onTestFinished, vi } from "vitest";

import { aSetup, inProcessEngine, valueOf } from "../../test/support.ts";
import { useSceneRun } from "../scene/useSceneRun.ts";
import type { SceneLocation } from "./api.ts";

const SETUP = aSetup({
  player: null,
  positions: [
    { x: 1, y: 1 },
    { x: 2, y: 1 },
  ],
});

describe("saving a live scene", () => {
  it("given a resolved act when saving then the campaign and JSONL go to the local server in order", async () => {
    const engine = inProcessEngine();
    const review = valueOf(await engine.checkSetup(SETUP));
    const { result } = renderHook(() => useSceneRun(engine));
    await act(async () => {
      await result.current.start(SETUP, review);
    });
    await act(async () => {
      await result.current.step(null);
    });
    const requests = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response(null, { status: 204 }))
      .mockResolvedValueOnce(new Response(null, { status: 204 }));
    onTestFinished(() => {
      requests.mockRestore();
    });

    await act(async () => {
      await result.current.sessions.save("Conversa na taverna");
    });

    const scene = result.current.scene;
    const campaignPath = `/api/sessions/campaigns/${scene?.location.campaign ?? ""}`;
    expect(requests.mock.calls.map(([url, options]) => [url, options?.method])).toStrictEqual([
      [campaignPath, "PUT"],
      [`${campaignPath}/slices/1`, "PUT"],
    ]);
    expect(requests.mock.calls[0]?.[1]?.body).toContain("Conversa na taverna");
    expect(requests.mock.calls[1]?.[1]?.headers).toStrictEqual({
      "Content-Type": "application/x-ndjson",
    });
    expect(requests.mock.calls[1]?.[1]?.body).toContain('"presentation":');
    expect(scene?.location.saved).toBe(true);
  });

  it("given a saved slice when forking a replay point then only the new address is written", async () => {
    const engine = inProcessEngine();
    const review = valueOf(await engine.checkSetup(SETUP));
    const { result } = renderHook(() => useSceneRun(engine));
    await act(async () => {
      await result.current.start(SETUP, review);
    });
    await act(async () => {
      await result.current.step(null);
    });
    const archive = valueOf(await result.current.sessions.readArchive());
    const location: SceneLocation = {
      campaign: "conversa-teste",
      slice: "1",
      title: "Conversa da taverna",
      saved: true,
    };
    const requests = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValueOnce(new Response(archive.text))
      .mockResolvedValueOnce(new Response(null, { status: 204 }));
    onTestFinished(() => {
      requests.mockRestore();
    });
    await act(async () => {
      await result.current.sessions.load(location, "REPLAY");
    });
    await act(async () => {
      await result.current.sessions.moveReplay({ kind: "next" });
    });

    await act(async () => {
      await result.current.sessions.fork();
    });

    const branch = result.current.scene;
    expect(branch?.location.slice).toMatch(/^1-b-[0-9a-f]{8}$/);
    expect([branch?.lastStep, branch?.view.steps]).toStrictEqual([null, 1]);
    expect(requests.mock.calls.map(([url, options]) => [url, options?.method])).toStrictEqual([
      ["/api/sessions/campaigns/conversa-teste/slices/1", undefined],
      [`/api/sessions/campaigns/conversa-teste/slices/${branch?.location.slice ?? ""}`, "PUT"],
    ]);
  });
});
