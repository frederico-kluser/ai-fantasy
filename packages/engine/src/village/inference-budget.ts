/** Local node accounting. No clocks, persistence, real draws or external reservations. */
import type { InferenceCost } from "./inference-profile.ts";

type Expansion = "beliefs" | "plans" | "responses";

/** One budget per decision, shared by every mental and planning expansion. */
export class InferenceBudget {
  private readonly counts = { beliefs: 0, plans: 0, responses: 0 };
  private readonly limit: number;
  private discarded = 0;

  constructor(limit: number) {
    this.limit = limit;
  }

  get used() {
    const { beliefs, plans, responses } = this.counts;
    return 1 + beliefs + plans + responses;
  }

  /** Called before evaluating a mind, imagining an action or generating an answer. */
  take(kind: Expansion): boolean {
    if (this.used >= this.limit) return false;
    this.counts[kind] += 1;
    return true;
  }

  discard(): void {
    this.discarded += 1;
  }

  snapshot(): InferenceCost {
    const { limit, used, discarded } = this;
    return { limit, used, remaining: limit - used, ...this.counts, discarded };
  }
}
