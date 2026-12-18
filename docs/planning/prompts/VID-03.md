# VID-03 — Modelar saúde funcional, lesões e recuperação

Execute apenas VID-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-02
- **Branch** — `feat/vid-03-represent-health-limits-and-recovery`
- **Título do PR** — `feat(life): represent health limits and recovery`

## Objetivo

Modelar saúde funcional, lesões e recuperação. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Trate doença, lesão, incapacidade, cuidados disponíveis e histórico de hábitos em estados funcionais abstratos. Defina efeitos sobre trabalho, convívio e autonomia sem simulação de órgãos.

Conte minutos de cuidado necessários, reservados e efetivamente recebidos. A capacidade de ajudar muda com trabalho, deslocamento lógico e outros dependentes.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Transições de saúde, restrições de atividade e cenários de cuidado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Lesão de trabalhador.
- Falta de cuidador.
- Recuperação no mesmo dia de um compromisso.

## Critérios de aceite

- [ ] Restrições decorrem de estado registrado e podem cessar.
- [ ] O mesmo sintoma percebido não revela automaticamente sua causa a terceiros.

## Bloqueios e retomada

- **Sinal de bloqueio** — Condição sem saída prevista ou diagnóstico onisciente.
- **Retomada** — Revisar transições e projeções privadas. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
