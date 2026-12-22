# SAV-03 — Publicar checkpoints resistentes a interrupções

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 043 de 136.
- **Pré-requisito** — [SAV-02](<SAV-02.md>) integrada e comprovada.
- **Branch** — `feat/sav-03-publish-durable-checkpoints`.
- **Título do PR** — `feat(sav): publish durable checkpoints`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Raiz publicada, páginas alteradas, diário correspondente e destino admitido.
- **Entrega** — Checkpoint durável com índice, manifesto, geração anterior e regra de publicação.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Escrever páginas novas em geração temporária no mesmo volume. Sincronizar os arquivos e o diretório na ordem definida, validar a cadeia e publicar o manifesto por substituição atômica. Manter o manifesto anterior recuperável. Só confirmar durabilidade ao chamador após o último passo.

## Testes obrigatórios

1. Simular uma queda antes e depois de cada sincronização e troca de manifesto.
2. Simular escrita curta e disco sem espaço sem consumir o volume real.
3. Abrir em leitor concorrente enquanto a raiz é publicada.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada reinício recupera integralmente a revisão anterior ou a nova, jamais uma mistura.
- [ ] Zero confirmações duráveis antecipadas e pelo menos uma revisão válida preservada em cada falha de atualização.
- [ ] Após a última confirmação durável, toda queda testada recupera a nova revisão sem depender de arquivo temporário aberto.

## Evidência e retomada

Publicar tabela de pontos de corte, retorno da API e revisão reaberta. Corrigir a ordem de sincronização em qualquer falso sucesso.

**Bloqueio.** Qualquer pendência em `SAV-03` impede [SAV-04](<SAV-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
