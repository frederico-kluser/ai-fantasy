import { CELL_RULES, cellPos, isPassable, type Grid } from "@ai-fantasy/engine";
import { memo, type CSSProperties, type JSX } from "react";

import type { SceneView } from "../engine/scene-protocol.ts";
import type { NameOf } from "./transcript.ts";

interface Props {
  readonly grid: Grid;
  readonly characters: SceneView["characters"];
  readonly nameOf: NameOf;
  readonly onCell?: ((cell: number) => void) | undefined;
  readonly destination?: number | null | undefined;
}

const Terrain = memo(function Terrain({
  grid,
  onCell,
  destination,
}: Pick<Props, "grid" | "onCell" | "destination">): JSX.Element {
  return (
    <>
      {grid.cells.map((cell, index) => {
        const terrain = grid.exits[index] ? "EXIT" : cell;
        const symbol = grid.exits[index] ? "↗" : CELL_RULES[cell].symbol;
        if (onCell === undefined || !isPassable(cell)) {
          return (
            <span key={index} className="scene-tile" data-terrain={terrain}>
              {symbol}
            </span>
          );
        }
        const { x, y } = cellPos(grid, index);
        return (
          <button
            key={index}
            type="button"
            className="scene-tile scene-target"
            data-terrain={terrain}
            aria-label={`Célula (${String(x)}, ${String(y)})`}
            aria-pressed={destination === index}
            onClick={() => {
              onCell(index);
            }}
          >
            {symbol}
          </button>
        );
      })}
    </>
  );
});

/** The engine's grid and the coordinates of everyone still in the scene. */
export function SceneGrid({ grid, characters, nameOf, onCell, destination }: Props): JSX.Element {
  const style = { "--scene-columns": String(grid.width) } as CSSProperties;
  return (
    <section aria-labelledby="scene-map-heading">
      <h3 id="scene-map-heading">Mapa da cena</h3>
      <div className="scene-map-scroll" role="region" aria-label="Grade do mapa" tabIndex={0}>
        <div className="scene-map" style={style} aria-hidden={onCell === undefined}>
          <Terrain grid={grid} onCell={onCell} destination={destination} />
          {characters.map(({ id, cell }) => {
            const { x, y } = cellPos(grid, cell);
            const marker = { "--scene-x": x, "--scene-y": y } as CSSProperties;
            return (
              <span
                key={id}
                style={marker}
                title={nameOf(id)}
                className="scene-token"
                aria-hidden="true"
              >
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
