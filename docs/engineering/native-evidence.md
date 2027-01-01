# Conferir recibos e liberar uma ficha

## Prova de conceito v4

O [roteiro ativo](<../../ROADMAP.md#dag>) usa dependências por tarefa. O [guia v4](<society-dag.md>) contém os critérios e o formato de evidência. O [guia dos agentes](<../planning/prompts/README.md>) orienta a abertura de uma branch e um PR por ID. Os contratos [MAP-01](<society-dag.md#map-01>), [FAL-01](<society-dag.md#fal-01>) e [JOG-01](<society-dag.md#jog-01>) são independentes.

- `cargo xtask roadmap audit` confere localmente o DAG e o índice de recibos.
- `cargo xtask roadmap next` confirma online as tarefas disponíveis na revisão integrada. Após a quitação de VRM-07, inclui a correção de VRM-08 enquanto ela estiver pendente.
- `cargo xtask roadmap qualify` consulta a quitação física mais antiga no [índice anterior](<../planning/archive/ROADMAP-native.md#dag>).

## Registro dos protocolos v1 a v3

Em 31/12/2026, a [decisão D-53](<../planning/decisions.md#sociedade-viva-para-jogos>) substituiu a fila única para a prova de conceito. O restante deste documento registra o procedimento anterior. O exemplo de `next` com um único ID corresponde à fila histórica. Os formatos de recibo e a ordem de quitação continuam aplicáveis às pendências VRM.

[Fila de 136 fichas](<../planning/archive/ROADMAP-native.md#dag>) · [Contrato da RIG-03](<../planning/prompts/RIG-03.md>) · [Protocolo e limites](<gpu-qualification.md>) · [Construção nativa](<native-build.md>)

## Como decidir

Desde VRM-01 valem a [conferência v2](<functional-qualification.md>) e o [aceite físico v3](<multiplatform-qualification.md>). O verificador separa o número de concluídas do número de conferidas aguardando a GPU física. A confirmação online de uma conferência permite desenvolver a sucessora até o limite de oito. A primeira quitação é sempre a conferida mais antiga. A auditoria e o PR informam o estado da árvore examinada sem liberar trabalho.

Na raiz de um checkout limpo com histórico completo, preparar as [ferramentas Rust](<native-build.md#preparar-as-ferramentas>). O binário de desenvolvimento usa Git. Somente a confirmação online usa a CLI `gh` autenticada para leitura do repositório.

| Comando | Pergunta respondida | Efeito de sucesso |
| --- | --- | --- |
| `cargo xtask roadmap audit` | As fichas, conferências e recibos integrados em HEAD são coerentes com os squashes locais? | Confirmação estrutural offline. A fila permanece fechada. |
| `cargo xtask roadmap pr "$base" "$head" "$numero" "$branch"` | A árvore proposta corresponde ao evento, à ficha, ao código ensaiado e ao prefixo anterior? | A candidata pode ser revisada. A sucessora permanece fechada. |
| `cargo xtask roadmap next` | A ponta integrada continua válida, com PRs e check obrigatório confirmados e sem regressão declarada? | Informa somente o primeiro ID liberado ou o encerramento após LIB-08. Continua valendo a autorização de desenvolvimento do projeto. |
| `cargo xtask roadmap qualify` | Qual a conferida mais antiga apta à coleta física? | Faz as mesmas verificações online e indica apenas a primeira quitação pendente. |

Se o `cargo` do Mac estiver vinculado a outra versão, selecione a distribuição fixada do Rustup apenas no terminal atual com `export PATH="$(dirname "$(rustup which rustc)"):$PATH"`. Confira `rustc -V` na raiz. O verificador usa `/usr/bin/shasum -a 256` no macOS. A suíte completa do driver requer Linux.

Após a integração, na worktree da `main`, conferir que não existem alterações pendentes e executar em sequência.

```bash
git fetch origin
git merge --ff-only origin/main
cargo xtask roadmap audit
cargo xtask roadmap next
```

Uma saída de falha interrompe a sequência. O código 1 indica impedimento de validação, 2 indica sintaxe inválida, 3 indica ferramenta ausente e 4 indica raiz sem repositório. Na indisponibilidade do GitHub, o resultado da auditoria local continua útil para diagnóstico. A próxima ficha aguarda a confirmação online. A consulta vale para os objetos e o estado examinados naquele momento.

## Como montar a prova

Para a conferência, use o [registro funcional](<functional-qualification.md#registro-funcional>) e os mesmos vínculos Git do roteiro abaixo, com o sufixo `-sim`. Para a quitação, preserve esses arquivos e acrescente o [recibo físico v3](<multiplatform-qualification.md#recibo-físico>) na nova revisão. Os blocos abaixo documentam a versão 1 de RIG. O leitor também mantém o formato físico v2 da RTX.

Na conferência de VRM-01, use o SHA-256 do PTX em `kernels/probe/reviewed/memory/`. O verificador confronta o campo `module` com o manifesto dessa pasta e calcula o resumo dos bytes da mesma árvore. Um módulo de crédito aprovado em outro ensaio não comprova a sonda de memória. Para as demais fichas a conferência exige um módulo revisado e a revisão humana identifica a família pertinente.

1. Antes da implementação, registrar o plano de T1, T2 e T3 e os oráculos. Confirmar o primeiro ID e criar a branch da ficha a partir da versão integrada. Preservar o contrato e o protocolo. As versões 1 a 3 usam objetos Git fixados em [git.rs](<../../xtask/src/roadmap/git.rs>).
2. Commitar o código, os testes e a documentação técnica. Manter o índice, a ficha, o recibo e o anexo como na base nesse commit. Registrar `git rev-parse origin/main HEAD 'HEAD^{tree}'` nessa ordem. Esses três valores são `base`, `revision` e `tree`. Repetir as provas afetadas caso o código ou a base mudem.
3. Em `docs/evaluation/` criar o anexo UTF-8 `AAAA-MM-DD-<id-em-minúsculas>-gpu.txt`. Guardar nele as saídas brutas, a receita, os controles negativos e o vínculo com o artefato. Calcular o identificador com `git hash-object "$anexo"`. Usar o mesmo nome com extensão `.md` para o relatório. Conservar o parecer humano, os limites de medição, as tentativas e os motivos de recusa conforme o [contrato do recibo](<gpu-qualification.md#recibo-de-aceite>).
4. No relatório, incluir um único bloco `text` com os campos abaixo, em ordem, sem valores vazios. Cada campo à direita do sinal de igualdade representa um valor a preencher. Os dois objetos iniciais de anexo, anteriores à RIG-03, têm leitura específica e imutável em [receipt.rs](<../../xtask/src/roadmap/receipt.rs>).
5. No segundo commit mudar somente a linha da tarefa e a disponibilidade da sucessora no roteiro, a indicação de início, as três marcações e o vínculo do recibo na ficha, o relatório e o anexo. Preservar o conteúdo dos testes e dos critérios da base. Conferir o número efetivamente atribuído ao PR. Se o número tiver mudado, corrigir os vínculos e repetir a verificação na nova ponta.
6. Na integração por squash, o verificador restaura os quatro caminhos de evidência ao estado da base em um índice temporário. A árvore resultante precisa ser igual a `tree`. O índice de trabalho e as referências do usuário permanecem intactos. Cada integração de ficha registra uma única transição. Ao quitar, abrir uma vaga somente se o limite estava cheio.

```text
receipt=1
id=ID da ficha
protocol=1
contract=0090
pr=número decimal
base=SHA completo da base integrada
revision=SHA completo do código ensaiado
tree=SHA completo da árvore de revision
profile=perfil do ensaio
module=SHA-256 do módulo ou artefato principal
attachment=caminho completo do anexo a partir da raiz
blob=identificador Git do anexo
T1=aprovados/planejados
T2=aprovados/planejados
T3=aprovados/planejados
A1=T1
A2=T2
A3=T1,T2,T3
decision=pass
```

Os perfis de documentação usam `profile=documentation` e `module=none`. Para os demais, usar 64 dígitos hexadecimais minúsculos e o resultado de `sha256sum` do artefato. Inventariar os módulos adicionais no relatório. Os identificadores de Git deste repositório têm 40 dígitos hexadecimais minúsculos. Os vínculos de A1 a A3 são listas separadas por vírgulas, sem duplicatas por critério. Juntos precisam contemplar T1, T2 e T3.

O anexo começa com o exemplo de formato a seguir. Substituir os valores, numerar cada combinação planejada desde 1 dentro de cada teste e manter a ordem, inclusive em medições com execução permutada. Cada linha identifica o observado ou a saída bruta que o comprova. Os totais e todos os resultados devem conferir. Após a matriz, guardar as demais saídas sem repetir os campos de identidade.

```text
id=ID da ficha
revision=SHA completo do código ensaiado
module=mesmo valor do relatório
T1.1=pass resultado observado e referência à coleta
T1.2=pass segundo caso de T1
T2.1=pass resultado de T2
T3.1=pass resultado de T3
```

O verificador detecta inconsistência entre declarações, objetos e resultados enumerados. Cabe à revisão conferir o universo de casos contra o plano anterior, reproduzir as medições, confrontar cada observação com seu limite e confirmar a procedência do artefato. Uma saída de texto não comprova execução física. É obrigatório anexar as provas de dispositivo a partir das fichas que as exigem.

## CI e regressões

O job `native` do [CI](<../../.github/workflows/ci.yml>) prepara as distribuições fixadas e as fontes do sysroot. A análise da fila dispensa rede, modelos e placa. O checkout inclui a história completa. No [evento de pull request](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request), a referência padrão pode apontar para o merge de teste. A validação de uma candidata exige a árvore da ponta original do PR, usando os campos `base.sha`, `head.sha`, `number` e `head.ref` do evento. O agregador `build` exige `native` verde e conserva os requisitos de documentação, preflight, Node, E2E e mutação.

Para reproduzir os testes e a medição de host localmente, usar uma carga supervisionada por vez.

```bash
cargo test --workspace --frozen
cargo xtask graph
bash .github/scripts/native-coverage.sh origin/main
```

A cobertura usa LLVM da nightly fixada, Bash, Git, jq e AWK. Os limiares são 80% das linhas e 70% dos ramos do host, 85% e 75% no núcleo, 60% das linhas instrumentáveis adicionadas. Um denominador de ramos ou linhas novas igual a zero representa ausência de pontos naquela categoria. Os testes de dispositivo têm inventário separado.

Para declarar uma regressão após a integração, registrar uma issue aberta com o título `[bloqueio] RIG-01 descrição`, trocando o ID pelo primeiro responsável. Incluir causa, reprodução mínima, versão, responsável e condição de retorno. A confirmação online consulta as issues abertas, os PRs inclusive o resultado de `CI / build`, os pares de revisão e árvore originais, o squash e o `build` da ponta de `main`. Uma regressão declarada interrompe a liberação mesmo se o índice ainda mostrar conclusão. Uma falha descoberta por outro meio também exige parar imediatamente, registrar e revalidar.

A correção preserva as provas anteriores. Registrar em PR de correção as tentativas, os testes de regressão, a medição repetida dos consumidores e a revisão. Manter o impedimento até a comprovação integrada. Se for preciso mudar o protocolo ou substituir uma prova invalidada, versionar a decisão e adaptar a verificação antes de aceitar uma nova coleta.

### Isolamento dos históricos de teste

O construtor [History](<../../xtask/tests/history/mod.rs>) cria repositórios de vida curta sem remoto. Os comandos de escrita usados para montar esses históricos recebem `-c maintenance.auto=false` e `-c gc.auto=0`. Assim o próprio teste controla quando o [Git faz manutenção e coleta de objetos](https://git-scm.com/docs/git-config). O Git do projeto mantém as próprias configurações. A limpeza continua estrita e deve terminar na primeira tentativa. Consulte a [reprodução do bloqueio 167](<../evaluation/2026-12-22-roadmap-fixtures.md>).
