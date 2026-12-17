import type { PremiseFlag } from "@ai-fantasy/ai";
import type { JSX } from "react";

import type { SetupReview } from "../../engine/protocol.ts";

const LABELS: Readonly<Record<string, string>> = {
  place: "Lugar",
  naturalTag: "Tag natural",
  weather: "Clima",
  dayPhase: "Horário",
  playerPresent: "Personagem do jogador",
  characterCount: "Quantidade de personagens",
  archetype: "Arquétipo",
  ageBand: "Faixa etária",
  drive1: "Primeira vontade",
  drive2: "Segunda vontade",
  dayState: "Estado do dia",
  association: "Associação",
  register: "Registro de fala",
  bond: "Arquétipo do laço",
  event1: "Primeiro acontecimento",
  event1By: "Autor do primeiro acontecimento",
  event2: "Segundo acontecimento",
  event2By: "Autor do segundo acontecimento",
};

function fieldName(id: string, characters: SetupReview["characters"]): string {
  const [group = id, field] = id.split(".");
  if (field === undefined) {
    return LABELS[group] ?? group;
  }
  const ids = group.slice(1).split("_");
  const names = ids.map(
    (index) =>
      characters.find((character) => character.id === Number(index))?.name ??
      String(Number(index) + 1),
  );
  return `${names.join(" e ")} · ${LABELS[field] ?? field}`;
}

/** Marks the fields the SOM read with low confidence on the review sheet. */
export function PremiseFlags({
  flags,
  characters,
}: {
  readonly flags: readonly PremiseFlag[];
  readonly characters: SetupReview["characters"];
}): JSX.Element | null {
  if (flags.length === 0) {
    return null;
  }
  return (
    <section aria-label="Sugestões do SOM para revisar">
      <h3>Sugestões do SOM para revisar</h3>
      <ul>
        {flags.map((flag) => (
          <li key={flag.id}>
            <mark>{`${fieldName(flag.id, characters)} · ${String(flag.confidence / 100)}%`}</mark>
          </li>
        ))}
      </ul>
    </section>
  );
}
