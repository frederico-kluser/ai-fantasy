# SAV-07 — Ler versões compatíveis e isolar migrações

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 047 de 136.
- **Pré-requisito** — [SAV-06](<SAV-06.md>) integrada e comprovada.
- **Branch** — `feat/sav-07-migrate-archive-versions`.
- **Título do PR** — `feat(sav): migrate archive versions`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Manifesto antigo, versão de destino e mapa explícito de compatibilidade.
- **Entrega** — Leitor com diagnóstico e migração em cópia que preserva o material original.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Definir tabela de leitura, continuidade e conversão entre duas versões sintéticas do novo formato. Converter em cópia com mapa de campos e regras explícitas. Exigir validação na GPU antes de permitir avanço. Recusar arquivos do protótipo sem conversor comprovado.

## Testes obrigatórios

1. Migrar uma página com campo novo de valor padrão e conferir os fatos originais.
2. Usar regra de calendário incompatível e permitir apenas a operação documentada.
3. Interromper a conversão e comparar o original byte a byte.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todo par de versões testado termina em leitura, conversão verificada ou recusa específica.
- [ ] Zero migrações no lugar e nenhuma mudança silenciosa de sorteios, saldos ou versão de regra.
- [ ] O diagnóstico de incompatibilidade identifica as duas versões e informa se a leitura sem continuação é segura.

## Evidência e retomada

Anexar matriz de versões e procedimento de retorno. Se a regra não puder ser traduzida, declarar incompatibilidade e manter o original.

**Bloqueio.** Qualquer pendência em `SAV-07` impede [SAV-08](<SAV-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
