import { describe, expect, it } from "vitest";

import { observeVillageEpisodes } from "./village-episodes.ts";

describe("village episodes in a local encounter (PSI-01)", () => {
  it("given a whisper before a third resident arrives when revisiting it then only the original listener remembers it", () => {
    const observation = observeVillageEpisodes();

    expect(observation.whisper).toEqual({
      listenerDetails: 5,
      entrantEpisodes: 0,
      weakFidelity: 2500,
      weakDetails: 0,
    });
    expect(observation.initialArchive).toBe(observation.finalArchive);
    expect(observation.initialHistory).toBe(observation.reopenedHistory);
  });
});
