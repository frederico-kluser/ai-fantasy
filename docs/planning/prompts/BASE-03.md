# BASE-03 — Definir o protocolo de medição antes de otimizar

Execute apenas BASE-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `docs/base-03-define-village-resource-budgets`
- **Título do PR** — `docs(eval): define village resource budgets`

## Objetivo

Definir o protocolo de medição antes de otimizar. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina máquina de referência, aquecimento, repetições, perfis de densidade e horizontes. Separe tempo do motor, diagnóstico, persistência e apresentação. Meça limites por campanha em vez de extrapolar os 16 ms da cena.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/engineering/village-performance.md e ficha de orçamento com responsáveis e unidades. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Vila ociosa e dia de feira.
- Reabertura após dez anos.
- Execução interrompida por memória.

## Critérios de aceite

- [ ] Ficha distingue média, p95, pico de memória, bytes por ano e tempo de retomada.
- [ ] Define como congelar os limites com o piloto antes do ensaio final.

## Bloqueios e retomada

- **Sinal de bloqueio** — Orçamento derivado de uma única cena.
- **Retomada** — Exigir piloto representativo e descrever incerteza. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
