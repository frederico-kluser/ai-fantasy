# LAR-07 — Demonstrar o primeiro mês de autonomia

Execute apenas LAR-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-03, LAR-05, LAR-06, ARQ-04
- **Branch** — `test/lar-07-verify-an-autonomous-household-month`
- **Título do PR** — `test(village): verify an autonomous household month`

## Objetivo

Demonstrar o primeiro mês de autonomia. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R04, R05, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Execute dois lares com uma casa alugada, um empréstimo e um encontro. Compare renda pontual e atrasada. Admita renegociação, atraso, ajuda, mudança ou permanência se explicáveis.

Aplique E1. No caso dirigido, salário 9, caixa zero, dívida 7 e prazo no último segundo do dia 15. O salário contratado pontual vem antes da cobrança. Um segundo de atraso deixa mora registrada. Use a percepção que o modo de conversa já fornece e repita a retratação com o modelo de crença ampliado em PSI-02.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Caso eval/village/first-month e relatório causal com duas ramificações. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 30 dias sem operador.
- Carregar no dia 15.
- Trocar apenas a data de pagamento.
- Executar os 96 cruzamentos de E1, reabrir no dia 15 e procurar perda de atraso, acesso, consentimento ou conhecimento. Avaliar ajuda espontânea em série separada.

## Critérios de aceite

- [ ] Evidência liga cada saldo, domicílio e crença final a eventos válidos.
- [ ] Retomada e execução direta coincidem sem IA e o ramo alternativo preserva o prefixo.
- [ ] Saldo 2 e nenhuma mora no controle pontual. O atraso continua auditável. Variações equivalentes produzem os mesmos recibos, tempos, crenças visíveis, agenda e sorteios.

## Bloqueios e retomada

- **Sinal de bloqueio** — Desfecho só aparece por roteiro forçado.
- **Retomada** — Revisar oportunidades e conservar o caso espontâneo. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
