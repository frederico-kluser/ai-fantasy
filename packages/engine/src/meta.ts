/** Name of the engine: the Hermeneutic Core (docs/product.md §1). */
export const ENGINE_NAME = "Hermeneutic Core";

/**
 * Version of the engine rules, written in the header of every session log
 * (overview §8): a replay refuses a log of another version, since the same
 * inputs would no longer give the same hashes. A change that alters a golden
 * transcript or a recorded session bumps the MINOR part.
 */
export const ENGINE_VERSION = "0.11.0";
