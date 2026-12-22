import type { JSX } from "react";
import { Campaign } from "./Campaign.tsx";
import { Settings } from "./Settings.tsx";
import { useVillage } from "./useVillage.ts";
import "./village.css";

function Landscape() {
  return (
    <svg
      className="village-landscape"
      viewBox="0 0 360 110"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <circle cx="243" cy="31" r="21" stroke="none" fill="currentColor" opacity=".16" />
      <path
        d="M7 84Q44 69 120 86M70 76L122 35 150 61 201 19 243 63 269 44 310 75M115 42L126 53 134 46M182 35L191 39 201 30 215 35M6 97H354"
        opacity=".6"
      />
      <path d="M44 97V74H36L60 53 84 74H76V97M51 97V83H62V97M76 74H116L97 53H60M112 74V97M87 80H98V89H87Z" />
      <path d="M147 97L154 49 174 49 181 97M146 49L164 30 182 49H146M160 97V82H168V97M164 55L142 28M164 55L191 33M164 55L186 82M164 55L137 77M141 28L148 22 162 45M191 33L197 40 174 53M186 82L179 88 166 65M137 77L131 70 154 57" />
      <path d="M219 97V71L246 48 273 71V97M213 74L246 45 279 74M239 97V79H252V97M242 66H250V73H242ZM249 45H292L323 74H279M316 74V97M289 83H300V91H289Z" />
      <path d="M24 97V78M14 84L24 55 34 84ZM330 91L341 51 352 91ZM341 92V97M202 96V84M193 86L202 61 211 86Z" />
      <path d="M72 23q5 -1 9 4 3 -5 9 -4M99 15q4 0 7 3 4 -4 8 -3M289 22q5 0 8 4 4 -4 9 -4" />
    </svg>
  );
}

/** An independent route. Its worker, form and local campaign can never mutate a conversation. */
export function VillagePage(): JSX.Element {
  const controls = useVillage();
  const { view } = controls.status;
  return (
    <section className="village" aria-labelledby="village-title">
      <header className="village-intro">
        <div>
          <h2 id="village-title">Vila</h2>
          <p>
            {view
              ? `Campanha\u00a0${String(view.campaign)} · Semente\u00a0${String(view.config.seed)}`
              : "Crie uma população e acompanhe as idades pelo calendário local."}
          </p>
        </div>
        {view ? (
          <button type="button" disabled={controls.busy} onClick={controls.back}>
            Trocar vila
          </button>
        ) : (
          <Landscape />
        )}
      </header>
      {view ? <Campaign view={view} controls={controls} /> : <Settings controls={controls} />}
    </section>
  );
}
