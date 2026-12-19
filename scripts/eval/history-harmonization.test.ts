import assert from "node:assert/strict";

import { describe, expect, it } from "vitest";

import {
  applyObservationMask,
  canonicalAgeBand,
  canonicalPlace,
  convertMoney,
  numericValue,
  type ConversionResult,
} from "./history-convert.ts";
import {
  CONVERTER_VERSIONS,
  HISTORY_SOURCES,
  HISTORY_VARIABLES,
  SCALE_BLOCKS,
  type HarmonizationManifest,
  type RawObservation,
} from "./history-model.ts";
import {
  partitionGroups,
  readHarmonizationManifest,
  validateHarmonizationManifest,
} from "./history-validate.ts";

const ROOT = process.cwd();
const manifest = readHarmonizationManifest(ROOT);

function valueOf<T, Original>(result: ConversionResult<T, Original>): T {
  assert(result.ok, "expected conversion to succeed");
  return result.value;
}

function exampleObservation(id: string): RawObservation {
  const found = manifest.examples.observations.find((entry) => entry.id === id);
  assert(found !== undefined, `missing example observation ${id}`);
  return found;
}

function exampleMoney(id: string) {
  const found = manifest.examples.money.find((entry) => entry.id === id);
  assert(found !== undefined, `missing example money ${id}`);
  return found;
}

function cloneManifest(): HarmonizationManifest {
  return structuredClone(manifest);
}

