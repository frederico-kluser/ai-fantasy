/** Rental rights travel with the day-15 checkpoint (E1). */
import {
  createVillageHousing,
  grantHousingRight,
  rightsAt,
  transferHousingTitle,
  type VillageFoundation,
  type VillageHousing,
} from "@ai-fantasy/engine";
import { factOf, instantOf, must, placeOf, residentOf } from "./village-encounter-fixtures.ts";
import { MONTH_END } from "./village-month-calendar.ts";

/** The title is transferred before the tenant receives use. The existing residents stay. */
export function rentHome(foundation: VillageFoundation): VillageHousing {
  const place = placeOf(0);
  const opening = must(
    createVillageHousing(foundation, {
      formatVersion: 1,
      costs: [{ place, amount: 7 }],
    }),
  );
  const sold = must(
    transferHousingTitle(foundation, opening, {
      fact: factOf(900),
      place,
      seller: residentOf(0),
      buyer: residentOf(4),
      effectiveAt: instantOf(0),
    }),
  );
  return must(
    grantHousingRight(foundation, sold.housing, {
      fact: factOf(901),
      place,
      grantor: residentOf(4),
      holder: residentOf(0),
      kind: "USE",
      scope: "DWELLING",
      effectiveAt: instantOf(1),
      until: instantOf(MONTH_END + 1),
      endCauses: ["CONTRACT_END", "VOLUNTARY_EXIT", "TERM_END"],
    }),
  ).housing;
}

function useOf(housing: VillageHousing, id: number | undefined) {
  if (id === undefined) return { grant: null, payment: null };
  const grant =
    housing.transitions.find((row) => row.created.some((created) => created === id))?.fact ?? null;
  return { grant, payment: grant === 901 ? 1001 : null };
}

/** Interrogate the effective rights, including the grant and rent order for cross-checking. */
export function readLease(housing: VillageHousing, at: number) {
  const chain = rightsAt(housing, instantOf(at)).filter((right) => right.place === 0);
  const usage = chain.find((right) => right.kind === "USE");
  return {
    title: chain.find((right) => right.kind === "TITLE")?.holder ?? null,
    user: usage?.holder ?? null,
    occupants: chain.filter((right) => right.kind === "OCCUPANCY").map((row) => row.holder),
    ...useOf(housing, usage?.id),
    amount: housing.costs.find((cost) => cost.place === 0)?.amount ?? null,
  };
}

/** Count the union of the resident's actual occupancy periods within the trial. */
export function tenantShelter(housing: VillageHousing) {
  const rights = housing.rights.filter((row) => row.holder === 0);
  const grant = rights.find((row) => row.kind === "USE" && row.place === 0);
  if (!grant) throw new Error("missing dwelling grant");
  const periods = rights
    .filter((row) => row.kind === "OCCUPANCY")
    .toSorted((a, b) => a.from - b.from);
  let covered = 0;
  let through = 0;
  for (const period of periods) {
    const until = Math.min(period.end?.at ?? MONTH_END, period.until ?? MONTH_END, MONTH_END);
    covered += Math.max(0, until - Math.max(period.from, through));
    through = Math.max(through, until);
  }
  return {
    holder: grant.holder,
    unhousedSeconds: MONTH_END - covered,
    from: grant.from,
    until: grant.until,
  };
}
