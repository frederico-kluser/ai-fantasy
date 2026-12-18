# MUN-03 — Conciliar cidade, região e planeta no mesmo relógio

Execute apenas MUN-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-02, RET-07
- **Branch** — `feat/mun-03-reconcile-active-and-aggregate-populations`
- **Título do PR** — `feat(world): reconcile active and aggregate populations`

## Objetivo

Conciliar cidade, região e planeta no mesmo relógio. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Retire a parte detalhada da base agregada antes do avanço. Sincronize fronteiras em marcos, desça restrições mundiais para regiões e consolide a recomposição local antes de trocar o foco.

Feche cada janela com uma autoridade por habitante e intervalo. Compare ordens de consulta e recuse janelas individualmente válidas que não possam compor o mesmo mundo.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Coordenador de escalas e registro da autoridade de cada intervalo. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Troca entre países distantes.
- Migração para a vila ativa.
- Conflito no instante da troca.

## Critérios de aceite

- [ ] Uma pessoa não é simulada duas vezes no mesmo intervalo.
- [ ] Totais mundiais antes e depois da troca fecham e fatos externos permanecem recuperáveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença de saldo, agenda atrasada ou dois donos de intervalo.
- **Retomada** — Preservar marco anterior e repetir sincronização. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
