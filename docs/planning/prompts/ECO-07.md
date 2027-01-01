# ECO-07 — Transferir patrimônio preservando vínculos e direitos

## Retomada do protótipo arquivado

**O que já foi feito.** O [inventário de dezembro](<../archive/ROADMAP-legacy.md#trabalho-salvo>) registra a preparação de uma branch. Não há implementação comprovada de ECO-07 para reaplicar.

**O que falta.** Em [TRC-06](<TRC-06.md>), começar pela venda que preserva o emprego e o direito de uso. Conferir ofertas incompatíveis, doação sentimental e a separação entre posse, titularidade e uso em cada data. As instruções abaixo documentam a tarefa histórica.

Execute apenas ECO-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-06, ECO-05, PSI-05
- **Branch** — `feat/eco-07-transfer-valued-property-and-usage-rights`
- **Título do PR** — `feat(economy): transfer valued property and usage rights`

## Objetivo

Transferir patrimônio preservando vínculos e direitos. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele venda, doação, aluguel, deterioração e disputa. Permita que uma pessoa conserve o uso enquanto outra herda ou compra. Preserve proveniência e afeto individual.

Uma mudança de titularidade tem revisão esperada e efeitos recíprocos. Transporte, posse, propriedade e uso podem mudar em datas diferentes.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

História do moinho com cláusula de uso e inspeção dos titulares. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Venda com emprego preservado.
- Duas ofertas incompatíveis.
- Doação de bem sentimental.

## Critérios de aceite

- [ ] O histórico permite identificar proprietário, usuário e possuidor em cada data.
- [ ] Valor afetivo permanece privado e independe do preço.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma venda remove direito independente sem regra.
- **Retomada** — Rejeitar efeitos e separar os títulos. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
