/** Aggregates replays of a pre-change autonomous social cohort. */
import { z } from "zod";

import { socialJobSchema, SOCIAL_FAMILIES } from "./social-plan.ts";

const event = z.looseObject({
  kind: z.string(),
  author: z.int().optional(),
  character: z.int().optional(),
  fact: z.int().optional(),
  tick: z.int().optional(),
  label: z
    .looseObject({
      act: z.string(),
      topic: z.object({ fact: z.int().optional() }).optional(),
    })
    .optional(),
  knownFacts: z.array(z.object({ fact: z.int() })).optional(),
});
const entry = z.looseObject({ kind: z.string(), event: event.optional() });
const turn = z.object({ character: z.int(), reason: z.string() });
const slice = z.object({
  stop: z.enum(["ALONE", "SILENCE", "CUT"]),
  finalHash: z.string(),
  log: z.object({ entries: z.array(entry) }),
  traces: z.array(z.object({ turn: z.array(turn) })),
});
const pair = z.object({
  job: socialJobSchema,
  a: z.array(slice).min(1),
  b: z.array(slice).min(1),
});
type ResultSlice = z.output<typeof slice>;
type Run = z.output<typeof pair>;

function events(slices: readonly ResultSlice[]) {
  return slices.flatMap((s) =>
    s.log.entries.flatMap((each) =>
      each.kind === "event" && each.event !== undefined ? [each.event] : [],
    ),
  );
}

function tellsAboutFacts(slices: readonly ResultSlice[]) {
  return slices.flatMap((one) => {
    const trace = events([one]);
    const mentioned = trace.filter(
      (e) =>
        e.kind === "ActResolved" && e.label?.act === "TELL" && e.label.topic?.fact !== undefined,
    );
    return mentioned.map((e) => {
      const sent = trace.find((each) => each.kind === "RenderRequested" && each.fact === e.fact);
      return {
        omitted:
          sent !== undefined &&
          !(sent.knownFacts ?? []).some(({ fact }) => fact === e.label?.topic?.fact),
      };
    });
  });
}

function counts(slices: readonly ResultSlice[]) {
  const log = events(slices);
  const acts = log.filter((each) => each.kind === "ActResolved");
  const referenced = tellsAboutFacts(slices);
  return {
    acts: acts.length,
    tell: acts.filter((each) => each.label?.act === "TELL").length,
    references: referenced.length,
    omitted: referenced.filter(({ omitted }) => omitted).length,
    leave: log.filter((each) => each.kind === "CharacterLeft").length,
    contacts: acts.filter((each) => each.label?.act === "TOUCH").length,
    cut: slices.filter((each) => each.stop === "CUT").length,
  };
}

function formatSide(slices: readonly ResultSlice[]) {
  const v = counts(slices);
  return `${v.acts} atos · ${v.tell} relatos · ${v.omitted}/${v.references} referências fora do resumo · ${v.leave} saídas · ${v.contacts} contatos · ${v.cut}/${slices.length} cortes`;
}

function behavior(slices: readonly ResultSlice[]) {
  return events(slices)
    .filter(({ kind }) => kind === "ActResolved" || kind === "CharacterLeft" || kind === "Silence")
    .map((each) => JSON.stringify(each));
}

function firstDifference(run: Run): number | null {
  const a = behavior(run.a);
  const b = behavior(run.b);
  const difference = a.findIndex((step, index) => step !== b[index]);
  return difference >= 0 ? difference + 1 : a.length === b.length ? null : a.length + 1;
}

function row(family: string, runs: readonly Run[]) {
  const relevant = runs.filter((run) => run.job.family === family);
  const differences = relevant.map(firstDifference).filter((n) => n !== null);
  const first = differences.length ? Math.min(...differences).toString() : "—";
  return `| ${family} | ${relevant.length} | ${formatSide(relevant.flatMap(({ a }) => a))} | ${formatSide(relevant.flatMap(({ b }) => b))} | ${differences.length} · primeiro ${first} |`;
}

function firstSix(side: readonly ResultSlice[]) {
  return events(side.slice(1))
    .filter((entry) => entry.kind === "ActResolved")
    .slice(0, 6);
}

function focus(runs: readonly Run[]) {
  const navigation = runs.filter(({ job }) => job.family === "S04");
  const turns = navigation.flatMap(({ a, b }) =>
    [...a, ...b].flatMap(({ traces }) => traces.flatMap(({ turn }) => turn)),
  );
  const cid = turns.filter(({ character }) => character === 2);
  const picked = cid.filter(({ reason }) => reason === "SELECTED").length;
  const missed = cid.filter(({ reason }) => reason === "LOST_DRAW").length;
  const departures = runs.filter(({ job }) => job.family === "S05");
  const iara = departures.map(({ a, b }) =>
    [events(a), events(b)].map(
      (all) => all.filter((e) => e.kind === "CharacterLeft" && e.character === 0).length,
    ),
  );
  const reunions = runs.filter(({ job }) => job.family === "S02");
  const reunionChanges = reunions.filter(
    ({ a, b }) => JSON.stringify(firstSix(a)) !== JSON.stringify(firstSix(b)),
  ).length;
  return [
    `- **Cid em S04** — ${picked} escolhas do turno e ${missed} perdas do sorteio em ${cid.length} registros de elegibilidade. Causas não observáveis permanecem indeterminadas.`,
    `- **Iara em S05** — ${iara.reduce((n, v) => n + (v[0] ?? 0), 0)} saídas em A e ${iara.reduce((n, v) => n + (v[1] ?? 0), 0)} em B, ${departures.length} pares.`,
    `- **Reencontros em S02** — ${reunionChanges} de ${reunions.length} pares diferiram nos seis primeiros atos observados da segunda fatia.`,
  ];
}

/** Interprets only the recorded scene outcomes, with comparable denominators. */
export function socialBaseline(input: unknown): string {
  const runs = z.array(pair).min(1).parse(input);
  return [
    "# Referência simbólica da simulação social",
    "",
    `Foram consolidados ${runs.length} pares. Cada fatia passou por replay antes da consolidação. O executor executou zero inferências.`,
    "",
    "| Família | Pares | Variante A | Variante B | Divergências e primeira posição |",
    "| --- | --- | --- | --- | --- |",
    ...SOCIAL_FAMILIES.map((id) => row(id, runs)),
    "",
    ...focus(runs),
    "",
    "Corte indica fim da observação. A posição do primeiro desvio conta eventos de ação, silêncio e saída. Uma referência ausente no resumo do evento deixa em aberto a memória interna do NPC. As contagens de relatos e contatos são descritivas.",
    "",
  ].join("\n");
}
