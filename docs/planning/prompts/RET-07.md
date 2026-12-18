# RET-07 — Medir fidelidade com histórias ocultadas

Execute apenas RET-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-06
- **Branch** — `test/ret-07-evaluate-hidden-interval-reconstruction`
- **Título do PR** — `test(return): evaluate hidden interval reconstruction`

## Objetivo

Medir fidelidade com histórias ocultadas. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Oculte dias, anos e décadas de vilas executadas diretamente. Entregue somente dados permitidos. Avalie invariantes, perfis individuais, redes, sequências de eventos, custo e divergências frente a uma atribuição simples.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Relatório cego por duração, grupo, custo e tipo de incompatibilidade. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Memórias antigas.
- Período de crise e migração.
- Dois passados diferentes igualmente válidos.

## Critérios de aceite

- [ ] Zero violação de fatos fixos ou de conservação e toda história aceita é reproduzível.
- [ ] Qualidade distribucional e cobertura são avaliadas sem exigir recuperar um único passado oculto.

## Bloqueios e retomada

- **Sinal de bloqueio** — Contaminação do intervalo oculto ou custo inviável.
- **Retomada** — Segregar a amostra e restringir o horizonte divulgado. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
