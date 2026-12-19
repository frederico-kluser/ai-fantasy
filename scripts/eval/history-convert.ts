/**
 * Versioned converters of HIS-02: regions, age bands, money and the
 * observation mask. Each conversion is pure, keeps the original input and
 * records the converter id and version; a missing label never becomes zero.
 */
import {
  CONVERTER_VERSIONS,
  moneyValueSchema,
  observationIssue,
  rawObservationSchema,
  type AbsenceType,
  type Deflator,
  type HarmonizationManifest,
  type MoneyValue,
  type RawObservation,
} from "./history-model.ts";
import type {
  ConversionResult,
  ConvertedMoney,
  MaskedObservation,
  MoneyTarget,
  ResolvedMask,
  ResolvedPlace,
  TransformStep,
} from "./history-contract.ts";

export type {
  ConversionError,
  ConversionResult,
  MaskedObservation,
  ResolvedMask,
  TransformStep,
} from "./history-contract.ts";

interface Refusal {
  readonly code: string;
  readonly message: string;
}

function versionOf(id: string): string {
  const converter = CONVERTER_VERSIONS.find((entry) => entry.id === id);
  if (converter === undefined) {
    throw new Error(
      `Erro: conversor ${id} sem versão — Solução: registre a versão em CONVERTER_VERSIONS.`,
    );
  }
  return converter.version;
}

function failure<T, Original>(
  code: string,
  message: string,
  original: Original,
): ConversionResult<T, Original> {
  return { ok: false, error: { code, message, original } };
}

/**
 * Resolves a documented place name to its canonical region, preserving the
 * original name. An undocumented name is refused, never aggregated silently.
 */
export function canonicalPlace(
  manifest: HarmonizationManifest,
  place: string,
): ConversionResult<ResolvedPlace, string> {
  const alias = manifest.placeAliases.find(
    (entry) => entry.canonical === place || entry.names.includes(place),
  );
  if (alias === undefined) {
    return failure(
      "UNMAPPED_PLACE",
      "nome de região sem correspondência documentada não pode ser agregado em silêncio",
      place,
    );
  }
  return {
    ok: true,
    value: {
      canonical: alias.canonical,
      original: place,
      transform: {
        id: "region-alias",
        version: versionOf("region-alias"),
        input: place,
        output: alias.canonical,
      },
    },
  };
}

/**
 * Maps a source age band only when its cut is exactly one canonical band; a
 * different cut breaks the series instead of being split or shifted.
 */
export function canonicalAgeBand(
  manifest: HarmonizationManifest,
  band: { readonly min: number; readonly max: number | null },
): ConversionResult<
  {
    readonly bandId: string;
    readonly original: { readonly min: number; readonly max: number | null };
    readonly transform: TransformStep;
  },
  { readonly min: number; readonly max: number | null }
> {
  const canonical = manifest.ageBands.find(
    (entry) => entry.min === band.min && entry.max === band.max,
  );
  if (canonical === undefined) {
    return failure(
      "AGE_BAND_BREAK",
      "a faixa etária da fonte não coincide com uma faixa canônica; a série é quebrada",
      band,
    );
  }
  return {
    ok: true,
    value: {
      bandId: canonical.id,
      original: band,
      transform: {
        id: "age-band",
        version: versionOf("age-band"),
        input: `${String(band.min)}-${band.max === null ? "+" : String(band.max)}`,
        output: canonical.id,
      },
    },
  };
}

function matchingDeflator(
  money: MoneyValue,
  target: MoneyTarget,
  deflators: readonly Deflator[],
): Deflator | null {
  return (
    deflators.find(
      (entry) =>
        entry.currency === money.currency &&
        entry.fromPriceBase === money.priceBase &&
        entry.toPriceBase === target.priceBase,
    ) ?? null
  );
}

function currencyProblem(money: MoneyValue, target: MoneyTarget): Refusal | null {
  if (money.currency === target.currency) return null;
  return {
    code: "INCOMPARABLE_CURRENCY",
    message:
      "moedas diferentes só se comparam com tabela documentada; o valor nominal original permanece",
  };
}

