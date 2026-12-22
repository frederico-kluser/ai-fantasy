import { describe, expect, it } from "vitest";
import { value } from "../../test/support/village.ts";
import {
  newsInput,
  newsSource,
  projectOk,
  recordNewsOk,
  residentReader,
} from "../../test/support/village-archive.ts";
import { AT, exchangeDecision } from "../../test/support/village-exchanges.ts";
import { itemAt } from "../domain/lookup.ts";
import { hashState } from "../session/hash.ts";
import { parseVillageArchive } from "./archive-schema.ts";

describe("perception boundaries of archived speech (DIL-01)", () => {
  it.each([
    { fragment: true, perspective: "FRAGMENT", allowed: ["COUNT", "FLAG"] },
    { fragment: false, perspective: "SEEN", allowed: ["COUNT"] },
  ])(
    "given a $perspective receipt when reopening archived speech then the act and ticks remain private",
    ({ fragment, perspective, allowed }) => {
      const { archive } = exchangeDecision(fragment).encounter;
      const hash = hashState(archive);
      const restored = value(parseVillageArchive(JSON.parse(JSON.stringify(archive))));
      const partial = projectOk(restored, residentReader(5), AT);
      const direct = projectOk(restored, residentReader(4), AT);
      expect(partial.news[0]?.perception.perspective).toBe(perspective);
      expect(partial.facts[0]?.fields.map((row) => row.attribute)).toEqual(allowed);
      expect(partial.news[0]?.claims.map((row) => row.attribute)).toEqual(allowed);
      expect(direct.facts[0]?.fields).toHaveLength(5);
      expect(direct.news[0]?.claims).toHaveLength(5);
      expect(hashState(restored)).toBe(hash);
    },
  );
  it("given a relay from a fragment when a direct listener gets it then their own access cannot unmask the original copy", () => {
    const { archive } = exchangeDecision().encounter;
    const fragment = itemAt(archive.news, 2);
    const forwarded = recordNewsOk(
      archive,
      newsInput({ source: newsSource(fragment.id), recipient: 4, receivedAt: AT + 1 }),
    );
    const direct = projectOk(forwarded.archive, residentReader(4), AT + 1);
    expect(direct.news[0]?.claims).toHaveLength(5);
    expect(direct.news[1]?.claims.map((row) => row.attribute)).toEqual(["COUNT", "FLAG"]);
  });
});
