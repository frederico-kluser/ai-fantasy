import { describe, expect, it } from "vitest";

import { blankRatings, inspectionLocked } from "./ratings.ts";

describe("blind ratings", () => {
  it("given blind mode and an unrated spoken line when asking for inspection then it is locked", () => {
    const ratings = { ...blankRatings(), blind: true, scene: { interest: 4, consequences: 5 } };
    expect(inspectionLocked(ratings, ["act-1"], true)).toBe(true);
  });

  it("given a completed rubric when asking for inspection then blind mode allows it", () => {
    const ratings = {
      ...blankRatings(),
      blind: true,
      scene: { interest: 4, consequences: 5 },
      lines: [{ id: "act-1", natural: 4, human: 3, coherent: true, invented: false, comment: "" }],
    } as const;
    expect(inspectionLocked(ratings, ["act-1"], true)).toBe(false);
  });
});
