# ECO-06 — Ligar promessas financeiras a crédito e inadimplência

Execute apenas ECO-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-04, DIL-01, MEN-04
- **Branch** — `feat/eco-06-reconcile-loans-and-missed-payments`
- **Título do PR** — `feat(economy): reconcile loans and missed payments`

## Objetivo

Ligar promessas financeiras a crédito e inadimplência. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Registre credor, objeto, termos, risco percebido, vencimento, garantias, cobrança, quitação e renegociação. Separe reputação de prova do contrato e obrigação financeira de compromisso afetivo.

Conserve a identidade da obrigação na renegociação. Encargos, pagamento e perdão afetam os dois lados uma única vez, com os termos anteriores preservados.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Contrato de crédito e comparação do saldo antes e depois de cada ato. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Pagamento antecipado.
- Parcela em atraso renegociada.
- Rumor de quitação.

## Critérios de aceite

- [ ] Cada obrigação tem saldo e termos rastreáveis.
- [ ] Renegociação substitui apenas os direitos acordados e o rumor não quita dívida.

## Bloqueios e retomada

- **Sinal de bloqueio** — Dívida duplicada ou crédito com informação privada do devedor.
- **Retomada** — Rever evidência e identificador da obrigação. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
