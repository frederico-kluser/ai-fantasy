import { describe, expect, it } from "vitest";

import { aSetup, errorOf, inProcessEngine, valueOf } from "../../test/support.ts";

describe("scene session actions", () => {
  it("given a bad archive when loading then the active session is kept", async () => {
    const engine = inProcessEngine();
    await engine.startScene(aSetup());
    const first = valueOf(await engine.stepScene(null));
    const failed = errorOf(
      await engine.manageScene({ kind: "load", text: "{}\n", mode: "REPLAY" }),
    );

    const next = valueOf(await engine.stepScene(null));

    expect([failed.code, next.view.steps]).toStrictEqual(["SESSION_REJECTED", first.view.steps + 1]);
  });
});