describe("historical harmonization manifest (HIS-02)", () => {
  it("given the published manifest when validating it then every catalogued variable has a mask and the three blocks keep their reserves sealed", () => {
    const validated = validateHarmonizationManifest(manifest);

    expect(validated.activeRules).toBe(false);
    expect(validated.calibration).toBe("not-run");
    expect(validated.converters).toStrictEqual(Object.values(CONVERTER_VERSIONS));
    expect(validated.variableMasks.map(({ variableId }) => variableId).toSorted()).toStrictEqual(
      [...HISTORY_VARIABLES].toSorted(),
    );
    expect(validated.sourceMasks.map(({ sourceId }) => sourceId).toSorted()).toStrictEqual(
      [...HISTORY_SOURCES].toSorted(),
    );
    expect(validated.blocks.map(({ scale }) => scale)).toStrictEqual([...SCALE_BLOCKS]);
    expect(
      validated.blocks.map(
        ({ partitions }) => partitions.find(({ role }) => role === "reserve")?.sealed,
      ),
    ).toStrictEqual([true, true, true]);
  });

  it("given money in another currency when converting it then the conversion is refused and the original value is preserved", () => {
    const input = exampleMoney("ex-money-libras");

    expect(
      convertMoney(input, [...manifest.deflators, ...manifest.examples.deflators], {
        currency: "BRL",
        priceBase: "nominal 2024",
      }),
    ).toMatchObject({ ok: false, error: { code: "INCOMPARABLE_CURRENCY", original: input } });
  });

  it("given a documented synthetic deflator when converting the same currency then the value adopts the target base and keeps the origin", () => {
    const input = exampleMoney("ex-money-sintetico");
    const result = valueOf(
      convertMoney(input, manifest.examples.deflators, {
        currency: "SINT",
        priceBase: "real-1900",
      }),
    );

    expect(result.converted).toStrictEqual({
      amount: 150,
      currency: "SINT",
      priceBase: "real-1900",
    });
    expect(result.origin).toStrictEqual(input);
    expect(result.deflator).toMatchObject({
      id: "ex-deflator-1900",
      version: "1",
      numerator: 3,
      denominator: 2,
    });
    expect(result.transform).toStrictEqual({
      id: "money-deflator",
      version: "1",
      input: "100 SINT nominal-1900",
      output: "150 SINT real-1900",
    });
  });

  it("given two names of the same region when canonicalizing them then both resolve to one canonical name and keep the origin", () => {
    const first = valueOf(canonicalPlace(manifest, "Vale do Ribeira"));
    const second = valueOf(canonicalPlace(manifest, "Vale do Ribeira paulista"));

    expect({
      first: first.canonical,
      firstOriginal: first.original,
      second: second.canonical,
      secondOriginal: second.original,
    }).toStrictEqual({
      first: "vale-do-ribeira",
      firstOriginal: "Vale do Ribeira",
      second: "vale-do-ribeira",
      secondOriginal: "Vale do Ribeira paulista",
    });
    expect(first.transform).toStrictEqual({
      id: "region-alias",
      version: "1",
      input: "Vale do Ribeira",
      output: "vale-do-ribeira",
    });
  });

  it("given an undocumented region name when canonicalizing it then it is refused instead of being merged silently", () => {
    const name = "Nenhures";

    expect(canonicalPlace(manifest, name)).toMatchObject({
      ok: false,
      error: { code: "UNMAPPED_PLACE", original: name },
    });
  });

  it("given a gap observation and an observed zero when masking them then the gap stays null and the zero stays numeric zero", () => {
    const gapInput = exampleObservation("ex-gap");
    const zeroInput = exampleObservation("ex-zero");
    const gap = valueOf(applyObservationMask(manifest, gapInput));
    const zero = valueOf(applyObservationMask(manifest, zeroInput));

    expect({
      gapValue: gap.value,
      gapAbsence: gap.absence,
      zeroValue: zero.value,
      zeroAbsence: zero.absence,
    }).toStrictEqual({
      gapValue: null,
      gapAbsence: "gap",
      zeroValue: 0,
      zeroAbsence: "observed-zero",
    });
    expect({
      source: gap.origin.sourceId,
      version: gap.origin.sourceVersion,
      unit: gap.origin.unit,
      exposure: gap.origin.exposure,
      rights: gap.origin.usageRights,
      missing: gap.origin.missingType,
      zeroExposure: zero.exposure,
      zeroRights: zero.origin.usageRights,
    }).toStrictEqual({
      source: "S-02",
      version: gapInput.sourceVersion,
      unit: "fogo/domicílio",
      exposure: null,
      rights: ["P4"],
      missing: "gap",
      zeroExposure: 1200,
      zeroRights: ["P4"],
    });
  });

  it("given a gap observation carrying numeric zero when masking it then the input is refused", () => {
    const forged = { ...exampleObservation("ex-gap"), value: 0 };

    expect(applyObservationMask(manifest, forged)).toMatchObject({
      ok: false,
      error: { code: "INCONSISTENT_OBSERVATION", original: forged },
    });
  });

  it("given a masked gap and a masked zero when reading their numeric values then the gap is refused and the zero yields zero", () => {
    const gap = valueOf(applyObservationMask(manifest, exampleObservation("ex-gap")));
    const zero = valueOf(applyObservationMask(manifest, exampleObservation("ex-zero")));

    expect(numericValue(gap)).toMatchObject({
      ok: false,
      error: { code: "ABSENCE_NOT_VALUE", original: { value: null, absence: "gap" } },
    });
    expect(valueOf(numericValue(zero))).toBe(0);
  });

  it("given an incompatible category when masking it then the missing type and exclusion reasons stay recoverable", () => {
    const excluded = valueOf(applyObservationMask(manifest, exampleObservation("ex-incompatible")));

    expect(excluded.value).toBeNull();
    expect(excluded.absence).toBe("incompatible-universe");
    expect(excluded.origin.exclusionReason).toBe("pessoas escravizadas não são ativos de riqueza");
    expect(excluded.mask.exclusions.map(({ reason }) => reason)).toContain(
      "Pessoas escravizadas arroladas como bens não são ativos de riqueza.",
    );
  });

  it("given the same observation when masking it twice then the output repeats and carries the converter versions", () => {
    const input = exampleObservation("ex-zero");
    const first = valueOf(applyObservationMask(manifest, input));
    const second = valueOf(applyObservationMask(manifest, input));

    expect(second).toStrictEqual(first);
    expect(first.transforms).toStrictEqual([
      {
        id: "region-alias",
        version: "1",
        input: "Vale do Ribeira",
        output: "vale-do-ribeira",
      },
      { id: "observation-mask", version: "1", input: "POP-16", output: "observed-zero" },
    ]);
  });

  it("given a canonical age band when harmonizing it then it maps to the exact band and keeps the source band", () => {
    const result = valueOf(canonicalAgeBand(manifest, { min: 15, max: 19 }));

    expect(result.bandId).toBe("15-19");
    expect(result.original).toStrictEqual({ min: 15, max: 19 });
    expect(result.transform).toStrictEqual({
      id: "age-band",
      version: "1",
      input: "15-19",
      output: "15-19",
    });
  });

  it("given a source age band outside the canonical cuts when harmonizing it then the series is broken", () => {
    const band = { min: 15, max: 24 };

    expect(canonicalAgeBand(manifest, band)).toMatchObject({
      ok: false,
      error: { code: "AGE_BAND_BREAK", original: band },
    });
  });

  it("given a family of correlated histories split between calibration and the reserve of another scale when validating then it is refused", () => {
    const leakedManifest = cloneManifest();
    const victim = leakedManifest.groups.find(
      ({ id }) => id === "village-inventarios-iguape-xiririca",
    );
    assert(victim !== undefined, "missing village example group");
    leakedManifest.groups.push({
      ...victim,
      id: "leak-village-into-nation-reserve",
      block: "nation",
      partition: "reserve",
      sources: ["S-02"],
      places: ["brasil"],
      periodIds: ["S-02-1872-08-01"],
      variables: ["POP-01"],
      derivatives: [],
    });

    expect(() => validateHarmonizationManifest(leakedManifest)).toThrow(
      /família inventarios-iguape-xiririca.*aparece em mais de uma partição/,
    );
  });

  it("given an edition of the same sample split into another partition when validating then it is refused", () => {
    const splitManifest = cloneManifest();
    const victim = splitManifest.groups.find(({ id }) => id === "nation-pop72");
    assert(victim !== undefined, "missing Pop-72 example group");
    splitManifest.groups.push({
      ...victim,
      id: "split-pop72-edition",
      family: "pop72-outra-edicao",
      partition: "validation",
      variables: ["POP-01"],
    });

    expect(() => validateHarmonizationManifest(splitManifest)).toThrow(
      /amostra S-02-pop72.*aparece em mais de uma partição/,
    );
  });

  it("given the published manifest when reading a partition then calibration returns its group and the reserve is refused as sealed", () => {
    expect(partitionGroups(manifest, "village", "calibration").map(({ id }) => id)).toStrictEqual([
      "village-inventarios-iguape-xiririca",
    ]);
    expect(() => partitionGroups(manifest, "village", "reserve")).toThrow(/selada/);
    expect(() => partitionGroups(manifest, "nation", "reserve")).toThrow(/selada/);
  });
});
