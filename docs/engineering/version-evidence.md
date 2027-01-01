# Testes e limpeza entre versões

Cada versão deixa um [registro em Markdown](<../../scripts/version_report.py>) ligado ao commit exato que foi testado. O commit seguinte acrescenta o relatório. Essa ordem permite reconstruir a revisão sem incluir o hash de um commit no próprio conteúdo.

## Procedimento

1. Use uma branch de trabalho e siga as [regras de integração](<development-rules.md#9-git-commits-e-branches>). Calcule a versão com `oss-version.py next`, atualize os manifestos, gere o changelog com `oss-changelog.py --write` e faça o commit candidato. Quando o Release Please já tiver preparado as versões, use os valores da revisão candidata.
2. Na árvore limpa, em Linux x86_64, execute `python3 -IB scripts/version_report.py record`. Use Python 3.11 ou superior, Cargo com o Rust fixado no projeto, Git e `lsof`. As dependências devem estar disponíveis para Cargo congelado. O gate de commit vem de `~/Agent-Skills/opensource-project/scripts/oss-gate.sh` ou da variável `OSS_GATE`.
3. Confira o commit gerado em `docs/evaluation/versions/<SHA>.md`. Ele contém revisão e árvore Git, versões dos manifestos, ambiente, quantidade de testes e duração medida. O comando executa os testes do workspace, verifica o grafo e audita o roteiro. O commit se limita ao relatório e passa pelos gates locais.
4. Submeta os dois commits no mesmo PR. O job nativo compara a contagem com a nova execução e confere a revisão quando muda a versão no manifesto do Release Please, em Cargo ou no pacote raiz do Node. Código alterado após a medição exige novo teste. Os demais gates e a publicação seguem o [contrato operacional](<../../AGENTS.md>).

Se a medição ou o commit falhar, a versão fica pendente. O comando grava um Markdown local em `.work/failure-*.md` com o SHA, o tipo de falha e o código de saída disponível. Acrescente o comando, o sintoma e a etapa em que parou. Preserve a saída necessária para diagnóstico, sem caminhos privados nem credenciais. Depois de corrigir o problema, use a nova revisão candidata.

## O que guardar

| Dado | Destino |
| --- | --- |
| Resultado dos testes do host | Um Markdown por revisão testada, com o hash completo no nome |
| Medidas na GPU | [Prova da tarefa](<../../ROADMAP.md#dag>) com revisão, árvore, perfil, driver, artefato, cenário, amostras, tempos, picos, limites, recusas e hashes das saídas |
| Evidência obrigatória | Recibos e anexos mínimos necessários para [conferir o aceite](<multiplatform-qualification.md>), inclusive interrupções |
| Código, projetos, configurações e salvamentos | Permanecem nos locais de origem |

Uma medição do host não qualifica uma GPU. Identifique as revisões de cada plataforma separadamente e só afirme equivalência quando a comparação física for concluída. Para comparar versões, use o mesmo cenário, unidades e perfil e separe o tempo total da latência de um lançamento.

## Descarte automático

O comando de registro cria um alvo Cargo privado, usa esse alvo durante os testes e solicita sua limpeza ao terminar, inclusive em caso de falha. Mantenha relatórios, salvamentos, logs necessários e saídas de medição fora do alvo. Descarte também as cópias descartáveis da própria execução após conferir o resultado. Nunca varra a pasta de trabalho inteira. O [limpador](<../../scripts/clean_builds.py>) confere a origem, o inventário, o proprietário, as travas e o uso do alvo. Um caminho alterado ou em uso fica preservado para revisão.

Para uma compilação avulsa, na mesma raiz do projeto, use um processo de shell dedicado. O exemplo cria um alvo novo dentro de `.work`. Para compilar no disco externo, forneça a pasta externa existente após `--new`.

```bash
set -euo pipefail
target=$(python3 -IB scripts/clean_builds.py --new)
trap 'python3 -IB scripts/clean_builds.py --apply "$target"' EXIT
python3 -IB scripts/clean_builds.py --run "$target" cargo build --frozen
python3 -IB scripts/clean_builds.py "$target"
```

O inventário informa o tamanho lógico dos arquivos. Links físicos, compressão e blocos compartilhados podem reduzir o espaço efetivamente recuperado. Se uma interrupção impedir a limpeza, confira o caminho impresso no inventário e aplique o mesmo comando de limpeza após encerrar seus processos. Alvos legados precisam de verificação individual de origem, conteúdo e uso.
