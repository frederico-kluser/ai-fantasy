# ARQ-04 — Abrir ramos independentes da mesma campanha

Execute apenas ARQ-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-03
- **Branch** — `feat/arq-04-fork-village-histories-without-shared-writes`
- **Título do PR** — `feat(server): fork village histories without shared writes`

## Objetivo

Abrir ramos independentes da mesma campanha. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R05 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ancestral, posição de corte e política das sementes. Preserve a parte comum somente para leitura. Reabra ramos em ordens opostas e detalhe a origem de cada um.

Compartilhe somente prefixos imutáveis. Separe a identidade do ramo, usada em arquivos e caches, da chave comum escolhida para um choque pareado.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Comando de ramificação, manifesto e comparação de dois ramos. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Bifurcar antes do vencimento.
- Avançar apenas o segundo ramo.
- Restaurar o primeiro após fechar ambos.

## Critérios de aceite

- [ ] Prefixos coincidem até o corte.
- [ ] Nenhum efeito, cache ou escrita posterior atravessa a fronteira entre ramos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Colisão de identidade entre campanhas.
- **Retomada** — Separar as chaves de armazenamento da identidade simulada. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
