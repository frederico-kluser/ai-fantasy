# ECO-08 — Resolver dívidas e heranças entre gerações

Execute apenas ECO-08 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-07, VID-07
- **Branch** — `feat/eco-08-settle-estates-and-disputed-succession`
- **Título do PR** — `feat(economy): settle estates and disputed succession`

## Objetivo

Resolver dívidas e heranças entre gerações. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie bens, passivos, dependentes, copropriedade e regras locais aplicáveis na data. Deixe disputas abertas quando a norma for insuficiente e registre a custódia provisória.

Use cotas inteiras e restos auditáveis na partilha. Quando faltar herdeiro elegível, aplique a regra do período ou registre impasse.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Fluxo sucessório versionado com extratos de antes e depois. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Herança sem sucessor.
- Casa compartilhada.
- Dívida maior que o patrimônio.

## Critérios de aceite

- [ ] Nenhum bem some nem se duplica ao encerrar o inventário.
- [ ] Soma repartida e resíduos inteiros têm destinação explícita.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sucessão circular ou partilha cria saldo.
- **Retomada** — Manter custódia e apresentar as reivindicações conflitantes. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
