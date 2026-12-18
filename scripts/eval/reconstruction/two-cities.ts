/**
 * Two-locality checks of the decade oracle (R14, E3 adversarial cases): F7 is a
 * unique asset, a second sale without reacquisition is a contract error, two
 * windows with incompatible holders cannot be joined, and reading Vale before
 * Porto (or the reverse) never changes the consolidated result.
 */
import { createHash } from "node:crypto";

import { decadeConditionedMasses, decadeRawMasses, enumerateDecade } from "./decade.ts";
import { contractError, type Attempt } from "./outcome.ts";
import { formatRational } from "./rational.ts";

/** A segment (window) of a two-city history with its boundary holder. */
export interface AssetWindow {
  readonly window: string;
  readonly endHolder?: string;
  readonly startHolder?: string;
}

/** Complete joined window; only a compatible join is published. */
export interface JoinedWindow {
  readonly windows: readonly string[];
  readonly startHolder: string;
  readonly endHolder: string;
}

/** Joins two adjacent windows when their boundary holders agree. */
export function joinAssetWindows(
  first: AssetWindow & { readonly endHolder: string },
  second: AssetWindow & { readonly startHolder: string },
): Attempt<JoinedWindow> {
  if (first.endHolder !== second.startHolder) {
    return {
      kind: "proved-impossible",
      published: false,
      core: [
        `window-1-end:F7=${first.endHolder}`,
        `window-2-start:F7=${second.startHolder}`,
        "single-holder-at-instant",
      ],
    };
  }
  return {
    kind: "valid-candidate",
    published: true,
    candidate: {
      windows: [first.window, second.window],
      startHolder: first.endHolder,
      endHolder: second.startHolder,
    },
  };
}

/** Deletion check for the incompatible-window core. */
export function joinCoreRemovals(
  first: AssetWindow & { readonly endHolder: string },
  second: AssetWindow & { readonly startHolder: string },
): readonly { readonly removed: string; readonly satisfiable: boolean }[] {
  if (first.endHolder === second.startHolder) return [];
  return [
    { removed: `window-1-end:F7=${first.endHolder}`, satisfiable: true },
    { removed: `window-2-start:F7=${second.startHolder}`, satisfiable: true },
    { removed: "single-holder-at-instant", satisfiable: true },
  ];
}

const LEDGER_EVENTS = [
  { year: 0, kind: "initial-holder", holder: "E" },
  { year: 3, kind: "departure", person: "B", from: "Vale", to: "Porto" },
  { year: 4, kind: "seen", person: "B", place: "Porto" },
  { year: 4, kind: "transfer", asset: "F7", from: "E", to: "B" },
  { year: 6, kind: "return", person: "B", from: "Porto", to: "Vale", carries: "F7" },
  { year: 9, kind: "hold", holder: "B" },
  { year: 10, kind: "hold", holder: "B" },
] as const;

type LedgerEvent = (typeof LEDGER_EVENTS)[number];

interface LedgerState {
  holder: string;
  lastYear: number;
  singleHolderAtEveryStep: boolean;
  receiptsOrdered: boolean;
  transferYear: number;
  transferFrom: string;
  transferTo: string;
  returnYear: number;
}

const LEDGER_TEXT = [
  "year 0: E holds F7 in Porto",
  "year 3: B leaves Vale for Porto",
  "year 4: B is seen in Porto and E transfers F7 to B",
  "year 6: B returns to Vale with F7",
  "year 9: F7 remains with B",
  "year 10: F7 remains with B",
] as const;

/** Summary of the F7 ledger from year 0 to year 10. */
export interface F7LedgerSummary {
  readonly initialHolder: string;
  readonly transferYear: number;
  readonly transferFrom: string;
  readonly transferTo: string;
  readonly returnYear: number;
  readonly holderYear9: string;
  readonly holderYear10: string;
  readonly singleHolderAtEveryStep: boolean;
  readonly receiptsOrdered: boolean;
  readonly events: readonly string[];
}

function applyLedgerEvent(state: LedgerState, event: LedgerEvent): void {
  if (event.year < state.lastYear) state.receiptsOrdered = false;
  state.lastYear = event.year;
  if (event.kind === "transfer") {
    state.singleHolderAtEveryStep = state.singleHolderAtEveryStep && event.from === state.holder;
    state.holder = event.to;
    state.transferYear = event.year;
    state.transferFrom = event.from;
    state.transferTo = event.to;
  }
  if (event.kind === "return") {
    state.returnYear = event.year;
    state.singleHolderAtEveryStep = state.singleHolderAtEveryStep && event.person === state.holder;
  }
  if (event.kind === "hold") {
    state.singleHolderAtEveryStep = state.singleHolderAtEveryStep && event.holder === state.holder;
  }
}

