import { describe, expect, it } from "vitest";

import { logText, noInputs, recordSession, withLine } from "../../test/support/session.ts";
import { parseSessionLog } from "./log.ts";

describe("parseSessionLog (overview §8)", () => {
  it("given a recorded log when loading its text then it reads back as recorded", () => {
    const session = recordSession(noInputs(3));

    expect(parseSessionLog(logText(session))).toStrictEqual({ ok: true, value: session.log });
  });

  it.each([
    ["not JSON", 1, "{header"],
    ["a header of another format", 1, '{"kind":"header","formatVersion":2}'],
    ["a line of an unknown kind", 3, '{"kind":"note","step":0}'],
    ["a draw without its record", 4, '{"kind":"draw","step":0}'],
  ])(
    "given a malformed log line (%s) when loading then it is rejected with the line number",
    (_case, line, text) => {
      const malformed = withLine(logText(recordSession(noInputs(2))), line, text);

      expect(parseSessionLog(malformed)).toMatchObject({
        ok: false,
        error: { code: "MALFORMED_LINE", line },
      });
    },
  );
});
