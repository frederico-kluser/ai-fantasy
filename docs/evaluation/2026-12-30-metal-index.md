# Índices de memória e ramificações de história na GPU local

## Plano de testes

1. Na reserva compartilhada do M1, manter 257 posições do índice com sentinelas até o primeiro lançamento. Executar a operação Index do kernel Rust antes de Step, com permissão e conclusão próprias. Comparar a permutação completa e todos os bytes próximos. Recusar ausência de escrita, última linha incorreta, alteração no cabeçalho, endereço trocado e operação prematura. Garantir que os dois passos usam o resultado residente e preservam o anel de cópias.
2. Submeter os três casos de Branch do corpus de história em lotes de 64, 128 e 256 threads. Exigir as seis palavras esperadas nas duas respostas aceitas e Conflict sem palavras no terceiro caso. Recusar tabela incompleta, resposta com tamanho errado e alteração nos dados de controle. Confirmar 22 referências, 12 controles e 1.025 linhas mistas por largura no dispositivo físico e no PTX simulado.
3. Repetir em duas raízes a compilação das bibliotecas Metal, verificar suas identidades e conferir que as mudanças preservaram as outras operações, os limites de admissão e os prazos.
4. A expansão de `(0..2).all` no compilador precisa comparar o segundo valor do par quando o primeiro for igual. Acrescentar um lote independente com divergência apenas no segundo valor, além de um corte zero que deve produzir `Missing` sem dados.

## Conferência em 30/12/2026

A combinação com a [publicação de revisões](<../engineering/native-publication.md>) passou no compilador fixado, em dois diretórios independentes. A biblioteca de história mede 21.139 bytes. O kernel de memória continua no mesmo módulo de VRM-05. O adaptador agora escolhe `Index` antes dos dois comandos `Step`. O comando inicial tem permissão própria e não recebe endereços da candidata ou dos temporários.

| Artefato | SHA-256 |
| --- | --- |
| `memory.metallib` | `e3478cada7b8b7bf900aa0670ac15da411d0d57f1376978ffb11f35f20b3c9ca` |
| `history.metallib` | `354a3561e080441250991501c44b72c58aad8636e5b4c19b12335e831c8a30b6` |
| PTX revisado de história | `7b5e5a886038ef2fa71c6acf8cf8bcc7e57e0f696ec2eaa3ad812551c5123a79` |

No Apple M1 de 16 GiB com macOS 27.2, `bash kernels/metal/check.sh` executa primeiro a sonda de memória e depois os [vetores públicos](<../../eval/native/history.txt>). O supervisor verificou a permutação de 256 a 0, inclusive a linha isolada no último grupo, as bordas e o cabeçalho antes de avançar. O índice permaneceu na posição original, entre os deslocamentos 2.952 e 3.980, com o fim excluído. As duas gerações usaram a mesma coluna temporária no deslocamento 6.824. O anel concluiu as sete cópias. O relatório dos 64 eventos de publicação por largura preservou integralmente a sequência de VRM-05.

A regra [Branch](<../../kernels/src/history/identity.rs>) tem três vetores no corpus. A primeira sequência divergiu no segundo par e devolveu `[1, 2, 1, 2, 12, 13]`. Para sequências idênticas, o segundo campo foi `u32::MAX`. Identidades de origem distintas produziram `Conflict`. Uma segunda tabela incompleta devolveu `Invalid`. A alteração de um único valor no fim do segundo par produziu `[1, 2, 3, 4, 10, 11]`. O corte zero foi recusado com `Missing`. Toda recusa deixou a saída vazia.

No Linux x86-64 isolado, o mesmo exemplo percorreu os casos de história com o PTX no PantheonSim 0.2.3, segundo o [procedimento da comparação anterior](<2026-12-30-metal-history.md#comparação-funcional-com-ptx>). A configuração virtual representou uma RTX 4080 com 8.188 MiB e a árvore foi montada somente para leitura durante a execução. O adaptador experimental fica fora da distribuição.

```text
Metal index rows=257 width=64 verified
Metal index rows=257 width=128 verified
Metal index rows=257 width=256 verified
Metal history width=64 references=22 controls=12 branch_edges=2 mixed=1025 verified
Metal history width=128 references=22 controls=12 branch_edges=2 mixed=1025 verified
Metal history width=256 references=22 controls=12 branch_edges=2 mixed=1025 verified
Cuda history width=64 references=22 controls=12 branch_edges=2 mixed=1025 verified
Cuda history width=128 references=22 controls=12 branch_edges=2 mixed=1025 verified
Cuda history width=256 references=22 controls=12 branch_edges=2 mixed=1025 verified
```

A [receita local](<../engineering/native-metal.md#execução-local>) exige o supervisor e o binário da mesma revisão. Esta comparação abrange seis das treze operações de história. Os laudos de tempo e consumo da RTX permanecem pendentes. A vila completa continua exigindo os kernels CUDA.
