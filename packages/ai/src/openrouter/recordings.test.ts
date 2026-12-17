import { describe, expect, it } from "vitest";

import { RECORDINGS, replay } from "../../test/recordings.ts";

describe("recorded replies of the decisions route (ai-integration §4.2, build log decision 9)", () => {
  it("given the recordings folder when loading it then it holds the 5 lines in English and in Portuguese", () => {
    expect(RECORDINGS.map((recording) => recording.name)).toHaveLength(10);
  });

  it.each(RECORDINGS)(
    "given the real reply $name when replaying it then the answers pass the closed validation",
    async (recording) => {
      const answers = await replay(recording);

      expect(answers).toMatchObject({ ok: true });
    },
  );
});