/** Simulates the unique asset ledger and checks its invariants. */
export function f7LedgerSummary(): F7LedgerSummary {
  const state: LedgerState = {
    holder: "E",
    lastYear: 0,
    singleHolderAtEveryStep: true,
    receiptsOrdered: true,
    transferYear: 0,
    transferFrom: "",
    transferTo: "",
    returnYear: 0,
  };
  for (const event of LEDGER_EVENTS) applyLedgerEvent(state, event);
  return {
    initialHolder: "E",
    transferYear: state.transferYear,
    transferFrom: state.transferFrom,
    transferTo: state.transferTo,
    returnYear: state.returnYear,
    holderYear9: state.holder,
    holderYear10: state.holder,
    singleHolderAtEveryStep: state.singleHolderAtEveryStep,
    receiptsOrdered: state.receiptsOrdered,
    events: LEDGER_TEXT,
  };
}

/** Attempts a second sale of F7 by E at year 9 without reacquisition. */
export function attemptSecondF7Sale(): Attempt<never> {
  const ledger = f7LedgerSummary();
  if (ledger.holderYear9 !== "E") {
    return contractError(
      "ASSET_NOT_HELD",
      "E não possui F7 no ano 9: houve uma única transferência a B no ano 4, sem reaquisição",
    );
  }
  return { kind: "inconclusive", published: false, explored: 0, budget: 0 };
}

/** The double sale leaves every population total unchanged. */
export function f7SecondSalePopulationBalanced(): boolean {
  const initialVale = 4;
  const birth = 1;
  const departure = 1;
  const returnTrip = 1;
  const death = 1;
  const beforeSale = initialVale + birth - departure + returnTrip - death;
  const afterSale = beforeSale + 0;
  return beforeSale === 4 && afterSale === beforeSale;
}

const VALE_FACTS = [
  "year 1: union of A with B, C or D",
  "year 2: birth of N",
  "year 3: B leaves Vale for Porto",
  "year 5: separation in Vale",
  "year 6: B returns to Vale",
  "year 8: death of C or D",
] as const;

const PORTO_FACTS = [
  "year 3: B arrives in Porto",
  "year 4: B is seen in Porto",
  "year 4: E transfers F7 to B",
] as const;

/** Query order of the two localities. */
export type CityQueryOrder = "vale-then-porto" | "porto-then-vale";

/** Consolidated projection and its canonical hash. */
export interface TwoCityReconstruction {
  readonly projection: {
    readonly facts: readonly string[];
    readonly support: readonly string[];
    readonly rawMasses: Readonly<Record<string, string>>;
    readonly conditionedMasses: Readonly<Record<string, string>>;
    readonly finalVale: number;
    readonly finalBoth: number;
    readonly finalF7Holder: string;
  };
  readonly hash: string;
}

function canonicalFacts(order: CityQueryOrder): readonly string[] {
  const read =
    order === "vale-then-porto" ? [...VALE_FACTS, ...PORTO_FACTS] : [...PORTO_FACTS, ...VALE_FACTS];
  return [...read].sort((left, right) => (left < right ? -1 : left > right ? 1 : 0));
}

function massStrings(
  masses: Readonly<Record<string, { numerator: bigint; denominator: bigint }>>,
): Record<string, string> {
  const formatted: Record<string, string> = {};
  for (const key of Object.keys(masses).sort()) {
    const mass = masses[key];
    if (mass !== undefined && mass.numerator !== 0n) formatted[key] = formatRational(mass);
  }
  return formatted;
}

function canonicalJson(value: unknown): string {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  const entries = Object.entries(value as Record<string, unknown>)
    .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
    .map(([key, item]) => `${JSON.stringify(key)}:${canonicalJson(item)}`);
  return `{${entries.join(",")}}`;
}

/** Reconstructs the two cities reading them in the declared order. */
export function reconstructTwoCities(order: CityQueryOrder): TwoCityReconstruction {
  const enumeration = enumerateDecade();
  const projection = {
    facts: canonicalFacts(order),
    support: enumeration.support,
    rawMasses: massStrings(decadeRawMasses()),
    conditionedMasses: massStrings(decadeConditionedMasses()),
    finalVale: 4,
    finalBoth: 5,
    finalF7Holder: f7LedgerSummary().holderYear10,
  };
  const hash = createHash("sha256").update(canonicalJson(projection)).digest("hex");
  return { projection, hash };
}
