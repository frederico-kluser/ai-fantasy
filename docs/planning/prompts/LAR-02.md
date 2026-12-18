# LAR-02 — Simular saídas, encontros e retorno a casa

Execute apenas LAR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-01
- **Branch** — `feat/lar-02-resolve-visits-and-local-encounters`
- **Título do PR** — `feat(engine): resolve visits and local encounters`

## Objetivo

Simular saídas, encontros e retorno a casa. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R04, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende jornada, visita, descanso e lazer. Separe autorização de entrada, presença e atenção. Modele mudança de local como evento lógico com tempo de indisponibilidade configurável.

Exija interseção comum de horário e lugar para o grupo inteiro. Casa e praça, praça e moinho, moinho e casa permitem cada dupla sem permitir o trio.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Agenda individual, índice de presença e eventos de encontro. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Visita com porta fechada.
- Dois compromissos coincidentes.
- Sair da oficina antes de um segredo.

## Critérios de aceite

- [ ] Uma pessoa não participa simultaneamente de encontros incompatíveis.
- [ ] Quem saiu não ganha lembranças do que ocorreu depois.

## Bloqueios e retomada

- **Sinal de bloqueio** — Presença duplicada ou informação à distância.
- **Retomada** — Invalidar o segundo ingresso e revisar os tempos. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
