# ECO-09 — Auditar uma economia doméstica durante uma década

Execute apenas ECO-09 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-08, DIL-03
- **Branch** — `test/eco-09-verify-household-accounts-across-a-decade`
- **Título do PR** — `test(economy): verify household accounts across a decade`

## Objetivo

Auditar uma economia doméstica durante uma década. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Siga renda, consumo, produção, dívida, saúde, lazer e transferência geracional. Confronte os totais anuais com a soma de eventos. Reproduza a venda do moinho sob duas perspectivas.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Relatório de balanço anual, trajetórias da família e primeira divergência do par. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Fechar dez balanços.
- Reiniciar após venda.
- Alternar apenas acesso do irmão à cláusula.

## Critérios de aceite

- [ ] Zero resíduos de recursos sem origem e destino.
- [ ] O observador consegue distinguir preço, motivos privados e crença do irmão.

## Bloqueios e retomada

- **Sinal de bloqueio** — Balanço global fecha escondendo erro individual.
- **Retomada** — Reconciliar contas por titular e evento. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
