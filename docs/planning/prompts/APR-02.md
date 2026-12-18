# APR-02 — Montar uma referência matemática para transições agregadas

Execute apenas APR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-01
- **Branch** — `feat/apr-02-establish-constrained-aggregate-transitions`
- **Título do PR** — `feat(scales): establish constrained aggregate transitions`

## Objetivo

Montar uma referência matemática para transições agregadas. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare persistência, taxas por grupo e distribuições condicionais simples. Respeite população exposta, capacidade, saldos, dependência entre eventos e transições impossíveis. Defina incerteza fora do suporte.

Procure duas cidades que o resumo confunde. Na linha de ensino de R13 compare 1100 com 1010, tempo até adoção e classes por reflexão. Estime transições conjuntas admissíveis.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Modelo explícito interpretável e casos limite por janela. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- População zero.
- Taxa alta sem elegíveis.
- Migração simultânea à queda de produção.

## Critérios de aceite

- [ ] Contagens inteiras e balanços válidos em todos os casos controlados.
- [ ] A referência gera dispersão explicável em vários horizontes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Correção posterior mascara resultados impossíveis.
- **Retomada** — Restringir o suporte antes da amostragem. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
