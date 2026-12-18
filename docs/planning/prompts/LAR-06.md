# LAR-06 — Disputar tempo entre jornada, descanso e lazer

Execute apenas LAR-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, LAR-04
- **Branch** — `feat/lar-06-allocate-daily-time-and-earnings`
- **Título do PR** — `feat(engine): allocate daily time and earnings`

## Objetivo

Disputar tempo entre jornada, descanso e lazer. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R04, R06 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Monte alternativas compatíveis com renda, horários, cansaço, presença dos amigos e preferências. Defina as primeiras rotinas de trabalho, refeição e lazer sem prescrever uma ocupação universal.

No controle de dois blocos, A ganha 8 ao dormir e 15 no turno seguinte se descansou. B ganha 10 ao dormir. Cada descanso rende uma vez. Cama e oficina admitem usos paralelos. Compare escolha imediata, sorteio entre os dois e reserva com prazo, respeitando a informação que cada um possui.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Escolha diária mínima e demonstrativo de tempo, renda e despesas. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dia livre com amigos ausentes.
- Hora extra contra descanso.
- Entrada proibida em local de lazer.
- Usar um bloqueio global que limita o máximo a 23 e permitir renovação sem uso. Repetir 100 disputas simétricas com prioridade de espera.

## Critérios de aceite

- [ ] Tempo disponível fecha por dia e renda exige atividade ou origem prevista.
- [ ] O diário permite identificar o custo da alternativa preterida.
- [ ] O controle imediato dá 18, o aleatório tem esperança 25,5 e a enumeração legal permite 33. A alternância dá 50 usos por pessoa neste par fechado e nenhuma sobreposição exclusiva.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas remunerações para a mesma jornada ou lazer sem acesso.
- **Retomada** — Identificar o recurso agendado em duplicidade. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
