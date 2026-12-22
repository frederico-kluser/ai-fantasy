import { expect, it } from "vitest";
import { checkContactCases } from "./village-contacts.ts";

it("given five founding cuts when comparing each resident then every contact decision matches the full scan", () => {
  const report = checkContactCases();
  expect(report).toMatchObject([
    { name: "QUIET", decisions: 100, pairs: 0 },
    { name: "FAIR", decisions: 100, pairs: 1770 },
    { name: "DENSE", decisions: 100, pairs: 4950 },
    { name: "CANCELLED", decisions: 100, pairs: 1 },
    { name: "RETURN", decisions: 100, pairs: 3 },
  ]);
});
