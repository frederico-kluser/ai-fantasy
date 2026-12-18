# RET-06 — Permitir trocar de cidade e investigar a ausência

Execute apenas RET-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-05, REG-06, OBSERV-02
- **Branch** — `feat/ret-06-navigate-reconstructed-city-histories`
- **Título do PR** — `feat(web): navigate reconstructed city histories`

## Objetivo

Permitir trocar de cidade e investigar a ausência. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R02, R14, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Exiba data de saída, duração ausente, resultados agregados e progresso da reconstrução. Permita cancelar antes da consolidação. Marque procedência para o inspetor e restrinja a narrativa ao conhecimento cabível.

Consultar Porto e Vale em ordem inversa preserva a mesma história consolidada. Uma troca explícita de foco exige um comando próprio. Cancelar a prévia preserva a última revisão.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Fluxo local de ida, retorno, reabertura e inspeção de um dia antigo. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Alternar A e B três vezes.
- Voltar no mesmo instante.
- Reabrir conversa já materializada.

## Critérios de aceite

- [ ] Segundo acesso mantém a história consolidada sem novo sorteio.
- [ ] Cancelar deixa um foco válido e as restrições externas intactas.

## Bloqueios e retomada

- **Sinal de bloqueio** — A simples leitura cria um segundo passado.
- **Retomada** — Usar identidade da janela e bloquear escrita concorrente. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
