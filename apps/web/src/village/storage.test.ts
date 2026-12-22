import { afterEach, expect, it, vi } from "vitest";

import { fixture } from "../../test/village.ts";

import { villageArchive } from "./storage.ts";

afterEach(() => vi.unstubAllGlobals());

it("given an exact publication receipt when retrieving its block then the calendar can restore it", async () => {
  const { head, block, receipt, chain } = await fixture();
  const fetch = vi
    .fn()
    .mockResolvedValueOnce(Response.json(block))
    .mockResolvedValueOnce(Response.json(receipt))
    .mockResolvedValueOnce(Response.json(head))
    .mockResolvedValueOnce(Response.json(block))
    .mockResolvedValueOnce(Response.json(chain));
  vi.stubGlobal("fetch", fetch);
  expect(await villageArchive.save(block)).toEqual({ ok: true, value: true });
  expect(await villageArchive.read(133)).toEqual({ ok: true, value: block });
  expect(fetch).toHaveBeenNthCalledWith(
    2,
    "/api/village/campaigns/133/revisions",
    expect.objectContaining({
      body: JSON.stringify({ expectedRevision: 0, blocks: [block.digest] }),
    }),
  );
});

it("given a different confirmed revision when publishing then its receipt is refused", async () => {
  const { block, receipt } = await fixture();
  vi.stubGlobal(
    "fetch",
    vi
      .fn()
      .mockResolvedValueOnce(Response.json(block))
      .mockResolvedValueOnce(Response.json({ ...receipt, revision: 2 })),
  );
  expect(await villageArchive.save(block)).toEqual({ ok: false, error: "DAMAGED" });
});

it("given a changed payload when reading then the point in storage remains untrusted", async () => {
  const { head, block } = await fixture();
  vi.stubGlobal(
    "fetch",
    vi
      .fn()
      .mockResolvedValueOnce(Response.json(head))
      .mockResolvedValueOnce(Response.json({ ...block, payload: "{}" })),
  );
  expect(await villageArchive.read(133)).toEqual({ ok: false, error: "DAMAGED" });
});

it.each([
  [404, "NOT_FOUND"],
  [409, "CONFLICT"],
  [500, "OFFLINE"],
] as const)(
  "given HTTP %i when recovering then no date is published with %s",
  async (status, error) => {
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response(null, { status })));
    expect(await villageArchive.read(133)).toEqual({ ok: false, error });
  },
);

it("given an intact head and block when a manifest is missing then an incomplete archive cannot reopen", async () => {
  const { head, block } = await fixture();
  vi.stubGlobal(
    "fetch",
    vi
      .fn()
      .mockResolvedValueOnce(Response.json(head))
      .mockResolvedValueOnce(Response.json(block))
      .mockResolvedValueOnce(new Response(null, { status: 500 })),
  );
  expect(await villageArchive.read(133)).toEqual({ ok: false, error: "OFFLINE" });
});
