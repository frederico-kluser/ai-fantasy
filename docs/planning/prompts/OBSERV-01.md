# OBSERV-01 — Criar e acompanhar uma vila no navegador

Execute apenas OBSERV-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-01, ARQ-04
- **Branch** — `feat/observ-01-control-village-campaigns-without-model-access`
- **Título do PR** — `feat(web): control village campaigns without model access`

## Objetivo

Criar e acompanhar uma vila no navegador. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ofereça configuração manual, semente, avanço por data, pausa, cancelamento e retomada. Exponha progresso, última data confirmada e problemas de validação. A execução longa deve permitir interação.

Exiba o último instante confirmado durante processamento e recuperação. Pausar a atualização visual deve preservar o tempo simulado e permitir navegação por teclado.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Página de vila local com protocolo assíncrono, sem substituir o playground atual. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Iniciar sem chave.
- Pausar durante lote.
- Reabrir com outra modalidade ativa.

## Critérios de aceite

- [ ] O progresso corresponde ao último estado consolidado.
- [ ] Operação cancelada deixa campanha recuperável e os controles funcionam por teclado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Interface apresenta data além do estado salvo.
- **Retomada** — Exigir confirmação do executor antes de publicar. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
