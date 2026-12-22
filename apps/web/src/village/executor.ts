/** One private candidate per worker request. Only a checked receipt changes its live revision. */
import {
  err,
  ok,
  sealVillageStorageBlock,
  VILLAGE_STORAGE_ORIGIN,
  type Result,
  type VillageCampaignId,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import {
  advanceCalendar,
  calendarPayload,
  calendarView,
  foundVillage,
  restoreCalendar,
  type CalendarState,
} from "./calendar.ts";
import {
  requestSchema,
  type VillageCommand,
  type VillageIssue,
  type VillageReply,
} from "./protocol.ts";
import { villageArchive, type VillageArchivePort } from "./storage.ts";

interface Publication {
  readonly state: CalendarState;
  readonly block: VillageStorageBlock;
}
type Answer = Result<Publication, VillageIssue>;

async function restore(store: VillageArchivePort, campaign: number): Promise<Answer> {
  const read = await store.read(campaign);
  if (!read.ok) return read;
  if (read.value.campaign !== campaign) return err("DAMAGED");
  const state = restoreCalendar(read.value);
  return state.ok ? ok({ state: state.value, block: read.value }) : state;
}

async function publish(
  store: VillageArchivePort,
  campaign: number,
  state: CalendarState,
  prior: Publication | null,
): Promise<Answer> {
  const block = sealVillageStorageBlock({
    campaign: campaign as VillageCampaignId,
    revision: (prior?.block.revision ?? 0) + 1,
    sequence: 0,
    previous: prior?.block.digest ?? VILLAGE_STORAGE_ORIGIN,
    payload: calendarPayload(state),
  });
  if (!block.ok) return err("DAMAGED");
  const receipt = await store.save(block.value);
  return receipt.ok ? ok({ state, block: block.value }) : receipt;
}

async function resolve(
  store: VillageArchivePort,
  command: VillageCommand,
  current: Publication | null,
): Promise<Answer> {
  const { campaign } = command;
  if (command.kind === "OPEN") return restore(store, campaign);
  if (command.kind === "CREATE") {
    const state = foundVillage(command.config);
    return state.ok ? publish(store, campaign, state.value, null) : state;
  }
  if (
    !current ||
    current.block.campaign !== campaign ||
    current.block.revision !== command.revision
  )
    return err("CONFLICT");
  const next = advanceCalendar(current.state, command.kind === "ADVANCE" ? command.date : null);
  return next.ok ? publish(store, campaign, next.value, current) : next;
}

/** Reject concurrent requests while another cut is being published. */
export function createVillageExecutor(store: VillageArchivePort = villageArchive) {
  let current: Publication | null = null;
  let busy = false;
  return async (raw: unknown): Promise<VillageReply> => {
    const input = requestSchema.safeParse(raw);
    if (!input.success) return { v: 1, id: 0, ok: false, error: "PROTOCOL" };
    const { command, id } = input.data;
    if (busy) return { v: 1, id, ok: false, error: "CONFLICT" };
    busy = true;
    try {
      const result = await resolve(store, command, current);
      if (!result.ok) return { v: 1, id, ok: false, error: result.error };
      current = result.value;
      const view = calendarView(current.state, current.block);
      return { v: 1, id, ok: true, view };
    } catch {
      return { v: 1, id, ok: false, error: "WORKER" };
    } finally {
      busy = false;
    }
  };
}