function deflatorProblem(
  money: MoneyValue,
  target: MoneyTarget,
  deflator: Deflator | null,
): Refusal | null {
  if (money.priceBase === target.priceBase || deflator !== null) return null;
  return {
    code: "NO_DEFLATOR",
    message: "não há deflator documentado para a moeda e a base de preços pedidas",
  };
}

function convertedMoney(
  money: MoneyValue,
  target: MoneyTarget,
  deflator: Deflator | null,
): ConvertedMoney {
  const amount =
    deflator === null ? money.amount : (money.amount * deflator.numerator) / deflator.denominator;
  return {
    converted: { amount, currency: money.currency, priceBase: target.priceBase },
    origin: money,
    deflator,
    transform: {
      id: "money-deflator",
      version: versionOf("money-deflator"),
      input: `${String(money.amount)} ${money.currency} ${money.priceBase}`,
      output: `${String(amount)} ${money.currency} ${target.priceBase}`,
    },
  };
}

/**
 * Converts a money value only inside the same currency and with a documented
 * deflator; currencies without a bridge are incomparable and leave the input
 * untouched.
 */
export function convertMoney(
  input: unknown,
  deflators: readonly Deflator[],
  target: MoneyTarget,
): ConversionResult<ConvertedMoney> {
  const parsed = moneyValueSchema.safeParse(input);
  if (!parsed.success) {
    return failure(
      "INVALID_MONEY",
      parsed.error.issues[0]?.message ?? "valor monetário inválido",
      input,
    );
  }
  const money = parsed.data;
  const currency = currencyProblem(money, target);
  if (currency !== null) return { ok: false, error: { ...currency, original: money } };
  const deflator =
    money.priceBase === target.priceBase ? null : matchingDeflator(money, target, deflators);
  const missingDeflator = deflatorProblem(money, target, deflator);
  if (missingDeflator !== null) {
    return { ok: false, error: { ...missingDeflator, original: money } };
  }
  return { ok: true, value: convertedMoney(money, target, deflator) };
}

/**
 * Builds the effective mask of a variable from its source mask and its own
 * unit, exposure, age cut and rule.
 */
export function resolveVariableMask(
  manifest: HarmonizationManifest,
  variableId: string,
): ConversionResult<ResolvedMask, string> {
  const variable = manifest.variableMasks.find((entry) => entry.variableId === variableId);
  if (variable === undefined) {
    return failure("UNKNOWN_VARIABLE", "variável sem máscara de observação", variableId);
  }
  const source = manifest.sourceMasks.find((entry) => entry.sourceId === variable.sourceId);
  if (source === undefined) {
    return failure("UNKNOWN_SOURCE", "variável sem máscara de fonte", variableId);
  }
  return {
    ok: true,
    value: {
      variableId,
      sourceId: variable.sourceId,
      sourceVersion: source.sourceVersion,
      scale: source.scale,
      description: variable.description,
      unit: variable.unit,
      exposure: variable.exposure,
      evidence: variable.evidence,
      workCategory: variable.workCategory,
      periodIds: source.periodIds,
      age: variable.age,
      universe: source.universe,
      rule:
        variable.rule === undefined
          ? source.observationRule
          : `${variable.rule} ${source.observationRule}`,
      uncertainty: source.uncertainty,
      usageRights: source.usageRights,
      coverage: source.coverage,
      redistribution: source.redistribution,
      missingTypes: source.missingTypes,
      exclusions: [...source.exclusions, ...variable.exclusions],
    },
  };
}

function maskIdentityProblem(observation: RawObservation, mask: ResolvedMask): Refusal | null {
  if (observation.sourceId !== mask.sourceId) {
    return { code: "SOURCE_MISMATCH", message: "fonte diverge da máscara da variável" };
  }
  if (observation.sourceVersion !== mask.sourceVersion) {
    return {
      code: "SOURCE_VERSION_MISMATCH",
      message: "versão da fonte diverge da máscara; fixe a versão antes do uso",
    };
  }
  if (observation.unit !== mask.unit) {
    return { code: "UNIT_MISMATCH", message: "unidade diverge da máscara da variável" };
  }
  return null;
}

