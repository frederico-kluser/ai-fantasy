# BASE-04 — Escolher as hipóteses históricas e os controles

Execute apenas BASE-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `docs/base-04-preregister-historical-comparisons`
- **Título do PR** — `docs(eval): preregister historical comparisons`

## Objetivo

Escolher as hipóteses históricas e os controles. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R12, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Formule hipóteses sobre trabalho, riqueza, moradia, população e tecnologia. Delimite períodos, denominadores, mecanismos rivais, separação de dados e desfechos que enfraqueceriam cada hipótese.

Para cada padrão, declare população exposta, período, unidade e regra de observação. Registre pelo menos duas explicações compatíveis e a medida que as separaria.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/engineering/historical-validation.md com matriz de hipóteses e critérios de inconclusão. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Sociedade sem registro de preços.
- Períodos com fronteiras distintas.
- Choque observado só em uma série.

## Critérios de aceite

- [ ] Cada hipótese tem unidade, janela, referência simples e comparação fora do ajuste.
- [ ] Lacunas e vieses dos registros recebem tratamento explícito.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultados reservados já vistos na calibração.
- **Retomada** — Isolar outra amostra e declarar a contaminação. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
