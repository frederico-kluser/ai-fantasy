# ECO-02 — Converter trabalho e recursos em produção

Execute apenas ECO-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-01, LAR-06
- **Branch** — `feat/eco-02-transform-inputs-through-scheduled-labor`
- **Título do PR** — `feat(economy): transform inputs through scheduled labor`

## Objetivo

Converter trabalho e recursos em produção. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare receitas, capacidade, sazonalidade, rendimentos, desperdício e fontes naturais. Reserve e consuma insumos conforme cada operação. Registre produto, perda e tempo empregado.

Calcule lotes completos pelo menor limite entre insumo reservado, minutos realizados e capacidade. Deixe sobras e perdas explícitas por unidade.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Cadeia mínima de grão, moagem e alimento com balanço verificável. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Colheita ruim.
- Moagem interrompida.
- Dois pedidos pelo último insumo.

## Critérios de aceite

- [ ] Produção respeita capacidade e disponibilidade.
- [ ] Interrupção devolve reservas livres e explica perdas já ocorridas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo produz recursos sem trabalho, fonte ou tempo.
- **Retomada** — Suspender receita e fechar o balanço do ciclo mínimo. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
