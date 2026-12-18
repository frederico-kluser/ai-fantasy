# ARQ-02 — Criar pontos de restauração e replay incremental

Execute apenas ARQ-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-01, TEM-05
- **Branch** — `feat/arq-02-restore-versioned-village-checkpoints`
- **Título do PR** — `feat(engine): restore versioned village checkpoints`

## Objetivo

Criar pontos de restauração e replay incremental. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R05 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Capture estado, relógio, agenda, sorteios, versões e posição do registro. Reaplique só o trecho posterior. Defina assinatura canônica e verificação por segmento.

Inclua no ponto de restauração agenda lógica, cancelamentos, relógios e seus restos, reservas, versões, posições de leitura, sorteios e contatos entre cidades. Use um manifesto confirmado. Reaplique por páginas e compare causas, efeitos e hash com a leitura integral.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Codec de instantâneos, política de compatibilidade e arquivo de exemplo. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Reabrir no aniversário.
- Corromper um segmento.
- Abrir com versão desconhecida.
- Salvar no dia 15, truncar o último bloco numa cópia e alterar a versão em outra.

## Critérios de aceite

- [ ] Reprodução integral e retomada convergem ao mesmo hash e próximo sorteio.
- [ ] Corrupção identifica o primeiro segmento inválido e preserva o último íntegro.
- [ ] A última raiz íntegra permanece legível. A restauração válida preserva a próxima escolha e aponta a primeira divergência em caso de corrupção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Instantâneo omite agenda ou versão.
- **Retomada** — Desabilitar sua publicação e reconstruir pela trilha verificada. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
