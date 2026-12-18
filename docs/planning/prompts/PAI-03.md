# PAI-03 — Representar diplomacia, guerra e paz em escala social

Execute apenas PAI-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-01, REG-05
- **Branch** — `feat/pai-03-model-conflict-shocks-and-recovery`
- **Título do PR** — `feat(history): model conflict shocks and recovery`

## Objetivo

Representar diplomacia, guerra e paz em escala social. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele disputas, negociação, mobilização agregada, perda de trabalho, deslocamento, acordos e efeitos sobre famílias e instituições. Compare choque externo imposto e conflito gerado por decisões. Mantenha o escopo em consequências sociais.

Distinga ocorrência, exposição de cada grupo, deslocamento e reconstrução posterior. O limiar documental de um conflito registrado pode ocultar danos em episódios menores.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Protocolo de conflito, período de paz e reconstrução de lares deslocados. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Negociação evita escalada.
- Êxodo entre países.
- Paz com dívidas pendentes.

## Critérios de aceite

- [ ] O modelo explica mudanças nos dois lados e concilia feridos, mortos e deslocados.
- [ ] Uma crise possui alternativas e a paz não apaga danos acumulados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Data histórica imposta conta como previsão ou vítima aparece em dois totais.
- **Retomada** — Classificar intervenção e reconciliar registros. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
