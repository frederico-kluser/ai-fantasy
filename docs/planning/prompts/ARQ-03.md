# ARQ-03 — Persistir campanhas longas sem um único envio gigante

Execute apenas ARQ-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-02
- **Branch** — `feat/arq-03-store-village-histories-in-recoverable-chunks`
- **Título do PR** — `feat(server): store village histories in recoverable chunks`

## Objetivo

Persistir campanhas longas sem um único envio gigante. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente gravação local em blocos com tamanho verificado, índice atômico, revisão esperada e confirmação. Diferencie arquivo histórico, projeção privada e cache de apresentação.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Rotas locais, repositório de blocos e guia de recuperação em docs/engineering/. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda entre bloco e índice.
- Dois escritores na mesma revisão.
- Carga que supera 32 MiB no total.

## Critérios de aceite

- [ ] Leitor sempre encontra a última revisão completa.
- [ ] Retomar envio evita duplicatas e respeita limite por requisição sem registrar conteúdo sensível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ponteiro para bloco ausente ou gravação sobre revisão nova.
- **Retomada** — Manter índice anterior e identificar conflito. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
