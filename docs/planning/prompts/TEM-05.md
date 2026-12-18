# TEM-05 — Executar até uma data sem varrer segundos vazios

Execute apenas TEM-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-04, BASE-03
- **Branch** — `feat/tem-05-advance-the-village-to-a-target-instant`
- **Título do PR** — `feat(engine): advance the village to a target instant`

## Objetivo

Executar até uma data sem varrer segundos vazios. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Integre agenda, decisões e horizontes. Separe pausa do operador, término do intervalo, ausência de eventos e falha. Compare saltos com uma implementação de referência de passos curtos.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

API de avanço puro, contadores passivos e cenário de um mês. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Um dia em quatro avanços.
- Ano vazio.
- Interrupção no meio de eventos simultâneos.

## Critérios de aceite

- [ ] Avanço integral e dividido produzem o mesmo estado e histórico causal.
- [ ] Nenhum evento posterior ao limite é consumido.

## Bloqueios e retomada

- **Sinal de bloqueio** — Salto atravessa um limiar relevante.
- **Retomada** — Agendar a primeira mudança anterior ao limite e comparar os rastros. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
