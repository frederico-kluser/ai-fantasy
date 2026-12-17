import { CELL_RULES, cellPos, type Grid } from "@ai-fantasy/engine";
import { memo, type CSSProperties, type JSX } from "react";

import type { SceneView } from "../engine/scene-protocol.ts";
import type { NameOf } from "./transcript.ts";

interface Props {
  readonly grid: Grid;
  readonly characters: SceneView["characters"];
  readonly nameOf: NameOf;
}

const Terrain = memo(function Terrain({ grid }: { readonly grid: Grid }): JSX.Element {
  return (
    <>
      {grid.cells.map((cell, index) => (
        <span key={index} className="scene-tile" data-terrain={grid.exits[index] ? "EXIT" : cell}>
          {grid.exits[index] ? "↗" : CELL_RULES[cell].symbol}
        </span>
      ))}
    </>
  );
});

/** The engine's grid and the coordinates of everyone still in the scene. */
export function SceneGrid({ grid, characters, nameOf }: Props): JSX.Element {
  const style = { "--scene-columns": String(grid.width) } as CSSProperties;
  return (
    <section aria-labelledby="scene-map-heading">
      <h3 id="scene-map-heading">Mapa da cena</h3>
      <div className="scene-map-scroll" role="region" aria-label="Grade do mapa" tabIndex={0}>
        <div className="scene-map" style={style} aria-hidden="true">
          <Terrain grid={grid} />
          {characters.map(({ id, cell }) => {
            const { x, y } = cellPos(grid, cell);
            const marker = { "--scene-x": x, "--scene-y": y } as CSSProperties;
            return (
              <span key={id} style={marker} title={nameOf(id)} className="scene-token">
                {id + 1}
              </span>
            );
          })}
        </div>
      </div>
      <ul className="scene-cast" aria-label="Personagens na grade">
        {characters.map(({ id, cell }) => {
          const { x, y } = cellPos(grid, cell);
          return (
            <li key={id}>
              <span aria-hidden="true">{id + 1}</span> {nameOf(id)} ({x}, {y})
            </li>
          );
        })}
      </ul>
    </section>
  );
}
