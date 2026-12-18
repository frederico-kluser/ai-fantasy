# LAR-04 — Escriturar estoques, moeda e compromissos financeiros

Execute apenas LAR-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-01, ARQ-01
- **Branch** — `feat/lar-04-balance-household-ledgers`
- **Título do PR** — `feat(engine): balance household ledgers`

## Objetivo

Escriturar estoques, moeda e compromissos financeiros. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades inteiras, lançamentos correspondentes, reserva e liquidação parcial. Registre origens e destinos inclusive para produção e perda. Faça o primeiro empréstimo e seu vencimento.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Razão de recursos e consulta de saldo por pessoa ou família. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Pagamento parcial.
- Dois pagamentos simultâneos do saldo final.
- Perda de alimento reservado.

## Critérios de aceite

- [ ] Saldos fecham por recurso e fonte.
- [ ] Reaplicação de um pagamento preserva saldo e obrigação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Recurso criado sem origem ou débito duplicado.
- **Retomada** — Desfazer a transação pelo estado anterior e explicar a discrepância. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
