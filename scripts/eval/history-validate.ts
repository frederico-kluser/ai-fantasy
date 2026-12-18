/**
 * Validation of the HIS-02 harmonization manifest: every catalogued variable
 * has one mask, converter versions match, scale blocks keep separate sealed
 * reserves and no correlated family, sample, edition or derivative is split
 * between partitions.
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { applyObservationMask } from "./history-convert.ts";
import {
  CONVERTER_VERSIONS,
  HISTORY_SOURCES,
  HISTORY_VARIABLES,
  PARTITION_ROLES,
  SCALE_BLOCKS,
  harmonizationManifestSchema,
  type HarmonizationManifest,
  type Group,
  type PartitionRole,
  type RawObservation,
  type ScaleBlock,
} from "./history-model.ts";
import {
  collectByKey,
  duplicateProblems,
  locationProblems,
  ownerProblems,
} from "./history-checks.ts";

function converterProblems(manifest: HarmonizationManifest): string[] {
  const expected = new Map<string, string>(
    CONVERTER_VERSIONS.map(({ id, version }) => [id, version]),
  );
  const actual = new Map<string, string>(
    manifest.converters.map(({ id, version }) => [id, version]),
  );
  const ids = new Set([...expected.keys(), ...actual.keys()]);
  return [...ids]
    .filter((id) => expected.get(id) !== actual.get(id))
    .map((id) => `conversor ${id} sem versão ou com versão divergente`);
}

function periodProblems(manifest: HarmonizationManifest): string[] {
  const sourceIds = new Set(manifest.sourceMasks.map((source) => source.sourceId));
  const periodIds = new Set(manifest.periods.map((period) => period.id));
  const orphanPeriods = manifest.periods
    .filter((period) => !sourceIds.has(period.sourceId))
    .map((period) => `período ${period.id} aponta fonte sem máscara: ${period.sourceId}`);
  const orphanRefs = manifest.sourceMasks.flatMap((source) =>
    source.periodIds
      .filter((periodId) => !periodIds.has(periodId))
      .map((periodId) => `fonte ${source.sourceId} aponta período inexistente: ${periodId}`),
  );
  return [
    ...duplicateProblems(
      "período",
      manifest.periods.map((period) => period.id),
    ),
    ...orphanPeriods,
    ...orphanRefs,
  ];
}

function coverageProblems(manifest: HarmonizationManifest): string[] {
  const sources = new Set(manifest.sourceMasks.map((source) => source.sourceId));
  const variables = new Set(manifest.variableMasks.map((variable) => variable.variableId));
  return [
    ...HISTORY_SOURCES.filter((id) => !sources.has(id)).map((id) => `fonte sem máscara: ${id}`),
    ...HISTORY_VARIABLES.filter((id) => !variables.has(id)).map(
      (id) => `variável sem máscara: ${id}`,
    ),
  ];
}

function maskReferenceProblems(manifest: HarmonizationManifest): string[] {
  const sources = new Set(manifest.sourceMasks.map((source) => source.sourceId));
  const categories = new Set(manifest.workCategories.map((category) => category.id));
  const variableProblems = manifest.variableMasks.flatMap((variable) => {
    const problems: string[] = [];
    if (!sources.has(variable.sourceId)) {
      problems.push(`variável ${variable.variableId} aponta fonte sem máscara`);
    }
    if (variable.workCategory !== null && !categories.has(variable.workCategory)) {
      problems.push(`variável ${variable.variableId} aponta categoria de trabalho inexistente`);
    }
    return problems;
  });
  const categoryProblems = manifest.workCategories.flatMap((category) =>
    category.sources
      .filter((sourceId) => !sources.has(sourceId))
      .map((sourceId) => `categoria ${category.id} aponta fonte sem máscara: ${sourceId}`),
  );
  return [...variableProblems, ...categoryProblems];
}

function placeProblems(aliases: HarmonizationManifest["placeAliases"]): string[] {
  const owners = new Map<string, string>();
  const problems: string[] = [];
  for (const alias of aliases) {
    for (const name of [alias.canonical, ...alias.names]) {
      const owner = owners.get(name);
      if (owner !== undefined && owner !== alias.canonical) {
        problems.push(`nome de região ${name} aponta duas regiões: ${owner} e ${alias.canonical}`);
      }
      owners.set(name, alias.canonical);
    }
  }
  return problems;
}

function catalogProblems(manifest: HarmonizationManifest): string[] {
  return [
    ...duplicateProblems(
      "máscara de fonte",
      manifest.sourceMasks.map((source) => source.sourceId),
    ),
    ...duplicateProblems(
      "máscara de variável",
      manifest.variableMasks.map((variable) => variable.variableId),
    ),
    ...duplicateProblems(
      "faixa etária",
      manifest.ageBands.map((band) => band.id),
    ),
    ...duplicateProblems(
      "categoria de trabalho",
      manifest.workCategories.map((category) => category.id),
    ),
    ...duplicateProblems(
      "região canônica",
      manifest.placeAliases.map((alias) => alias.canonical),
    ),
    ...coverageProblems(manifest),
    ...maskReferenceProblems(manifest),
    ...placeProblems(manifest.placeAliases),
  ];
}

function partitionProblems(roles: readonly PartitionRole[], scale: ScaleBlock): string[] {
  const missing = PARTITION_ROLES.filter((role) => !roles.includes(role)).map(
    (role) => `partição ausente no bloco ${scale}: ${role}`,
  );
  return [...duplicateProblems(`partição do bloco ${scale}`, roles), ...missing];
}

function blockScaleProblems(scale: ScaleBlock, manifest: HarmonizationManifest): string[] {
  const block = manifest.blocks.find((entry) => entry.scale === scale);
  if (block === undefined) return [`bloco ausente: ${scale}`];
  const problems = partitionProblems(
    block.partitions.map(({ role }) => role),
    scale,
  );
  const reserve = block.partitions.find(({ role }) => role === "reserve");
  if (reserve !== undefined && !reserve.sealed) {
    problems.push(`reserva do bloco ${scale} não está selada`);
  }
  problems.push(
    ...block.partitions
      .filter((partition) => partition.role !== "reserve" && partition.sealed)
      .map((partition) => `partição ${partition.role} do bloco ${scale} não pode ficar selada`),
  );
  return problems;
}

function blockProblems(manifest: HarmonizationManifest): string[] {
  return [
    ...duplicateProblems(
      "bloco",
      manifest.blocks.map((block) => block.scale),
    ),
    ...SCALE_BLOCKS.flatMap((scale) => blockScaleProblems(scale, manifest)),
  ];
}

function groupSourceProblems(
  group: Group,
  sourceById: ReadonlyMap<string, HarmonizationManifest["sourceMasks"][number]>,
): string[] {
  return group.sources.flatMap((sourceId) => {
    const source = sourceById.get(sourceId);
    if (source === undefined) {
      return [`grupo ${group.id} aponta fonte sem máscara: ${sourceId}`];
    }
    return source.scale === group.block
      ? []
      : [`grupo ${group.id} mistura fonte ${sourceId} de outra escala`];
  });
}

function groupPeriodProblems(
  group: Group,
  periodById: ReadonlyMap<string, HarmonizationManifest["periods"][number]>,
): string[] {
  return group.periodIds.flatMap((periodId) => {
    const period = periodById.get(periodId);
    if (period === undefined) {
      return [`grupo ${group.id} aponta período inexistente: ${periodId}`];
    }
    return group.sources.includes(period.sourceId)
      ? []
      : [`grupo ${group.id} aponta período de fonte fora do grupo: ${periodId}`];
  });
}

function groupVariableProblems(
  group: Group,
  variableById: ReadonlyMap<string, HarmonizationManifest["variableMasks"][number]>,
): string[] {
  return group.variables.flatMap((variableId) => {
    const variable = variableById.get(variableId);
    if (variable === undefined) {
      return [`grupo ${group.id} aponta variável sem máscara: ${variableId}`];
    }
    return group.sources.includes(variable.sourceId)
      ? []
      : [`grupo ${group.id} aponta variável de fonte fora do grupo: ${variableId}`];
  });
}

function groupPlaceProblems(group: Group, canonicalPlaces: ReadonlySet<string>): string[] {
  const places = group.places
    .filter((place) => !canonicalPlaces.has(place))
    .map((place) => `grupo ${group.id} aponta região sem alias documentado: ${place}`);
  const derivatives = group.derivatives
    .filter((derivative) => !group.variables.includes(derivative))
    .map((derivative) => `grupo ${group.id} aponta derivado fora do mesmo conjunto: ${derivative}`);
  return [...places, ...derivatives];
}

function groupReferenceProblems(
  manifest: HarmonizationManifest,
  group: Group,
  canonicalPlaces: ReadonlySet<string>,
): string[] {
  const sourceById = new Map(manifest.sourceMasks.map((source) => [source.sourceId, source]));
  const periodById = new Map(manifest.periods.map((period) => [period.id, period]));
  const variableById = new Map(
    manifest.variableMasks.map((variable) => [variable.variableId, variable]),
  );
  return [
    ...groupSourceProblems(group, sourceById),
    ...groupPeriodProblems(group, periodById),
    ...groupVariableProblems(group, variableById),
    ...groupPlaceProblems(group, canonicalPlaces),
  ];
}

function groupStructureProblems(manifest: HarmonizationManifest, group: Group): string[] {
  const problems: string[] = [];
  const block = manifest.blocks.find((entry) => entry.scale === group.block);
  if (!block?.partitions.some((partition) => partition.role === group.partition)) {
    problems.push(
      `grupo ${group.id} aponta partição inexistente: ${group.block}/${group.partition}`,
    );
  }
  if (new Set(group.variables).size !== group.variables.length) {
    problems.push(`grupo ${group.id} repete variável`);
  }
  return problems;
}

function variableGroupProblems(groups: readonly Group[]): string[] {
  const owners = new Map<string, Set<string>>();
  for (const group of groups) {
    for (const variableId of group.variables) {
      const set = owners.get(variableId) ?? new Set<string>();
      set.add(group.id);
      owners.set(variableId, set);
    }
  }
  const duplicates = [...owners]
    .filter(([, set]) => set.size > 1)
    .map(
      ([variableId, set]) =>
        `variável ${variableId} aparece em mais de um grupo: ${[...set].toSorted().join(" e ")}`,
    );
  const missing = HISTORY_VARIABLES.filter((variableId) => !owners.has(variableId)).map(
    (variableId) => `variável sem grupo de partição: ${variableId}`,
  );
  return [...duplicates, ...missing];
}

function groupSetProblems(manifest: HarmonizationManifest): string[] {
  const canonicalPlaces = new Set(manifest.placeAliases.map((alias) => alias.canonical));
  const referenceProblems = manifest.groups.flatMap((group) => [
    ...groupStructureProblems(manifest, group),
    ...groupReferenceProblems(manifest, group, canonicalPlaces),
  ]);
  const families = collectByKey(
    manifest.groups,
    (group) => group.family,
    (group) => `${group.block}/${group.partition}`,
  );
  const samples = collectByKey(
    manifest.groups,
    (group) => group.sample,
    (group) => `${group.block}/${group.partition}`,
  );
  const sampleOwners = collectByKey(
    manifest.groups,
    (group) => group.sample,
    (group) => group.id,
  );
  return [
    ...referenceProblems,
    ...variableGroupProblems(manifest.groups),
    ...locationProblems("família", families),
    ...locationProblems("amostra", samples),
    ...ownerProblems("amostra", sampleOwners),
  ];
}

function observationExampleProblems(
  manifest: HarmonizationManifest,
  observation: RawObservation,
): string[] {
  const problems = observation.synthetic
    ? []
    : [`exemplo ${observation.id} não está marcado como sintético`];
  const result = applyObservationMask(manifest, observation);
  if (!result.ok) problems.push(`exemplo ${observation.id} inválido: ${result.error.message}`);
  return problems;
}

function exampleProblems(manifest: HarmonizationManifest): string[] {
  const money = manifest.examples.money
    .filter((entry) => !entry.synthetic)
    .map((entry) => `exemplo monetário ${entry.id} não é sintético`);
  const deflators = manifest.examples.deflators
    .filter((entry) => !entry.synthetic)
    .map((entry) => `deflator de exemplo ${entry.id} não é sintético`);
  return [
    ...duplicateProblems(
      "exemplo de observação",
      manifest.examples.observations.map((observation) => observation.id),
    ),
    ...duplicateProblems(
      "exemplo monetário",
      manifest.examples.money.map((entry) => entry.id),
    ),
    ...manifest.examples.observations.flatMap((observation) =>
      observationExampleProblems(manifest, observation),
    ),
    ...money,
    ...deflators,
  ];
}

function manifestProblems(manifest: HarmonizationManifest): string[] {
  return [
    ...converterProblems(manifest),
    ...periodProblems(manifest),
    ...catalogProblems(manifest),
    ...duplicateProblems(
      "grupo",
      manifest.groups.map((group) => group.id),
    ),
    ...blockProblems(manifest),
    ...groupSetProblems(manifest),
    ...exampleProblems(manifest),
  ];
}

/** Validates the manifest, every mask, the partitions and the synthetic examples. */
export function validateHarmonizationManifest(raw: unknown): HarmonizationManifest {
  const manifest = harmonizationManifestSchema.parse(raw);
  const problems = manifestProblems(manifest);
  if (problems.length > 0) {
    throw new Error(
      `Erro: manifesto de harmonização inválido: ${problems.join("; ")} — Solução: corrija eval/history/harmonization.json sem dividir amostras nem abrir a reserva.`,
    );
  }
  return manifest;
}

