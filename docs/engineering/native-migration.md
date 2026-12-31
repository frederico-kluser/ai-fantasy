# Conversão do motor TypeScript para Rust na GPU

**Histórico de 23/12/2026.** Os [resultados da rodada](<../evaluation/2026-12-23-port-verification.md>) registram uma falha de prazo na retomada a frio da cena. Os [débitos técnicos](<../planning/technical-debt.md>) indicam as provas pendentes por consumidor. Os ensaios anteriores abaixo preservam o histórico da comparação.

No Apple M1, use o [piloto em Metal](<native-metal-village.md>) para criar, abrir e continuar uma vila. A receita abaixo para os executores CUDA continua disponível no Linux.

## Contrato e plano de testes

O pedido de 22/12/2026 após RIG-08 antecipa a migração das regras que o protótipo já executava. Base integrada `8dbe8f5`. A [matriz histórica](<../planning/native-matrix.md>) identifica a procedência. O [contrato nativo](<native-contract.md>) continua separando a execução das regras no dispositivo da supervisão no host. A conversão é uma entrega específica e mantém a fila do [roteiro](<../../ROADMAP.md#dag>) no mesmo ponto. A próxima ficha exige suas provas próprias.

- Rastrear as rotinas de simulação de `packages/engine` e distinguir dados de teste, código de aplicação, contratos e regras. Incluir os casos das pontas preservadas. Interpretar a migração como preservação dos cálculos observáveis. O cliente web, os modelos e os serviços continuam fora do produto nativo.
- Testar primeiro o canal de lotes, cardinalidade, tamanho exato, recusa de cabeçalho, alteração de entrada ou de borda, bloco incompatível, resposta parcial, ausência de GPU e erro depois do envio. Preservar a carga, a ABI e a transformação de RIG.
- Comparar os 365 dias de cada uma das doze células de [VIL-03](<../evaluation/2026-12-22-vil-03-village-pilot.md>) com a revisão congelada. Incluir as fundações, o dia 181, as escolhas, os encontros, o trabalho, a liquidação, as mortes e o próximo sorteio. Variar semente, ordem, tamanho do lote e blocos de 64, 128 e 256 threads. Incluir lotes heterogêneos e entradas inválidas.
- Exercitar separadamente os mecanismos que o piloto não chamava. Conferir as saídas dos vetores históricos e os controles negativos em GPU real. Comparar a continuidade com o estado reaberto, incluindo efeitos recusados. Não conceder equivalência a uma operação com cenários sem prova.
- Preparar um controle de ausência de campos por operação, com uma referência aceita na linha vizinha. A lista precisa cobrir todas as operações públicas uma vez. Conferir na placa a recusa por entrada inválida, a ausência de resposta parcial e o resultado completo da vizinha. Conservar as referências históricas separadas dos controles de transporte.
- Medir em separado o tempo do kernel, o tempo da fila, o custo de inicialização, a memória do grupo e a ocupação global da placa. Rodar uma carga supervisionada por vez. Usar as [regras de recuo](<gpu-qualification.md#recuo-e-recuperação>) e abortar a coleta em divergência ou pressão de memória.

## Inventário da entrada pública

O [índice por função](<native-exports.csv>) parte da [entrada TypeScript](<../../packages/engine/src/index.ts>) de `8dbe8f5`. Com Node 24, importamos o módulo e separamos os 447 valores cujo `typeof` é `function` dos outros 236 valores exportados. Para cada nome, conferimos a identidade do valor com a exportação declarada no arquivo de origem. São 192 arquivos, sem duplicar as reexportações. Tipos apagados na execução, testes e funções internas ficam fora da contagem. As [ramificações preservadas](<#referências-das-ramificações-preservadas>) têm referências próprias.

Procure o nome público em `export`. A coluna `source` é relativa a `packages/engine/src`. A coluna `related` aponta para a [regra](<../../crates/schema/src/rule.rs>), o [modo de lote](<../../crates/schema/src/batch.rs>) ou o contrato relacionado. A coluna `reference` indica os arquivos em [eval/native](<../../eval/native/>). Uma barra vertical separa múltiplos valores. O sinal `-` indica ausência de vetor próprio.

| Grupo em `scope` | Funções | O que conferir |
| --- | ---: | --- |
| `regra` | 298 | Uma operação relacionada. Por exemplo, `drawVillage` remete a `Draw`. Conferir sua entrada, o recibo e o próximo sorteio. |
| `composição` | 83 | Mais de uma operação ou contrato. Para `stepWithTrace`, conferir o tick, o roteiro completo e o diário. |
| `formato` | 49 | Alterações em leitura, esquema, assinatura, serialização ou restauração. Comparar a informação reconstruída. HCS1 e HCV1 têm representações próprias. |
| `suporte` | 15 | Tipagem de identificadores (`Id`), resultados (`Result`), números, sementes e catálogo. Conferir restrições e efeitos observáveis no consumidor. |
| `cliente` | 2 | `recordAiCall` registra uma integração externa. `describeActError` fornece texto ao cliente. O diagnóstico numérico da ação é responsabilidade de `Legality`. |

O índice orienta a revisão. Um mesmo vetor pode exercitar várias rotinas e também pode cobrir apenas parte de uma delas. Para retirar uma referência do protótipo, exigir um caso comparável com os mesmos dados, saídas, rejeições e observações, incluindo a retomada quando houver estado. Registrar a primeira divergência antes de ampliar o domínio aceito. A quantidade de nomes mapeados não mede equivalência.

Para verificar a partir da árvore de conversão, com as dependências do protótipo instaladas por `npm ci`, execute o trecho abaixo na raiz. Ele acusa nomes extras, ausentes, duplicados, origens diferentes, arquivos de referência inexistentes e regras sem nenhuma linha nos arquivos citados.

```bash
node --input-type=module <<'JS'
import assert from "node:assert/strict"
import { existsSync, readFileSync } from "node:fs"
import * as engine from "./packages/engine/src/index.ts"
const entries = Object.entries(engine).filter(([, v]) => typeof v === "function")
const found = new Map(entries)
const rows = readFileSync("docs/engineering/native-exports.csv", "utf8").trim().split("\n")
assert.equal(rows.shift(), "export,source,related,scope,reference")
const tags = new Map(readFileSync("crates/schema/src/rule.rs", "utf8")
  .matchAll(/^ +(\w+) = (\d+) =>/gm).map(([, rule, tag]) => [rule, tag]))
const tagsIn = (file) => readFileSync("eval/native/" + file, "utf8").match(/^\d+/gm)
for (const row of rows) {
  const [name, source, related, scope, files] = row.split(",")
  assert.ok(related && scope && found.has(name), name)
  const origin = await import("./packages/engine/src/" + source)
  assert.equal(origin[name], found.get(name), name)
  found.delete(name)
  for (const file of files.split("|")) {
    assert.ok(file === "-" || existsSync("eval/native/" + file), file)
  }
  const tested = files === "-" ? null : new Set(files.split("|").flatMap(tagsIn))
  for (const rule of tested ? related.split("|") : []) {
    assert.ok(!tags.has(rule) || tested.has(tags.get(rule)), name + " " + rule)
  }
}
assert.equal(found.size, 0)
console.log(entries.length)
JS
```

## Usar a biblioteca e o observador local

A receita abaixo preserva o perfil de referência. Para rodar em outra [NVIDIA local de capacidade 8.9](<native-device.md#simulação-na-placa-local>), insira `--local-cuda` após o caminho dos módulos em todas as chamadas do exemplo. Em Rust, use `Gpu::open_local_cuda(guard, modules)` para essa seleção.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example village
bin="${CARGO_TARGET_DIR:-target}/release"
save=$(mktemp -d)
"$bin/examples/village" "$bin/hc-guard" kernels/probe/reviewed --local-cuda new 300 crisis 773300 7703 120 "$save/before.hc"
```

A biblioteca `hermeneutic-core` é o produto. O [exemplo village](<../../crates/engine/examples/village.rs>) é um consumidor de terminal. Cria uma vila, consulta o estado e grava novas revisões. Não exige servidor, chaves ou navegador. Os comandos a seguir pressupõem Linux x86-64, as [ferramentas fixadas](<native-build.md>), o [ambiente qualificado](<native-device.md>) e as reservas de memória do [supervisor](<native-supervision.md>). Execute um programa por vez, com mais de 10 GiB livres depois da reserva de trabalho.

```bash
export CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 CARGO_INCREMENTAL=0
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --examples
bin="${CARGO_TARGET_DIR:-target}/release"
modules=kernels/probe/reviewed
save=$(mktemp -d)
village() { "$bin/examples/village" "$bin/hc-guard" "$modules" "$@"; }
village new 300 crisis 773300 7703 120 "$save/before.hc"
village next "$save/before.hc" 121 "$save/after.hc"
village read "$save/after.hc" day 120
village read "$save/after.hc" person 0
village read "$save/after.hc" home 0
village next "$save/after.hc" 365 "$save/end.hc"
village new 300 crisis 773300 7703 365 "$save/direct.hc"
cmp "$save/direct.hc" "$save/end.hc"
```

O perfil `quiet` mantém turnos e crédito. `routine` acrescenta reuniões e refeições, `fair` traz feiras mensais e `crisis` concentra uma crise no dia 121. A ordem de argumentos de `new` é população de 100 a 300, perfil, duas palavras da semente, dias completos de 0 a 365 e novo arquivo. `next` recebe o dia absoluto de destino. O dia com índice 120 é o 121.º dia. Antes do primeiro dia, o lar `i` pede quatro moedas ao lar `i + 5` e deve devolvê-las no dia 120. Há um pedido, ou cinco em `crisis`. Quem tem menos de quatro moedas não empresta. Quem não consegue pagar no vencimento continua devendo, e a dívida conta como vencida em cada dia seguinte. Os IDs de fundador e lar começam em zero. `read` exibe uma visão de proprietário, que inclui dados privados. O modo de abertura 0600 e a criação exclusiva protegem os arquivos locais. A publicação exige um diretório com suporte a links físicos e sincronização.

Em Rust, `Gpu::open` valida os bytes aprovados. `Gpu::villages` admite até 64 mundos num lançamento. `Output::village` devolve uma visão emprestada, sem cópia da vila inteira. `Village::save` registra a entrada e o estado com versão. `Village::publish` publica uma revisão privada, sem sobrescrever um destino existente. `Gpu::reopen` reproduz o plano e verifica os bytes antes de expor uma visão confiável. `Gpu::reopen_villages` lê até 64 arquivos HCV1. A forma do lote é validada antes de consumir os leitores. Só depois de validar o tamanho e o cabeçalho de todos os arquivos, a biblioteca envia as receitas para a GPU e exige igualdade de todos os estados antes de devolver o lote. `Gpu::advance` recebe até 32 estados verificados. A GPU recupera as atribuições da fundação, as memórias, os saldos, os totais e o diário já fechado, calcula os dias adicionais e valida o censo e os livros. As três larguras e a posição no lote podem mudar sem alterar o arquivo.

A [avaliação do piloto](<../evaluation/2026-12-23-port-village.md>) mede tempo frio, tempo aquecido, RAM, VRAM e custo de gravação. A [referência de operações](<native-rules.md>) descreve os demais cálculos. Várias decisões independentes do mesmo grupo podem compartilhar um lançamento. Dentro de uma mesma vila, a atribuição de moradores, os turnos, a seleção de contatos e a memória são paralelos. A reserva de atenção em cada evento e a liquidação no mesmo livro mantêm a ordem causal na GPU.

## Sessões, observação e ramos

A biblioteca oferece um [contrato Rust de cena](<../../crates/engine/src/scene/mod.rs>) sobre os módulos residentes. O [elenco do ensaio](<../../crates/engine/examples/support/scene.rs>) monta os três personagens e as 12 entradas da gravação histórica com os nomes do catálogo. O [consumidor nativo](<../../crates/engine/examples/check_scene.rs>) usa apenas a biblioteca e o supervisor. Depois de compilar os exemplos conforme a seção anterior, execute em uma pasta privada nova.

```bash
session_dir=$(mktemp -d)
for action in write read resume fork observe campaign reunion
do
  "$bin/examples/check_scene" "$bin/hc-guard" "$modules" "$action" "$session_dir" || break
done
```

| Tarefa | Operações e limites |
| --- | --- |
| Criar | `Setup::new` recebe sementes do elenco e da cena, ambiente e pessoas. `Run::start` aceita até 64 comandos, inclusive nenhum para obter a abertura. A GPU resolve os traços, as relações, as posições e o passado, incluindo as travas de uma tentativa anterior. |
| Continuar | `Run::resume` recebe a sessão confirmada e ao menos uma entrada nova. `Gpu::record` executa até oito pedidos de criação ou continuação no mesmo lote. Uma recusa pertence a uma cena. Uma falha de transporte rejeita o lote. `Gpu::scene` atende uma única solicitação. |
| Inspecionar | `Session::steps` expõe comandos, rotas de decisão, tempos, esperas, sorteios, eventos e marcadores. `Session::state` contém dados privados. Uma aplicação deve autenticar o observador e entregar apenas sua saída de `Gpu::perspectives`. Essa operação recebe uma sessão confirmada e os comandos do trecho a observar. |
| Gravar | `Session::save` escreve em um fluxo. `Session::publish` sincroniza um arquivo novo com modo `0600` em diretório confiável, usa ligação física no mesmo volume e sincroniza o diretório. Um nome ocupado bloqueia a publicação. A falha da sincronização final pode deixar o nome novo visível. |
| Reabrir | `Gpu::reopen_scene` lê um [diário HCS1](<native-rules.md#diário-de-sessão>) e refaz a trajetória na GPU. Compara a abertura, cada entrada, todos os sorteios, eventos e marcadores, além de todos os campos do último estado. A conferência de dados divergentes informa o primeiro passo diferente. Uma recusa da GPU informa o motivo da recusa. |
| Ramificar | `Gpu::fork_scene` reproduz até o passo escolhido, inclusive. Zero recupera a abertura. `Gpu::replay_step` avança um passo gravado a partir de um prefixo válido. Para alterar o futuro, aplique `Run::resume` ao ramo. Os bytes da fonte são preservados. |
| Encerrar a cena | `Gpu::adjourn` recebe a sessão, o intervalo em horas, as máscaras de quem ficou junto e o tamanho do bloco. Entrega uma [campanha privada](<../../crates/engine/src/scene/campaign.rs>) com o elenco completo, as lembranças retidas, as causas e os próximos identificadores. |
| Iniciar outra cena | `Reunion::new` escolhe semente de cena, ambiente e participantes. `Run::recast` aceita essa configuração, a campanha e as primeiras entradas. O novo diário permite replay independente. Guarde também a sessão anterior para auditar como a campanha se formou. |

Na RTX 4070 Laptop, `write` gerou arquivos de 12.724 bytes na abertura, 13.940 após cinco entradas e 18.948 após doze. A criação, o corte e os doze passos rodaram junto com uma quarta cena que recusou a ação. A abertura teve 175 sorteios. Os comandos seguintes resultaram em 26 sorteios e 24 eventos até o tick 13. Outro processo reabriu o corte e aplicou as sete entradas restantes. O resultado foi idêntico ao arquivo de execução direta. Uma alteração da sexta entrada produziu outro marcador. O ensaio verifica também o retorno aos passos zero e cinco, o avanço da reprodução, o mesmo observador em dois blocos, uma pessoa ausente e os danos no arquivo.

A ação `campaign` reabriu a sessão em outro processo, encerrou o primeiro intervalo com 24 horas e abriu outra cena com participantes 0 e 2 e membro 1 ausente. O motor registrou 14 sorteios de abertura e três decisões. O novo arquivo de 10.952 bytes foi lido pela ação `reunion`. Ela confirmou o tick 5, fechou mais 12 horas e usou um só lote com o grupo completo, uma tentativa com um ID desconhecido e uma continuação independente da cena anterior. A tentativa inválida recebeu `Missing`. Os dois arquivos permaneceram idênticos aos dados originalmente publicados.

O protótipo serializava a sessão em JSONL e usava a representação textual do estado no cálculo do marcador. HCS1 usa os valores numéricos da GPU. Os formatos e seus marcadores são distintos. Ainda é preciso manter os arquivos históricos para verificar o comportamento entre versões. Identidades textuais e chamadas de serviços permanecem com o consumidor. O limite por lote de GPU e os limites do diário não certificam uma campanha sem limite de tempo.

## Reprodução em hardware

```bash
"$bin/examples/check_village" "$bin/hc-guard" "$modules"
"$bin/examples/check_quotas" "$bin/hc-guard" "$modules"
"$bin/examples/check_history" "$bin/hc-guard" "$modules"
"$bin/examples/check_rules" "$bin/hc-guard" "$modules"
"$bin/examples/check_rules" "$bin/hc-guard" "$modules" all boundaries
"$bin/examples/check_rules" "$bin/hc-guard" "$modules" all missing
"$bin/examples/check_exposure" "$bin/hc-guard" "$modules"
```

O [teste do piloto](<../../crates/engine/examples/check_village.rs>) verifica as [referências](<../../eval/native/village.txt>) exportadas da revisão `8dbe8f5`. As quatro primeiras colunas são população, perfil e as duas palavras da semente. As duas seguintes são SHA-256 da projeção comum nos dias 181 e 365. A última é a assinatura histórica do estado TypeScript completo, para rastrear a origem. A projeção compara resultados de simulação, não a representação de objetos JS. Ela reúne fundadores, perda, estado dos vivos, saldos por conta, contagens, todos os turnos, contatos propostos, encontros iniciados, compras, fases, vítimas e sorteios de rotação. O exemplo também recusa adulteração e um lote com população 301. A mensagem de recusa do último caso é esperada e o status final precisa ser zero.

Os perfis padrão não exercitam cotas próprias. O arquivo [village-quotas.txt](<../../eval/native/village-quotas.txt>) guarda receitas de `Plan::with` com o resultado do protótipo, incluindo vilas com pouca moeda e pedidos recusados. O [exportador](<../../scripts/eval/village-quotas.ts>) recalcula o arquivo com `verify` e sorteia receitas novas com `draw`. A [comparação de 27/12/2026](<../evaluation/2026-12-27-legacy-comparison.md>) registra a primeira divergência encontrada com ele e o formato de cada linha. O [teste de cotas](<../../crates/engine/examples/check_quotas.rs>) exige os mesmos resultados da GPU, corta cada vila em um dia arbitrário, continua a partir do corte e confere que as receitas recusadas continuam recusadas. Como terceiro argumento opcional, ele aceita um arquivo produzido por `draw`.

No teste de reabertura em lote, a biblioteca reproduziu 64 cortes do dia 181 em ordem inversa e retomou 32 deles no bloco de 256 threads. Todos os arquivos do dia 365 ficaram idênticos aos da geração direta. A alteração do último arquivo levou a `Error::Diverged` e reteve o conjunto inteiro. Cada uma dessas operações respeita o limite de 16 MiB por alocação de dados do lote.

O [teste histórico](<../../crates/engine/examples/check_history.rs>) percorre os 18.250 dias e as 4.096 junções. O [teste de operações](<../../crates/engine/examples/check_rules.rs>) repete cada tabela com blocos de 64, 128 e 256 threads, ordem inversa, um último bloco incompleto e o teto de 16 MiB. Para `Basket`, um bloco por lar enumera todas as cestas. As threads escolhem seus melhores conjuntos e combinam os resultados em ordem estável. O teste adicional de 128 famílias com 12 ofertas percorre 524.288 combinações. Todas as respostas de orçamento passam por verificação de limpeza da memória temporária, inclusive as recusas. Os testes do host exercitam o protocolo com mensagens sintéticas. Eles não qualificam a execução de nenhuma regra de domínio.

O modo `boundaries` varia o comprimento, os extremos assinados e sem sinal, o zero e os vizinhos de campos individuais. Cada módulo recebe metade do limite de registros em pares espelhados. São 4.096 pares no formato comum, 1.024 em `Customs` e `Journey`, 256 em `Milling`, 128 em `Space`, 64 em `Budget` e `Cast`, 32 em `Pulse` e 16 por módulo de decisão social. Uma recusa precisa ser estável, com zero valores publicados. A comparação não atribui ao resultado de uma mutação o mesmo significado da referência original.

O modo `missing` compara uma chamada sem campos e a primeira referência aceita de cada operação em linhas vizinhas do mesmo lote. A entrada vazia precisa devolver `Invalid` e zero valores. A válida precisa manter todos os valores. O teste offline `cargo test --frozen -p hermeneutic-core --example check_rules` confere a cobertura de `Rule::ALL` sem precisar da placa.

O [teste de exposição](<../../crates/engine/examples/check_exposure.rs>) percorre de 0 a 16.777.215 em ordem. A referência é o SHA-256 da concatenação dos inteiros sem sinal de 32 bits em ordem little-endian da função histórica [exposureThreshold](<../../packages/engine/src/village/mortality-risk.ts>) divididos por 31.536.000, sem cabeçalho. Cada divisão precisa ser exata. Como terceiro argumento opcional, o programa aceita o arquivo de 64 MiB para comparar os bytes antes de verificar o resumo. Os arquivos de teste e os tempos ficam fora do estado do mundo.

## Referências das ramificações preservadas

As referências das histórias ainda separadas foram executadas numa cópia isolada da árvore de base, com os arquivos correspondentes de cada revisão. Os números das operações e os casos de fronteira estão na [referência de chamadas](<native-rules.md>). A comparação usa inteiros e projeções funcionais, inclusive causas, origens, instantes e leitores. Não exige uma aplicação TypeScript para rodar a biblioteca.

| Fonte | Pergunta verificada | Artefato |
| --- | --- | --- |
| DIL-03, `e4ab18c` | Quando a experiência, o acesso e uma correção mudam uma decisão ou a fala que se segue? | [48 trajetórias, 72 pares, 112 custos adicionais e 10 recusas](<../../eval/native/journey.txt>) |
| CUL-01, `a5f6322` | O que uma testemunha vê quando aprovação e coerção produzem o mesmo gesto? | [911 registros com os 242 cruzamentos da grade](<../../eval/native/customs.txt>) |
| TEC-01, `30bd331` | O aprendiz tem conhecimento, tempo, matéria-prima e acesso ao moinho? | [Pesquisa, adoção e controle do livro](<../../eval/native/milling.txt>) |
| [Compatibilização de TEC-01 com CUL-01](<../planning/retomada-2026-12-22-inventor.patch>) | O inventor recebe influência social de si próprio? | O último caso privado de `Customs` atribui o gesto ao evento 12 e a influência zero. |

No cenário de DIL-03, as 48 trajetórias usam a mesma abertura demográfica de dez anos. Quatro terminam em tarefa concluída e 44 em espera, incluindo quatro empates. Nos 72 pares, 12 mudam de decisão e 60 preservam a escolha. Quatro diferenças pertencem a cada eixo. O primeiro desvio de escolha ocorre em 315.360.300 segundos. Os 12 pares cegos preservam a trajetória. A [avaliação das duas histórias](<../../kernels/src/journey/compare.rs>) acontece no dispositivo. O teste cobre os efeitos da experiência a partir da abertura comum. A simulação do censo, a formação dos moradores e a visão do arquivo têm comparações próprias.

Na grade de costumes, há 115 execuções, 115 recusas de conduta e 12 esperas. A coerção explica 90 atos, a experiência explica 140. A saída pública exige atenção e contém somente o ato. Os números que indicam recusa de conduta são escolhas de moradores. O código `Refusal` descreve rejeição de dados ou de uma operação.

## Cenas do motor anterior

O recorte de cenas usa o mesmo protocolo binário sob supervisão. Um tick social vale cinco segundos. A compatibilidade com as decisões anteriores exige reproduzir oito fluxos sfc32 em ordem lógica, inclusive a amostra de um sorteio cujo resultado foi forçado. Essa exigência é restrita às cenas herdadas. A geração da vila conserva sorteios endereçados.

| Fonte histórica no motor | Comprovação na placa |
| --- | --- |
| `domain`, `rng` e `time` | [Entropy](<../../eval/native/entropy.txt>) verifica os quatro inteiros por fluxo com duas sementes e uma tentativa, sequência posterior, pesos, empates, caracteres fora do plano básico, entradas inválidas e fronteiras da iluminação. |
| `space` | [Space](<../../eval/native/space.txt>) cobre os dez mapas de abertura, cruzamento em cantos, distâncias, classes de audição, busca ponderada e o efeito da ordem de saída. O retorno inclui os passos, o destino e o progresso conforme a operação pedida. |
| `character`, `context`, `signals` e `personality` | [Pulse](<../../eval/native/pulse.txt>) confere estados completos do recorte de cada personagem antes e depois dos ticks, sinais emitidos, causas interpretadas, perspectiva, fadiga, prioridades e evidência acumulada entre cenas. O ensaio de ocupação usa simultaneamente 64 cenas de oito pessoas e compara todos os campos do registro. |
| `generation`, `presets` e abertura | [Cast](<../../eval/native/cast.txt>) gera o elenco, valida travas e genealogias, monta memórias assimétricas, introduz tensão quando preciso e escolhe o lugar inicial de cada participante. A referência inclui o roteiro de três personagens, 28 relações simultâneas e diferentes ordens de parentesco. |
| `turns` e controle | [Floor](<../../eval/native/floor.txt>) verifica pontuações privadas, sequência de decisões de saída, interrupção, espera, troca de controle, sorteio forçado e recusas. Os passos da [sessão de referência](<../../packages/engine/test/replay/fixtures/three-characters.session.jsonl>) alimentam casos com estado inicial conhecido. |
| `acts`, escuta e prazos | [Voice](<../../eval/native/voice.txt>) cobre os 23 diagnósticos de `validateAct`, distração por conversa anterior, sussurro, obstrução, dificuldade de interpretar o tom, resposta mais antiga, omissão e vencimento. |
| `acts/requests`, `decision/bands` e `acts/lies` | [Response](<../../eval/native/response.txt>) mede a disposição do devedor, quem testemunhou o pedido, os intervalos ponderados, a manutenção da resposta e os quatro resultados de ouvir uma mentira. A inspeção da mentira é uma operação separada. Na trajetória social, a crença é atualizada pelo relato e pelas evidências. |
| `acts/appraisal` e `acts/deltas` | [Impact](<../../eval/native/impact.txt>) compara as leituras particulares e o tom real, todos os deltas na ordem de aplicação, as importâncias e o elenco resultante. Inclui ciúme, culpa, vergonha, interrupção, resposta parcial, surgimento de uma percepção e o limite de 1.500 por eixo de relação. |
| `memory`, `acts/commitments` e fatos revelados | [Chronicle](<../../eval/native/chronicle.txt>) compara memórias diretas e indiretas, mentiras, atualização de fidelidade, origem comum, limite de evidências, compromissos recíprocos e efeitos de segredos que se revelam. |
| `continuity` e `generation/opening` | [Interval](<../../eval/native/interval.txt>) e [Reunion](<../../eval/native/reunion.txt>) cobrem decaimento diário, memória limitada com fechamento das referências, compromissos vencidos, ausência temporária e reabertura com um subconjunto de IDs, incluindo sequências de sorteios. |
| `session/startSliceSession` | [Series](<../../eval/native/play.txt>) abre uma nova cena a partir da campanha fechada. [Adjourn e Recast](<native-rules.md#mudança-de-cena>) ligam os dois grupos da sessão aos módulos de passagem do tempo. Os 158 casos acrescentados incluem ausências, troca de participantes, múltiplos intervalos, decisões automáticas após a abertura, duplicação de ID e entradas truncadas. |
| `decision`, conhecimento e alternativas | [Insight](<../../eval/native/insight.txt>) e [Menu](<../../eval/native/menu.txt>) comparam a possibilidade de contato, o assunto, a oportunidade de mediar uma disputa, a intenção de reparação e a geração ordenada de 28.505 alternativas. |
| `decision`, avaliação e escolha | [Utility](<../../eval/native/utility.txt>) compara 18.406 ações com as respectivas parcelas de utilidade, lembranças e razões. [Verdict](<../../eval/native/verdict.txt>) confere empates, duplicatas, efeitos do autocontrole e sorteios normais, forçados ou mais prováveis. Inclui notas assinadas extremas e opções com diferentes vínculos a uma obrigação. |
| `acts/movement`, `scene/private-approach` e `scene/tendencies` | [Direction](<../../eval/native/direction.txt>) cobre saídas bloqueadas, destinos ocupados, aproximação privada, persistência do esforço, influência de uma resposta, mentira e variação da conduta. |
| `scene/ticks` e `turns/state` | [March](<../../eval/native/march.txt>) reúne caminhada, vida, sinais, metas atingidas, vencimentos e saídas ordenadas. Inclui IDs descontínuos, duas pessoas saindo no mesmo instante e o cruzamento de 1.000 para uma necessidade dirigida dominante. Compara 138 ticks e cinco recusas. |
| `session/record`, `session/log` e `session/replay` | [Journal](<../../kernels/src/play/journal.rs>) e a [sessão](<../../crates/engine/src/scene/session.rs>) conservam entradas, sorteios, eventos, marcadores e estado final. O arquivo tem revisão e formato próprios. |
| `scene/create` e `generation/assemble` | [Create](<../../eval/native/cast.txt>) publica o estado completo a partir das sementes. [Prologue](<../../eval/native/play.txt>) também aplica o roteiro sem precisar devolver a cena inicial ao host. |
| `scene/step`, `scene/act`, `scene/trace` e `scene/trace-projection` | [Play e Witness](<../../eval/native/play.txt>) encadeiam o roteiro, os efeitos e os diferentes pontos de vista. Uma cena pode aguardar enquanto outra escolhe, caminha ou encerra. |

As comparações isoladas reutilizam os estados intermediários registrados pelo motor de referência. As trajetórias de [cena integrada](<native-rules.md#cena-integrada-e-perspectiva>) recebem um único estado inicial e todas as entradas. Cada mudança de estado e de gerador usada no passo seguinte provém da placa. A sessão histórica de 12 entradas inclui um corte após cada passo. A de 30 decisões automáticas inclui eventos, sorteios e explicações. A comparação é dos campos numéricos publicados.

O conjunto de 40 linhas com estado inicial fornecido pelo consumidor inclui 20 trajetórias completas, dez projeções individuais e dez recusas. São 270 entradas de simulação, 429 ticks, 123 perspectivas de passo e, nas linhas com registro de eventos, 10.612 sorteios e 2.688 eventos. Há relatos privados, presença descontínua, pedido manual, silêncio, sorteio forçado, múltiplas saídas, encerramento, rejeição de entrada posterior e excesso de espaço. Uma trajetória de 64 decisões com eventos e explicações retorna 127.307 palavras incluindo o código da decisão. Solicitar também todos os estados dessa trajetória ultrapassa a capacidade. O teste exige rejeição sem saída parcial.

O complemento de abertura usa 41 formações válidas e quatro recusas. Há vínculos derivados de parentesco, geração bloqueada total ou parcialmente e os 21 tipos de passado. Nos oito casos de `Prologue`, sete trajetórias partem das sementes e uma é recusada. Em conjunto, as respostas têm 134.541 palavras incluindo os códigos de resultado. A comparação da primeira sessão começa com seus 175 sorteios de geração, inclui o estado de abertura e segue até o estado após o último comando.

A [proposta de execução residente](<../architecture/adr/0091-resident-scene.md>) descreve o custo de abrir o contexto e carregar os módulos e o limite de residência por lote. A pessoa que consome a biblioteca deve separar os bytes privados do controle e a resposta específica do observador.

Os estados das cenas incluem dados privados. O controlador local recebe o registro bruto para replay e inspeção. Uma aplicação que represente um personagem deve consumir uma projeção autorizada. O tempo de um kernel exclui a abertura do contexto, a preparação do código, a transação de arquivos e o consumidor. Para comparar velocidade, fixar as mesmas regras, horizonte e saídas em ambas as revisões e medir separadamente o tempo completo e o tempo no dispositivo.

## Encontros da vila

Os [testes da decisão e do relógio](<../../packages/engine/src/village/encounter.test.ts>) deram origem às [operações de encontro](<native-rules.md#encontros-no-relógio-da-vila>). As referências usam as funções TypeScript `projectEncounterParticipants`, `decideEncounter` e `advanceEncounter` e os eventos originais da cena. As comparações incluem os campos do fato, os destinatários das notícias e os identificadores de continuação.

| Operação | Casos acrescentados | Exemplos de invariantes |
| --- | ---: | --- |
| [Gather](<../../eval/native/home.txt>) | 47 | Uma pessoa presente pode ser observadora. A capacidade da cena não remove um morador da reunião. |
| [Window](<../../eval/native/floor.txt>) | 65 | O segundo final pertence ao próximo intervalo. Eventos no mesmo segundo de urgência não somem. |
| [Minutes](<../../eval/native/floor.txt>) | 113 | Personagens e moradores podem ter IDs diferentes. Uma notícia privada só segue para um destinatário correto. |
| [Confer](<../../eval/native/play.txt>) | 47 | A decisão fica registrada antes de avançar os ticks. Pausar e retomar preserva o fluxo aleatório e a fila. Uma recusa deixa a resposta vazia. |

A fila do encontro comporta 64 entradas novas e 128 aplicadas. O controlador do arquivo conserva os acréscimos confirmados. Uma chegada externa gera o registro previsto pelo encontro anterior. O elenco de uma fala já emitida permanece fixo. Uma cobrança na fila cria um fato de pagamento. A rotina financeira que a originou tem seu próprio lançamento e saldo.

## Compilação privada entre lotes

[ADR 0092](<../architecture/adr/0092-private-jit-cache.md>) descreve o cache local de código da GPU. O método `Gpu::with_jit_cache` recebe o caminho de uma pasta confiável do usuário no volume de trabalho. A biblioteca cria uma subpasta nova por cliente. Só habilite em um ensaio de aplicação. Continue usando as execuções frias na qualificação. Sem `/proc` acessível, pasta privada e verificação da identidade, o pedido explícito falha.

Com o supervisor de produção e os módulos revisados já compilados, use uma pasta própria e vazia. O exemplo [check_cache](<../../crates/engine/examples/check_cache.rs>) executa uma cena dirigida com doze entradas e outra automática com trinta. Cada repetição recomeça das mesmas sementes, em um lote de dois blocos de 64 threads. O cliente compara integralmente os diários HCS1 em memória. O tempo total inclui abrir o supervisor, confirmar as imagens, criar o contexto, compilar ou carregar, executar, devolver o resultado, liberar o processo e decodificar as duas sessões. Não inclui a gravação de um arquivo de mundo.

```bash
scratch="$(mktemp -d ./.hc-scratch-XXXXXXXX)"
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_cache
bin="${CARGO_TARGET_DIR:-target}/release"
"$bin/examples/check_cache" "$bin/hc-guard" kernels/probe/reviewed "$scratch"
rmdir "$scratch"
```

Em 23/12/2026 na RTX 4070 Laptop, todos os diários coincidiram nas sete chamadas. Cada uma fez 857 lançamentos e reservou 4 MiB de buffers de dados. O monitor cobrou o maior valor observado em cada grupo. A coluna de VRAM é o aumento observado sobre a leitura inicial da placa, incluindo interferência de outros processos. É diferente da soma dos buffers e da memória ocupada por toda a área de trabalho.

| Condição | Tempo da chamada | Soma na GPU | Pico dos grupos | Variação da VRAM |
| --- | ---: | ---: | ---: | ---: |
| Sem cache, uma execução | 17,357 s | 664,5 ms | 339,9 MiB | 413,9 MiB |
| Criação do cache, uma execução | 17,530 s | 635,0 ms | 338,9 MiB | 413,9 MiB |
| Cinco reusos, medianas dos tempos e maior pico | 1,416 s | 421,9 ms | 162,9 MiB | 413,9 MiB |

Os cinco tempos de chamada com reuso variaram entre 1,393 e 1,437 s. O maior despacho das sete chamadas consumiu 23,12 ms de GPU. A pasta privada ocupou 13.406.208 bytes em blocos de disco durante a observação e ficou vazia ao final. A menor disponibilidade de RAM registrada foi 16.383 MiB. Uma versão que só verificava o próximo pedido de módulo em intervalos regulares mediu mediana de 4,374 s com cache nas mesmas cinco repetições. O aviso antecipado preserva uma leitura nova antes de cada permissão. Clocks e cargas de fundo podem variar entre as séries. O ensaio não estabelece percentis de produção, economia universal nem equivalência de desempenho com o TypeScript.

Também é possível acrescentar `--cache-in "$scratch"` ao final de uma chamada de `check_rules`, depois do filtro de famílias e do opcional `boundaries`. Cada nova invocação começa com o cache vazio.

## Primeiro mês no contrato histórico

A [API de mês](<../../crates/engine/src/scene/month/mod.rs>) executa o [experimento de dois lares](<../../scripts/eval/village-first-month.ts>). Os termos do aluguel e do salário variam entre 1 e 10.000. A fundação, o calendário de trinta dias e a abertura social pertencem ao cenário de LAR-07. O piloto de cem a trezentas pessoas continua com sua rotina anual própria.

`Gpu::months` recebe de um a oito pedidos. Use `Trial::deadline` para parar no vencimento e `Trial::full` para avançar até o fim. `Month::publish` cria uma revisão privada em um novo nome. `Trial::reopen` verifica o [formato HCM1](<native-rules.md#resposta-privada-e-diário-hcm1>) e prepara a reprodução. Envie o pedido ao dispositivo para completar a verificação e receber o mês. `Trial::branch` parte do dia 15 e permite mudar se haverá uma correção. O ramo de interrupção é independente.

- O calendário reúne 36 eventos em 34 instantes. O segundo 1.295.999 encerra o dia 15. Os moradores 0 e 5 recebem decisões todos os dias e o morador 1 recebe uma no dia do encontro. São 61 planos. O resultado conserva os eventos, os saldos, a dívida, os horários, as escolhas e as ofertas recusadas.
- Com aluguel 7 e salário 9, pagar na hora deixa os saldos em 2 e 14. Atrasar um segundo deixa 0 e 16 no vencimento, uma cobrança recusada, principal 7 e uma transferência pendente. No instante seguinte os saldos e a dívida se igualam ao caso pontual. O registro da tentativa recusada permanece.
- Uma conversa com uma única fala produz um fato e duas notícias. A correção acrescenta outro fato e mais duas notícias. Na trajetória interrompida, a urgência sete segundos após a primeira fala gera um segundo fato sem criar novos ouvintes. `Encounter::facts` e `Encounter::notices` expõem as tabelas separadas ao proprietário do mundo.
- A GPU escolhe as operações do calendário, resolve cada regra e forma os pedidos dos dois encontros. A biblioteca transfere esses pedidos, na íntegra, para o controlador de cenas. A conversa e a alternativa de urgência começam da mesma abertura. A decisão da conversa não altera retroativamente as rotinas do mês. Os arquivos conservam os três registros juntos. Entre controladores há transferência pelo host e abertura de outro contexto.

### Teste com reabertura e leitores

Em uma pasta local privada nova, execute os dois processos na sequência, com `bin` e `modules` definidos como no exemplo da vila. O [verificador](<../../crates/engine/examples/check_month.rs>) usa o cache opcional do driver dentro dessa pasta. Cada processo inicia com um cache vazio.

```bash
month_dir=$(mktemp -d ./.hc-month-XXXXXXXX)
"$bin/examples/check_month" "$bin/hc-guard" "$modules" write "$month_dir"
"$bin/examples/check_month" "$bin/hc-guard" "$modules" verify "$month_dir"
```

O primeiro processo publicou 32 cortes do dia 15, de 4.692 a 4.756 bytes, e dois meses de 38.568 e 38.516 bytes. As permissões eram `0600` e novas tentativas com os mesmos nomes foram recusadas. Outro processo conferiu as [32 variantes dirigidas e 16 espontâneas](<../../eval/native/month.txt>) e as [três respostas de encontro](<../../eval/native/play.txt>) nas combinações correspondentes. A equivalência compara os campos numéricos na íntegra, inclusive sorteios e destinatários. O JSON e o hash do estado TypeScript permanecem específicos da referência.

O experimento histórico produziu 96 variantes combinando os 32 roteiros dirigidos com leitor ausente, ativo e em falha. Na API nativa, os leitores operam sobre o mesmo resultado imutável depois da confirmação. O verificador confronta os bytes sem leitura, após as 34 leituras e após provocar uma falha de saída em cada instante em ordem inversa. Entre as 16 sementes espontâneas houve 13 pedidos de ajuda, oito transferências de ajuda e onze encontros. O verificador também altera os valores do contrato, testa uma recusa no mesmo lote de meses válidos e faz dois ramos com correção suprimida. Os ramos conservam o corte e a interrupção.

Em 23/12/2026, na RTX 4070 Laptop, as seis chamadas de oito meses levaram 41,590 s somadas, com 1.450 lançamentos e 889,9 ms nos intervalos da GPU. A primeira chamada, incluindo o preenchimento do cache, consumiu 24,125 s. O maior lançamento dessas seis chamadas foi de 17,68 ms. Nos dois processos completos houve 30 grupos supervisionados, com pico amostrado de RSS de 349,1 MiB por grupo e mínimo de 6.954 MiB livres na placa. O maior aumento observado em relação à primeira leitura do respectivo grupo foi de 677,9 MiB de VRAM. A medida global inclui outras aplicações. Cada lote de oito linhas ocupa 16 MiB de dados no dispositivo. Os tempos de chamada excluem leitura e gravação dos arquivos. Esta é uma medição do cenário histórico, sem extrapolação para o primeiro mês de uma vila maior.

## Regressão conjunta das regras

Em 23/12/2026, o [verificador físico](<../../crates/engine/examples/check_rules.rs>) percorreu as 48 famílias em nove grupos sequenciais na RTX 4070 Laptop. Cada grupo inicia um cliente com cache privado vazio para referências e outro para `boundaries`. As famílias do grupo compartilham o cache dentro de cada invocação. A [vila anual](<#reprodução-em-hardware>) tem entradas, estado e verificador próprios.

| Conjunto | Prova | Lotes | Lançamentos | Soma na GPU | Maior lançamento |
| --- | --- | ---: | ---: | ---: | ---: |
| Referências | 16.391 casos, 345.055 comandos comparados palavra por palavra | 275 | 12.638 | 8,007 s | 25,71 ms |
| Perturbações | 109.304 pares em posições espelhadas, 69.317 recusas iguais e sem dados parciais | 48 | 190 | 0,372 s | 15,89 ms |

As 14.229 linhas de referência originaram 2.162 permutações adicionais de ordens no mercado. Cada família foi percorrida por inteiro com blocos de 64 threads. Os blocos de 128 e 256 exercitaram lotes parciais e cheios. Contamos chamadas repetidas na carga e uma única vez na quantidade de casos. O ensaio de perturbações testa repetibilidade, integridade dos limites e isolamento entre posições. Uma resposta estável para uma entrada modificada pode precisar de revisão semântica adicional.

Os 18 verificadores concluídos somaram 306,47 s de tempo externo, incluindo inicialização, supervisão, leitura, comparação e encerramento. Nas 4.256 amostras dos 323 grupos, observamos 340,62 MiB de RSS máximo por grupo, zero bytes fixados informados, 17.616 MiB de RAM e 6.954 MiB de VRAM livres no mínimo. A maior queda da VRAM livre desde a primeira medição do grupo foi de 677,88 MiB. Esse valor inclui outras aplicações. O maior intervalo entre leituras concluídas foi de 129,43 ms. Todos os grupos confirmaram liberação.

Uma tentativa anterior em `chronicle` terminou por prazo esgotado e foi descartada da medição. O processo foi interrompido e recolhido. Um teste com relógio controlado reproduziu o descarte de respostas já disponíveis ao fim da 24ª leitura. O [supervisor](<../architecture/adr/0092-private-jit-cache.md>) confere a resposta nesse limite sem prorrogar a espera. A solicitação de um módulo de simulação isolado também antecipa a leitura dos sensores. Na primeira série completa, as 39 primeiras famílias usaram o supervisor anterior e as nove restantes foram verificadas após a correção. Os verificadores somaram 484,86 s nessa série. Depois de antecipar também as leituras quando a resposta do trabalhador chega, repetimos as 48 famílias com o mesmo binário de supervisão entre elas. A tabela apresenta essa segunda série. As imagens da GPU, os resultados e as contagens de recusas foram iguais. A carga externa e a memória disponível também mudaram entre as séries.
