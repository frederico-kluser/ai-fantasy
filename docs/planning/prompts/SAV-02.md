# SAV-02 — Gravar comandos e consequências confirmadas

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 042 de 136.
- **Pré-requisito** — [SAV-01](<SAV-01.md>) integrada e comprovada.
- **Branch** — `feat/sav-02-journal-committed-events`.
- **Título do PR** — `feat(sav): journal committed events`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## Trabalho anterior

**O que já foi feito.** A [correção do diário e das publicações](<../../evaluation/2026-12-27-legacy-comparison.md#diário-e-publicações>) preserva a resposta de um pedido confirmado e a precedência do conflito de revisão.

**O que falta.** Revalidar `archive` na RTX e demonstrar, no diário segmentado, que interrupção, reenvio e truncamento conservam exatamente o prefixo confirmado. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Comandos, recibos e fatos selados em lotes identificados por revisão.
- **Entrega** — Diário segmentado e procedimento de localização do prefixo válido.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

A GPU emite páginas imutáveis de fatos com ID, revisão, causa e visibilidade. O host grava entradas aceitas e recusas auditáveis em segmentos ordenados com contagens e referência ao segmento anterior. Distinguir intenção recebida de efeito publicado e de diagnóstico transitório.

## Testes obrigatórios

1. Enviar a mesma ordem duas vezes e gravar um único efeito lógico.
2. Interromper a escrita no meio de um registro e manter visível o prefixo íntegro.
3. Trocar dois segmentos de posição e detectar a ruptura.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda revisão aceita referencia exatamente os registros correspondentes, sem saltos ou duplicatas.
- [ ] Uma cauda incompleta ou fora de sequência jamais promove uma intenção a fato confirmado.
- [ ] Todo segmento fora de ordem informa o primeiro elo rompido e deixa o prefixo anterior consultável.

## Evidência e retomada

Anexar diário comentado e offsets de último registro válido. Em lacuna, interromper no segmento anterior e conservar a cauda para diagnóstico.

**Bloqueio.** Qualquer pendência em `SAV-02` impede [SAV-03](<SAV-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
