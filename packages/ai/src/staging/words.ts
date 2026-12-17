/** Word bands for the engine values sent to the actor (ai-integration §5.1). */
import { dayPhase, minuteOfDay, type DayPhase } from "@ai-fantasy/engine";

const MEDIUM = 3000;
const STRONG = 7000;
const TOP_ITEMS = 3;

/** A Portuguese display name from an engine catalog. */
export function nameOf(
  catalog: readonly { readonly id: string; readonly name: string }[],
  id: string,
  fallback: string,
): string {
  return catalog.find((entry) => entry.id === id)?.name ?? fallback;
}

/** The magnitude of a basis-point quantity in words. */
export function strength(value: number): "leve" | "moderada" | "forte" {
  const magnitude = Math.abs(value);
  if (magnitude >= STRONG) {
    return "forte";
  }
  return magnitude >= MEDIUM ? "moderada" : "leve";
}

interface NamedValue {
  readonly name: string;
  readonly value: number;
}

/** The three strongest nonzero quantities, with ties in catalog order. */
export function strongest(catalog: readonly NamedValue[], minimum = 1): readonly NamedValue[] {
  return catalog
    .filter(({ value }) => Math.abs(value) >= minimum)
    .sort((a, b) => Math.abs(b.value) - Math.abs(a.value))
    .slice(0, TOP_ITEMS);
}

/** A quantity described by its name and band. */
export function inWords({ name, value }: NamedValue): string {
  return `${name} (intensidade ${strength(value)})`;
}

const TIMES: Readonly<Record<DayPhase, string>> = {
  DAWN: "de madrugada",
  MORNING: "pela manhã",
  AFTERNOON: "à tarde",
  EVENING: "à noite",
  LATE_NIGHT: "no fim da noite",
};

/** The time of the act stated by phase of day. */
export function timeInWords(startMinute: number, tick: number): string {
  return TIMES[dayPhase(minuteOfDay(startMinute, tick))];
}
