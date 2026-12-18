# ECO-04 — Formar preços em mercados locais

Execute apenas ECO-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-02, LAR-04
- **Branch** — `feat/eco-04-clear-local-bids-and-offers`
- **Título do PR** — `feat(economy): clear local bids and offers`

## Objetivo

Formar preços em mercados locais. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R03, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente propostas de compra e venda com estoque, reserva de fundos, prazo e informação local. Registre preço realizado separadamente de expectativa e preço pedido. Especifique desempate.

Tome preço anunciado como referência. Para grão homogêneo compare o leilão periódico de R10, um lado e uma unidade por participante. Reserve estoque e fundos, liquide pares elegíveis e registre as ordens recusadas. Compare ordenação completa com índice, usando as mesmas chaves de desempate.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Mercado de grãos com extrato de operações e ofertas vencidas. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mercado sem vendedores.
- Empate pelo último lote.
- Proposta acima do saldo.
- Permutar os quatro livros do ensaio em 720 + 720 + 720 + 6 arranjos, incluir livro vazio e impedir negócio pelo próprio titular.

## Critérios de aceite

- [ ] Toda venda transfere moeda e quantidade uma vez.
- [ ] Dias sem negócio conservam ausência de preço observado.
- [ ] Os pares coincidem nas 2.166 permutações. Os preços dos quatro controles são 9, 8, ausente e ausente. Sem troca inexiste cotação realizada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ordem de inserção define vencedor ou oferta cria preço fictício.
- **Retomada** — Fixar desempate e separar séries. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
