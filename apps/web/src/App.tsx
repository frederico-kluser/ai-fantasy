import { ENGINE_NAME, type RngSeeds } from "@ai-fantasy/engine";
import type { JSX } from "react";

import { NotFoundPage } from "./app/pages.tsx";
import { ROUTES, useRoute, type RouteId } from "./app/routes.ts";
import { ThemeSelect } from "./app/ThemeSelect.tsx";
import type { EngineClient } from "./engine/client.ts";
import { EvaluationPage } from "./evaluation/EvaluationPage.tsx";
import { PlaygroundPage } from "./playground/PlaygroundPage.tsx";
import type { SceneLaunch } from "./playground/ReviewSheet.tsx";
import { ScenePage } from "./scene/ScenePage.tsx";
import { useSceneRun, type SceneRun } from "./scene/useSceneRun.ts";
import { SessionsPage } from "./sessions/SessionsPage.tsx";
import { VillagePage } from "./village/VillagePage.tsx";

interface Props {
  /** The engine the pages ask (a Web Worker in the browser). */
  readonly engine: EngineClient;
  /** The seeds the playground starts with; random when left out. */
  readonly seeds?: RngSeeds | undefined;
}

function sceneLaunch(run: SceneRun): SceneLaunch {
  return {
    busy: run.busy,
    problems: run.failure?.kind === "start" ? run.failure.problems : [],
    start: (setup, review, options) => {
      const currentHash = window.location.hash;
      void run.start(setup, review, options).then((opened) => {
        if (opened && window.location.hash === currentHash) {
          window.location.hash = "/scene";
        }
      });
    },
  };
}

function Page({
  route,
  engine,
  seeds,
  run,
}: Props & { readonly route: RouteId; readonly run: SceneRun }): JSX.Element {
  const pages: Readonly<Record<RouteId, () => JSX.Element>> = {
    playground: () => <PlaygroundPage engine={engine} seeds={seeds} launch={sceneLaunch(run)} />,
    scene: () => <ScenePage run={run} />,
    sessions: () => <SessionsPage run={run} />,
    evaluation: () => <EvaluationPage run={run} />,
    village: () => <VillagePage />,
    notFound: NotFoundPage,
  };
  return pages[route]();
}

/** The app shell (overview §6): the header, the navigation, the theme and the page of the route. */
export function App({ engine, seeds }: Props): JSX.Element {
  const route = useRoute();
  const run = useSceneRun(engine);
  return (
    <>
      <header className="shell">
        <h1>AI Fantasy</h1>
        <p>Simulador de conversas com NPCs que simulam pessoas, movido pelo {ENGINE_NAME}.</p>
        <nav aria-label="Telas">
          <ul>
            {ROUTES.map((item) => (
              <li key={item.id}>
                <a href={item.hash} aria-current={item.id === route ? "page" : undefined}>
                  {item.label}
                </a>
              </li>
            ))}
          </ul>
        </nav>
        <ThemeSelect />
      </header>
      <main>
        <Page route={route} engine={engine} seeds={seeds} run={run} />
      </main>
    </>
  );
}
