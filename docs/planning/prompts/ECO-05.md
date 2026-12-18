# ECO-05 — Disputar orçamento entre moradia, consumo e lazer

Execute apenas ECO-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-03, ECO-04, PSI-07
- **Branch** — `feat/eco-05-plan-household-spending-and-shared-care`
- **Título do PR** — `feat(economy): plan household spending and shared care`

## Objetivo

Disputar orçamento entre moradia, consumo e lazer. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue objetivos materiais à renda, à poupança e à distribuição dentro da casa. Admita desacordo sobre prioridades, bens compartilhados e sacrifício por dependentes.

Diferencie crédito recebido, poupança, amortização e consumo. Projete o custo de moradia antes de tratar a renda inteira como disponível para lazer.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Orçamento por domicílio com efeitos individuais e motivos de compra. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Renda sobe sem moradia disponível.
- Responsável deixa de sair para pagar comida.
- Membros discordam sobre gasto.

## Critérios de aceite

- [ ] Consumo é atribuído a quem recebeu o benefício.
- [ ] Despesa registra custo de oportunidade e não ultrapassa recursos ou crédito.

## Bloqueios e retomada

- **Sinal de bloqueio** — Renda coletiva funciona como saldo integral de cada morador.
- **Retomada** — Separar autorização, caixa e consumo. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
