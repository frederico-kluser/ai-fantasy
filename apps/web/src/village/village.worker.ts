/** Dedicated worker entry, isolated from conversation commands. */
import { createVillageExecutor } from "./executor.ts";

const handle = createVillageExecutor();
self.addEventListener("message", (event: MessageEvent<unknown>) => {
  void handle(event.data).then((reply) => {
    self.postMessage(reply);
  });
});
