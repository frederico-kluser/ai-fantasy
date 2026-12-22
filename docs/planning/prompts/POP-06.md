# POP-06 — Resolver trajetos, presença e encontros

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 038 de 136.
- **Pré-requisito** — [POP-05](<POP-05.md>) integrada e comprovada.
- **Branch** — `feat/pop-06-move-people-on-schedules`.
- **Título do PR** — `feat(pop): move people on schedules`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Itinerário proposto, restrições de acesso, clima e horários reservados.
- **Entrega** — Linha de tempo de deslocamento, presença local e encontros com testemunhas possíveis.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Reservar partida, percurso, chegada e permanência no mesmo calendário. Aplicar capacidade da rota, autorização de entrada e interrupções por clima. Produzir encontros apenas no intervalo de presença simultânea. Resolver fronteiras de tempo com intervalos semiabertos.

## Testes obrigatórios

1. Duas pessoas se cruzam por um minuto e recebem um encontro correspondente.
2. Uma sai quando outra entra e não há sobreposição.
3. Interromper uma estrada antes da partida e manter a origem até reagendamento válido.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A soma de tempo em trânsito e nos lugares fecha o intervalo de cada pessoa sem duplicação.
- [ ] Só presenças compatíveis geram encontros e uma rota indisponível nunca teletransporta o viajante.
- [ ] As duas pessoas que apenas compartilham um extremo temporal não recebem registro de encontro.

## Evidência e retomada

Anexar linha de presença e recibos de percurso. Se ocorrer encontro fantasma, rever a ordem entre saída e entrada.

**Bloqueio.** Qualquer pendência em `POP-06` impede [POP-07](<POP-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
