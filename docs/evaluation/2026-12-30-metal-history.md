# Cinco operações de história no Apple M1

[API e execução](<../engineering/native-metal.md>) · [Compilador](<../../kernels/metal/README.md>) · [Corpus](<../../eval/native/history.txt>) · [Verificador](<../../crates/engine/examples/check_rules/local.rs>)

## Resultado de 30/12/2026

O Apple M1 físico, com 16 GiB e macOS 27.2, executou os 19 casos da tabela em blocos de 64, 128 e 256 threads. Em cada largura, o exemplo verificou a regra, o estado e todas as palavras de saída. As seis recusas retornaram zero valores. As três larguras também passaram com dez controles e um lote de 1.025 chamadas em ordem inversa e repetida. A execução usou o supervisor local com prazo e pressão monitorados.

| Operação | Linhas do corpus | Aceitas | Recusadas |
| --- | --- | ---: | ---: |
| Draw | 19 a 26 | 3 | 5 |
| Counter | 27 | 1 | 0 |
| Reconstruct | 58 a 61 | 4 | 0 |
| Join | 62 e 63 | 2 | 0 |
| Reflection | 75 a 78 | 3 | 1 |

Cada par de controle tem uma entrada vazia e outra válida da mesma regra. A primeira exige a recusa por entrada inválida. A segunda deve conservar integralmente o resultado do corpus. O valor zero em `Join` na linha 63 é uma decisão válida. A biblioteca também rejeita regra alheia, recusa com dados, comprimento de saída inválido e pedido sem supervisor.

## Reprodução

Na raiz, execute `bash kernels/metal/check.sh`. A suíte de compilação separada `python3 -B kernels/metal/test_build.py` passou em 11 testes, incluindo duas compilações isoladas com os mesmos bytes. O compilador do perfil é o Rust 1.100.1 com Apple Metal 32023.921. A nova biblioteca tem 17.907 bytes.

```text
history.txt sha256=175194be8f379ac60f816fe50a9a470de7f7be970887639d230791469b8f4b1c
history.ll sha256=59576976e5bf7470476f361183d1c5a2f6cb027613a9c8b8fcc797a1a4f6faa9
air.ll sha256=654ba956bf1b06e7b3d910982c63bd5b3f25a1a10b3b1575a2ade9f953e99f85
history.metallib sha256=e364caa8709e2df2cc923125b62c3d9612da1a1071ee0cd1728bd1d929c3eca4
Metal history width=64 references=19 controls=10 mixed=1025 verified
Metal history width=128 references=19 controls=10 mixed=1025 verified
Metal history width=256 references=19 controls=10 mixed=1025 verified
```

## Comparação funcional com PTX

O mesmo exemplo passou sob o PantheonSim 0.2.3 isolado sem rede em Linux x86-64, com a cópia de ensaio montada para leitura. A configuração representou uma RTX 4080 com 8.188 MiB. A cópia experimental usou o adaptador de simulação de lotes com a seleção CUDA local e prazo ampliado. O PTX de história foi lido do manifesto revisado. O simulador ficou separado da biblioteca distribuída.

```text
history/hermeneutic_kernels.ptx sha256=7b5e5a886038ef2fa71c6acf8cf8bcc7e57e0f696ec2eaa3ad812551c5123a79
Cuda history width=64 references=19 controls=10 mixed=1025 verified
Cuda history width=128 references=19 controls=10 mixed=1025 verified
Cuda history width=256 references=19 controls=10 mixed=1025 verified
```

A comparação cobre essas cinco operações. As outras oito da família, o mês de dois lares, as cenas e a vila continuam fora do perfil Metal. A qualificação física na RTX e os recibos do roteiro permanecem pendentes.
