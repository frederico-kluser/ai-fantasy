import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { expect, it, onTestFinished, vi } from "vitest";

import { SOCIAL_DECISION_PROFILE } from "../../apps/server/src/config.ts";
import { Secret } from "../../apps/server/src/secret.ts";
import { runSocialDecisionCollection, type CollectionIo } from "./social-decision-collection.ts";

function fakeCatalog() {
  return Promise.resolve(
    Response.json({
      data: [
        {
          id: SOCIAL_DECISION_PROFILE.model,
          canonical_slug: SOCIAL_DECISION_PROFILE.revisions[0],
          pricing: { prompt: "0.0000001", completion: "0" },
        },
      ],
    }),
  );
}

function preview(reserveUsd: number) {
  return {
    code: 0,
    stdout: JSON.stringify({
      ok: true,
      data: { wouldRefuse: [], estimate: { requests: 58, usdHigh: 0.02, reserveUsd } },
    }),
  };
}

async function fixture() {
  const folder = await mkdtemp(join(tmpdir(), "ai-fantasy-decisions-"));
  onTestFinished(() => rm(folder, { recursive: true }));
  const options = {
    executable: "mock-prompt-builder",
    folder,
    dataset: "development",
    budgetUsd: 0.125,
  } as const;
  const secret = new Secret("provider-test-value");
  return { options, secret, folder };
}

it("given the approved estimate when invoking the tool then it runs after a matching dry run", async () => {
  const { options, secret, folder } = await fixture();
  const run = vi
    .fn<NonNullable<CollectionIo["run"]>>()
    .mockResolvedValueOnce(preview(0.04))
    .mockResolvedValueOnce({ code: 0, stdout: "done" });
  await runSocialDecisionCollection(options, secret, { fetchCatalog: fakeCatalog, run });
  expect(run.mock.calls.map(([, args]) => args.includes("--dry-run"))).toEqual([true, false]);
  expect(run.mock.calls[1]?.[2].OPENROUTER_API_KEY).not.toBe("provider-test-value");
  expect(await readFile(join(folder, "run.ndjson"), "utf8")).toBe("done");
});

it("given a preflight over budget when collecting then only the dry run executes", async () => {
  const { options, secret } = await fixture();
  const run = vi.fn<NonNullable<CollectionIo["run"]>>().mockResolvedValueOnce(preview(1));
  await expect(
    runSocialDecisionCollection(options, secret, { fetchCatalog: fakeCatalog, run }),
  ).rejects.toThrow("preflight");
  expect(run).toHaveBeenCalledTimes(1);
});
