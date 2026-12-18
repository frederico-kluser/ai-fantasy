# PSI-04 — Formar traços a partir da infância e da convivência

Execute apenas PSI-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — VID-04, PSI-03
- **Branch** — `feat/psi-04-develop-traits-through-lived-experience`
- **Título do PR** — `feat(mind): develop traits through lived experience`

## Objetivo

Formar traços a partir da infância e da convivência. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Combine predisposição, educação, hábitos, modelos sociais observados e experiências acumuladas. Diferencie tendência de mudança persistente e deixe auditável a janela de formação.

Compare duas infâncias com a mesma predisposição inicial e acesso diferente ao ensino. Distinga resposta passageira do valor que persiste na vida adulta.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Histórico de formação de traços com controles de influência familiar. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Irmãos criados separados.
- Evento isolado contra padrão recorrente.
- Mudança de cuidador.

## Critérios de aceite

- [ ] Cada mudança duradoura tem evidências e limites.
- [ ] Crianças expostas ao mesmo ambiente podem apresentar trajetórias diferentes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um ato passageiro fixa personalidade sem critério.
- **Retomada** — Conferir limiar, recorrência e tempo decorrido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
