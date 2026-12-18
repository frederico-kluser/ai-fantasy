/** Small list and map checks shared by the manifest validators. */
export function duplicateIds(ids: readonly string[]): string[] {
  const seen = new Set<string>();
  const repeated = new Set<string>();
  for (const id of ids) {
    if (seen.has(id)) repeated.add(id);
    else seen.add(id);
  }
  return [...repeated].toSorted();
}

export function duplicateProblems(label: string, ids: readonly string[]): string[] {
  return duplicateIds(ids).map((id) => `${label} repetido: ${id}`);
}

export function collectByKey<T>(
  items: readonly T[],
  keyOf: (item: T) => string,
  valueOf: (item: T) => string,
): Map<string, Set<string>> {
  const collected = new Map<string, Set<string>>();
  for (const item of items) {
    const key = keyOf(item);
    const values = collected.get(key) ?? new Set<string>();
    values.add(valueOf(item));
    collected.set(key, values);
  }
  return collected;
}

export function locationProblems(label: string, locations: Map<string, Set<string>>): string[] {
  return [...locations]
    .filter(([, placeSet]) => placeSet.size > 1)
    .map(
      ([key, placeSet]) =>
        `${label} ${key}: aparece em mais de uma partição (${[...placeSet].toSorted().join(", ")})`,
    );
}

export function ownerProblems(label: string, owners: Map<string, Set<string>>): string[] {
  return [...owners]
    .filter(([, ownerSet]) => ownerSet.size > 1)
    .map(
      ([key]) =>
        `${label} ${key}: aparece em mais de um grupo; derivados e edições ficam no mesmo conjunto`,
    );
}
