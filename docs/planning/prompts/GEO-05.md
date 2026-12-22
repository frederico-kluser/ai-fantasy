# GEO-05 — Evoluir estações e choques ambientais

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 029 de 136.
- **Pré-requisito** — [GEO-04](<GEO-04.md>) integrada e comprovada.
- **Branch** — `feat/geo-05-evolve-seasonal-climate`.
- **Título do PR** — `feat(geo): evolve seasonal climate`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Fase anual, altitude, região climática, umidade anterior e choque agendado.
- **Entrega** — Campos de clima atualizados e agenda das próximas mudanças de regime.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Calcular insolação simplificada, temperatura, precipitação e umidade por faixa, altitude e fase anual. Usar tabelas inteiras versionadas. Separar eventos compartilhados de variações locais. Agendar mudança de estação mesmo quando nenhum morador estiver ativo.

## Testes obrigatórios

1. Avançar um ano em uma chamada e em doze cortes de calendário.
2. Induzir seca regional e conferir as duas bacias afetadas e a de controle.
3. Manter uma célula sem moradores e comprovar sua atualização.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A série diária ou por mudança de regime coincide nos dois avanços, inclusive na troca de ano.
- [ ] Choques atingem apenas o conjunto definido e nenhum reservatório ganha água sem origem registrada.
- [ ] A seca alcança os dois alvos definidos e deixa a série de controle igual à do cenário sem intervenção.

## Evidência e retomada

Entregar série sazonal e mapa de incidência. Em desvio, rastrear o domínio aleatório e os eventos ambientais ausentes.

**Bloqueio.** Qualquer pendência em `GEO-05` impede [GEO-06](<GEO-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
