# BASE-01 — Fixar o contrato observável da vila

Execute apenas BASE-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — Nenhuma
- **Branch** — `docs/base-01-specify-village-outcomes-and-boundaries`
- **Título do PR** — `docs(product): specify village outcomes and boundaries`

## Objetivo

Fixar o contrato observável da vila. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R14, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Descreva campanha, morador persistente, instituição, época e observador. Compare as regras D-09 a D-21 nas duas modalidades e separe fato público, conhecimento privado e relato. Explicite os parâmetros iniciais da vila.

Separe a trajetória com entradas fixadas, a reconstrução com escolhas ainda livres e a leitura por observador. A fundação admite de 100 a 300 moradores. Depois valem nascimentos, óbitos e fluxos, com população em trânsito explícita. Um limite técnico registra interrupção e a última revisão íntegra.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/architecture/village.md com matriz por modo e dois exemplos narrados de uma cobrança. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Cobrança sem jogador.
- Relato pedido dez anos depois.
- Premissa textual tentando fixar um resultado.
- Fundar com 300 pessoas, registrar seis nascimentos, dois óbitos e uma entrada. Tentar cortar o excedente e usar uma legenda para criar um evento.

## Critérios de aceite

- [ ] Cada autoridade de escrita aparece uma vez e o mundo progride sem modelos.
- [ ] Cada uma das 20 escolhas aponta a uma evidência futura e a um limite.
- [ ] O resultado é 305 e nenhum dado narrativo entra no estado. O contrato especifica quando a repetição exige igualdade exata e quando há várias histórias possíveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma escolha altera sessões antigas ou exige um narrador para avançar.
- **Retomada** — Separar as modalidades e registrar a divergência. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
