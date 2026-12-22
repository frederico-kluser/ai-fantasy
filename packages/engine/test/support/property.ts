/** The same property can complete synchronously (v4) or return a promise (v5). */
import * as fc from "fast-check";

/** Let Vitest observe both the synchronous exception and the asynchronous rejection. */
export const assertProperty: <Values>(
  property: Parameters<typeof fc.assert<Values>>[0],
  params?: fc.Parameters<Values>,
) => void | Promise<void> = fc.assert;