/** Reads and validates `eval/history/harmonization.json`. */
export function readHarmonizationManifest(root: string): HarmonizationManifest {
  const raw: unknown = JSON.parse(
    readFileSync(resolve(root, "eval/history/harmonization.json"), "utf8"),
  );
  return validateHarmonizationManifest(raw);
}

/**
 * Returns the groups of a calibration or validation partition. A sealed
 * reserve is refused: only its own validation task (HIS-05) may open it.
 */
export function partitionGroups(
  manifest: HarmonizationManifest,
  block: ScaleBlock,
  role: PartitionRole,
): readonly Group[] {
  const blockEntry = manifest.blocks.find((entry) => entry.scale === block);
  if (blockEntry === undefined) {
    throw new Error(
      `Erro: bloco desconhecido: ${block} — Solução: use um dos blocos do manifesto.`,
    );
  }
  const partition = blockEntry.partitions.find((entry) => entry.role === role);
  if (partition === undefined) {
    throw new Error(
      `Erro: partição desconhecida no bloco ${block}: ${role} — Solução: use calibração, validação ou reserva.`,
    );
  }
  if (role === "reserve" && partition.sealed) {
    throw new Error(
      `Erro: a reserva do bloco ${block} está selada — Solução: abra-a apenas na validação própria (HIS-05), depois do congelamento.`,
    );
  }
  return manifest.groups.filter((group) => group.block === block && group.partition === role);
}
