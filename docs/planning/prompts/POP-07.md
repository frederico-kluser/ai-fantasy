# POP-07 — Organizar jornadas, refeições e repouso

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 039 de 136.
- **Pré-requisito** — [POP-06](<POP-06.md>) integrada e comprovada.
- **Branch** — `feat/pop-07-run-autonomous-days`.
- **Título do PR** — `feat(pop): run autonomous days`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Necessidades iniciais, compromissos, estoque e ofertas acessíveis ao morador.
- **Entrega** — Agenda diária autônoma com ação, causa, custo ou motivo da espera.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Montar ofertas locais de trabalho, lazer, refeição e descanso com duração, custo e requisitos. Aplicar inicialmente prioridades explícitas do perfil. Registrar execução, espera ou recusa com próxima ocasião agendada. Derivar os recursos consumidos das ações confirmadas.

## Testes obrigatórios

1. Confrontar um turno com uma obrigação doméstica no mesmo horário e escolher uma ação.
2. Esgotar a despensa e registrar a refeição perdida sem saldo negativo.
3. Avançar um dia sem ofertas e manter despertares e próximo prazo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhum segundo de uma pessoa é alocado a duas ações incompatíveis e nenhuma ação recusada consome bens.
- [ ] Toda espera possui motivo e retomada válida. A ausência de entrada externa permite avanço autônomo.
- [ ] Uma obrigação doméstica incompatível com o turno aparece como cumprida ou pendente, nunca como duas realizações simultâneas.

## Evidência e retomada

Entregar agenda anotada de um dia e livro de consumo. Em ciclo de espera, corrigir a próxima oportunidade e medir progresso.

**Bloqueio.** Qualquer pendência em `POP-07` impede [POP-08](<POP-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
