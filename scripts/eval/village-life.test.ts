import { describe, expect, it } from "vitest";

import { observeLifeCourse } from "./village-life.ts";

describe("village life course scenario (VID-01)", () => {
  it("given exact, approximate and undated residents when observing then birthdays, uncertainty and absent dates behave as specified", () => {
    const observation = observeLifeCourse();

    expect(observation).toMatchObject({
      residents: 3,
      encounter: {
        transitions: 1,
        stage: "ADULT",
        care: "NONE",
      },
      approximate: {
        ageYears: 40,
        ageCertainty: "APPROXIMATE",
        transitionCertainty: "APPROXIMATE",
      },
      unknown: {
        ageYears: null,
        events: 0,
        stage: "ADULT",
        transitions: 0,
      },
      partitionParity: true,
      canonicalRoundTrip: true,
    });
    expect(observation.encounter.events.map(({ kind }) => kind)).toEqual([
      "BIRTHDAY",
      "TRANSITION",
    ]);
    expect(observation.encounter.events.map(({ instant }) => instant)).toEqual([
      31_536_000, 31_536_000,
    ]);
  });

  it("given the same synthetic life course twice when observing then every field, the transitions and the hash are identical", () => {
    expect(observeLifeCourse()).toEqual(observeLifeCourse());
  });
});