function maskScopeProblem(observation: RawObservation, mask: ResolvedMask): Refusal | null {
  if (!mask.periodIds.includes(observation.periodId)) {
    return { code: "PERIOD_OUTSIDE_MASK", message: "período fora da máscara da variável" };
  }
  if (!mask.missingTypes.includes(observation.absence)) {
    return {
      code: "ABSENCE_NOT_ALLOWED",
      message: "tipo de falta não admitido pela máscara da variável",
    };
  }
  return null;
}

function maskProblem(observation: RawObservation, mask: ResolvedMask): Refusal | null {
  return maskIdentityProblem(observation, mask) ?? maskScopeProblem(observation, mask);
}

function maskedOrigin(
  observation: RawObservation,
  mask: ResolvedMask,
  place: ResolvedPlace,
): MaskedObservation["origin"] {
  return {
    sourceId: observation.sourceId,
    sourceVersion: observation.sourceVersion,
    variableId: observation.variableId,
    scale: mask.scale,
    unit: observation.unit,
    place: observation.place,
    canonicalPlace: place.canonical,
    periodId: observation.periodId,
    absence: observation.absence,
    missingType: observation.absence,
    value: observation.value,
    exposure: observation.exposure,
    usageRights: mask.usageRights,
    exclusionReason: observation.exclusionReason ?? null,
    synthetic: observation.synthetic,
  };
}

function maskedObservation(
  observation: RawObservation,
  mask: ResolvedMask,
  place: ResolvedPlace,
): MaskedObservation {
  return {
    id: observation.id,
    variableId: observation.variableId,
    value: observation.value,
    absence: observation.absence,
    unit: observation.unit,
    exposure: observation.exposure,
    origin: maskedOrigin(observation, mask, place),
    mask,
    transforms: [
      place.transform,
      {
        id: "observation-mask",
        version: versionOf("observation-mask"),
        input: observation.variableId,
        output: observation.absence,
      },
    ],
  };
}

/**
 * Applies the observation mask of the variable to a raw observation. The
 * mask never fills a gap: only observed, observed-zero and inferred values
 * carry a number, and the output keeps the full origin.
 */
export function applyObservationMask(
  manifest: HarmonizationManifest,
  input: unknown,
): ConversionResult<MaskedObservation> {
  const parsed = rawObservationSchema.safeParse(input);
  if (!parsed.success) {
    return failure(
      "INVALID_OBSERVATION",
      parsed.error.issues[0]?.message ?? "observação inválida",
      input,
    );
  }
  const observation = parsed.data;
  const issue = observationIssue(observation);
  if (issue !== null) return failure("INCONSISTENT_OBSERVATION", issue, input);
  const resolved = resolveVariableMask(manifest, observation.variableId);
  if (!resolved.ok) return failure(resolved.error.code, resolved.error.message, input);
  const problem = maskProblem(observation, resolved.value);
  if (problem !== null) return failure(problem.code, problem.message, input);
  const place = canonicalPlace(manifest, observation.place);
  if (!place.ok) return failure(place.error.code, place.error.message, input);
  return { ok: true, value: maskedObservation(observation, resolved.value, place.value) };
}

const VALUE_ABSENCES: ReadonlySet<AbsenceType> = new Set(["observed", "observed-zero", "inferred"]);

/**
 * Reads a numeric value only from a value-bearing absence label; a gap or any
 * other missing label is refused instead of being coerced to zero.
 */
export function numericValue(observation: {
  readonly value: number | null;
  readonly absence: AbsenceType;
}): ConversionResult<number, { readonly value: number | null; readonly absence: AbsenceType }> {
  if (VALUE_ABSENCES.has(observation.absence) && observation.value !== null) {
    return { ok: true, value: observation.value };
  }
  return failure(
    "ABSENCE_NOT_VALUE",
    "tipo de falta não carrega valor numérico; ausência nunca vira zero",
    { value: observation.value, absence: observation.absence },
  );
}
