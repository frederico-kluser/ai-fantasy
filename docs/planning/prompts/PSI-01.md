# PSI-01 — Separar a história da memória dos moradores

Execute apenas PSI-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — LAR-03, ARQ-02
- **Branch** — `feat/psi-01-separate-public-history-from-personal-memory`
- **Título do PR** — `feat(mind): separate public history from personal memory`

## Objetivo

Separar a história da memória dos moradores. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mantenha fatos íntegros no arquivo. Dê a cada pessoa cópias parciais com fonte, fidelidade, importância e esquecimento. Preserve referências antigas necessárias a obrigações.

Conserve o registro causal e dê a cada morador cópias com alcance, precisão, tempo e procedência próprios. A lembrança pode perder o detalhe de uma quitação ou o nome da fonte. O arquivo e os direitos continuam íntegros.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Índice de episódios privados e leitor de fatos históricos por permissão. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ultrapassar as 50 lembranças de transição antigas.
- Esquecer detalhe de uma dívida.
- Reabrir episódio de infância.
- Ocultar a origem numa cópia fraca, esquecer um empréstimo e consultar o saldo em separado.

## Critérios de aceite

- [ ] Esquecimento individual preserva arquivo e dívida.
- [ ] Resumo de memória não revela autor oculto nem outras versões privadas.
- [ ] A conta preserva a obrigação. Nenhum detalhe esquecido reaparece por acesso à cópia de outro morador.

## Bloqueios e retomada

- **Sinal de bloqueio** — Consulta por ID contorna a perspectiva.
- **Retomada** — Negar leitura e verificar a projeção mínima. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
