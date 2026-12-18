# POD-03 — Cobrar impostos e financiar bens comuns

Execute apenas POD-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — POD-01, ECO-06
- **Branch** — `feat/pod-03-account-for-dues-and-common-goods`
- **Título do PR** — `feat(economy): account for dues and common goods`

## Objetivo

Cobrar impostos e financiar bens comuns. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R10, R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Associe contribuinte, base de cálculo, cobrador e caixa público. Permita atraso, contestação, desvio registrado e gasto coletivo com benefício desigual. Inclua prestação de contas local.

Separe base de cálculo, cobrança, contestação, recebimento e despesa. Dez unidades devidas e seis recebidas deixam quatro em aberto.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Razão pública conciliada com o caixa das famílias e um serviço compartilhado. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Família isenta.
- Cobrança sem autoridade.
- Obra interrompida por falta de recursos.

## Critérios de aceite

- [ ] Receita pública fecha com pagamentos privados e pendências.
- [ ] Gasto exige recurso e o serviço consome tempo ou insumos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Receita duplicada ou benefício instantâneo sem execução.
- **Retomada** — Auditar cada lançamento e o calendário da obra. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
