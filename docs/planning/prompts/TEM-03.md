# TEM-03 — Ordenar, cancelar e reagendar eventos

Execute apenas TEM-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-01
- **Branch** — `feat/tem-03-schedule-deterministic-village-events`
- **Título do PR** — `feat(engine): schedule deterministic village events`

## Objetivo

Ordenar, cancelar e reagendar eventos. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina a agenda lógica e sua ordem de processamento. Controle cancelamento, reagendamento e cascatas com diagnóstico da origem.

Ordene por segundo, onda causal, fase, identidade do evento e revisão. A identidade estabiliza a fila. A disputa por direitos cabe a TEM-04. Compare busca linear e heap mínimo em carga dinâmica. Para lotes conhecidos, inclua grade e ordenação. Invalide revisões superadas e limite eventos e filhos por instante.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Fila pura, protocolo de cancelamento e exemplos de desempate. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vencimento simultâneo a uma transferência.
- Cancelar alarme duas vezes.
- Evento que se agenda sem avançar.
- Agendar no segundo 86.399, cancelar a revisão anterior, inverter a inserção e disparar um ciclo instantâneo.

## Critérios de aceite

- [ ] Reagendamento invalida a entrada antiga.
- [ ] Toda cascata termina ou devolve erro reproduzível antes de publicar estado parcial.
- [ ] As agendas válidas coincidem até o último segundo incluído. O ciclo devolve a cadeia de causas e a revisão anterior sem adiar artificialmente o evento.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ordem depende de coleção ou há ciclo silencioso.
- **Retomada** — Isolar o instante e declarar a prioridade. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
