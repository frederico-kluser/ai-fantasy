# RIG-03 · Concorrência na limpeza dos testes de histórico

[Bloqueio 167](https://github.com/frederico-kluser/ai-fantasy/issues/167) · [Correção 168](https://github.com/frederico-kluser/ai-fantasy/pull/168) · [Recibo preservado](<2026-12-22-rig-03-gpu.md>) · [Procedimento](<../engineering/native-evidence.md#isolamento-dos-históricos-de-teste>)

## Ocorrência e hipótese

Em 22/12/2026 às 23h00 UTC, a revalidação de RIG-03 na branch da RIG-07 falhou em `History::drop`, sobre a base `b18cca750b8d49dcf107f45ad2ef129fe71304ff`. O cenário `given_acceptance_after_failure_when_checked_then_the_gap_blocks_the_queue` verificou a recusa da lacuna, mas a remoção do repositório sintético recebeu `DirectoryNotEmpty`, erro 39 do Linux. A pasta continha um arquivo `.git/objects/pack/tmp_rev_*` de 708 bytes. O impedimento parou o trabalho de RIG-07. A consulta online retornou `RIG-07 RIG-03 regressão aberta`.

O vestígio é compatível com uma escrita concorrente do empacotador do Git. A primeira ocorrência não tinha rastreamento de processos. O ensaio abaixo mostra o potencial de concorrência e permite exigir a ausência do escritor assíncrono independentemente do momento da remoção.

## Como reproduzir o controle

Usar Linux x86-64, Rust 1.100.1 e Git 2.55.0. Executar com o [orçamento supervisionado](<../engineering/gpu-qualification.md#orçamento-verificável>). Preparar a versão de teste com Cargo. Aplicar as opções de pressão somente ao executável dos testes, em uma pasta temporária própria. Conservar o rastro bruto localmente porque ele pode conter caminhos da máquina. Usar um diretório novo em cada medição.

```bash
set -eu
scratch=$(mktemp -d)
exe=$(cargo test --frozen -p xtask --test roadmap --no-run --message-format=json |
  jq -r 'select(.executable!=null and .target.name=="roadmap")|.executable')
env TMPDIR="$scratch" GIT_TRACE2_EVENT="$scratch/trace" \
  GIT_CONFIG_COUNT=3 \
  GIT_CONFIG_KEY_0=maintenance.loose-objects.enabled GIT_CONFIG_VALUE_0=true \
  GIT_CONFIG_KEY_1=maintenance.loose-objects.auto GIT_CONFIG_VALUE_1=1 \
  GIT_CONFIG_KEY_2=maintenance.gc.enabled GIT_CONFIG_VALUE_2=false \
  "$exe" given_acceptance_after_failure --test-threads=1
jq -r 'select(.event=="cmd_name")|.name' "$scratch/trace" | sort | uniq -c
find "$scratch" -mindepth 1 -type d | wc -l
```

Para o controle padrão, omitir as variáveis `GIT_CONFIG_*`. Para o controle completo, retirar o filtro do nome de teste e usar cinco configurações, acrescentando `maintenance.auto=true` e `gc.auto=1` nas posições 3 e 4. Em cada caso exigir o código de saída do teste, conferir os comandos e contar os diretórios remanescentes. O ensaio de pressão altera critérios internos do Git em históricos sintéticos, sem pressionar a memória física.

## Observações

| Controle | Commits | Manutenções | Empacotamentos | Diretórios restantes |
| --- | ---: | ---: | ---: | ---: |
| Antes, padrão | 4 | 4 | 0 | 0 |
| Antes, pressão com três opções | 4 | 4 | 3 | 0 |
| Depois, padrão | 4 | 0 | 0 | 0 |
| Depois, pressão com três opções | 4 | 0 | 0 | 0 |
| Depois, 35 testes e cinco opções | 128 | 0 | 0 | 0 |

O controle completo passou em 7,40 s, com 33 inicializações, RSS de grupo observado até 13 MiB e pelo menos 16.463 MiB de RAM disponíveis. O teste novo registrou `true` em vez de `false` para manutenção antes da correção. Agora o construtor de históricos limita a manutenção automática e a coleta somente durante cada comando do cenário. A exclusão permanece estrita, sem espera, repetição ou descarte de erro.

## Revalidação em 22/12/2026

- Às 23h03 UTC, 368 testes passaram, inclusive a matriz de 35 históricos. As duas construções offline completaram a suíte com as mesmas travas e grafos. Cobertura do host de 2.523/3.052 linhas e 422/542 ramos. Núcleo com 7/7 linhas e 0/0 ramos. A mudança afeta apenas testes e documentação, com zero linhas novas de produção.
- Às 23h04 UTC, os dois mutantes em cópias separadas falharam no teste de regressão. As trocas observadas foram `true` em vez de `false` e `6700` em vez de `0`.
- O controle local de RIG-04 e RIG-05 mediu 48 amostras, 9 paradas, máximo de 100,728 ms até o sinal e 155,836 ms até a liberação. O supervisor detectou a mesma GPU por seleção automática e explícita, recusou a placa mascarada e os seletores inválidos e repetiu as seis paradas controladas. O mínimo observado de RAM disponível foi de 16,00 GiB nessa série.
- A construção fria e a carga de RIG-06 na RTX 4070 Laptop reproduziram os hashes do [recibo original](<2026-12-22-rig-06-gpu.md>). `hc_probe_v1` respondeu com versão 89. A busca do símbolo ausente devolveu 500, com 7.774.797.824 bytes livres após a carga, zero lançamentos e zero recursos vivos ao final.

O verificador de produção, os recibos de RIG-01 a RIG-06 e o estado do roteiro permanecem intactos. Em falha, conservar a issue aberta e o histórico sintético local. Reverter somente a correção por PR. Reabrir a fila após integração, build da main, auditoria do prefixo e revalidação dos consumidores.
