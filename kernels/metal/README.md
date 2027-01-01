# Compilar as sondas Rust para Metal

## Plano de testes anterior à coleta

1. Compilar `hc_dispatch_v1`, `hc_memory_v1`, `hc_draws_v1`, `hc_history_v1`, `hc_village_v1` e `hc_advance_v1` em diretório isolado. Conferir os símbolos, a identidade das fontes e das bibliotecas e a validação do Metal. Repetir em outro diretório e comparar os bytes.
2. Recusar instruções incompatíveis, entradas alteradas, metadados de outro alvo e uma versão de ferramenta diferente da fixada.
3. Recusar a substituição de arquivos existentes. Uma compilação incompleta não deve produzir manifesto de sucesso.
4. Na placa, comparar os vetores e sentinelas do projeto antes de confiar em qualquer resultado. A compilação isolada não mede o funcionamento do dispositivo.

## Ferramentas e reprodução

O perfil testado usa macOS 27.2 em Apple Silicon, Python 3 com a biblioteca padrão, Rustup com Rust 1.100.1 e o compilador Apple Metal 32023.921 do Xcode. Na raiz, confira o perfil e execute em sequência.

```bash
rustup run 1.100.1 rustc -V
xcrun metal --version
python3 -B kernels/metal/test_build.py
out=$(mktemp -d)
python3 -B kernels/metal/build.py "$out"
cat "$out/manifest.json"
```

A saída deve ser um diretório novo ou vazio. O [programa de construção](<build.py>) cria as bibliotecas da tabela e publica o manifesto por último. O [driver Rust](<../../crates/driver/build.rs>) usa esse mesmo programa em uma pasta própria do Cargo. O conteúdo temporário e os binários ficam fora do Git. Se uma ferramenta faltar, instale a distribuição fixada e confira `xcrun --find metal` antes de repetir. Não há execução de regras na CPU.

## Ligação com as fontes Rust

| Biblioteca | Entrada | Fonte e limites |
| --- | --- | --- |
| `dispatch.metallib` | `hc_dispatch_v1` | [Vetor de despacho](<../probe/dispatch.rs>), de 1 a 1.025 linhas com quatro palavras por linha e 16 palavras de guarda de cada lado. |
| `memory.metallib` | `hc_memory_v1` | [Sonda de memória](<../memory/mod.rs>) e [registro de 28 palavras](<../../crates/schema/src/memory.rs>). Em HCVM o adaptador confere os endereços das colunas na mesma reserva. Em [HCPR](<../../docs/engineering/native-publication.md>) há uma linha e 64 palavras residentes. Em [HCQ6](<../../docs/engineering/native-capacity.md>) a contagem e a emissão compartilham 128 palavras. |
| `draws.metallib` | `hc_draws_v1` | O [adaptador de lote](<draws.rs>) chama a mesma [função Philox](<../src/draws.rs>) usada por [Counter](<../src/history/random.rs>). A operação cobre o bloco de quatro saídas do contador. A escolha ponderada e as demais operações históricas ficam fora desta entrada. |
| `history.metallib` | `hc_history_v1` | A [família de história](<../src/history/mod.rs>) oferece `Draw`, `Counter`, `Reconstruct`, `Join`, `Reflection`, `Branch`, [`Timeline`](<../../docs/engineering/native-timeline.md>) no formato original de [lote](<../../crates/schema/src/batch.rs>). |
| `geography.metallib` | `hc_history_v1` | [Geração e rotas](<../../docs/engineering/native-geography.md>) e [ocupação da vila](<../../docs/engineering/native-occupation.md>) pela operação `Geography`. |
| `resident.metallib` | `hc_history_v1` | [`Resident`](<../../docs/engineering/native-resident.md>) com o mesmo formato e uma função especializada no estado individual. |
| `planning.metallib` | `hc_history_v1` | [Escolha de refeição e replanejamento ao encontrar uma porta trancada](<../../docs/engineering/native-planning.md>) e [controle da caminhada pelo jogo](<../../docs/engineering/native-walk.md>) pela operação `Planning`. |
| `production.metallib` | `hc_history_v1` | [Fechamento de uma jornada, com insumos, produção e remuneração](<../../docs/engineering/native-production.md>) pela operação `Production`. |
| `encounter.metallib` | `hc_history_v1` | [Turno de fala, interrupção e escuta](<../../docs/engineering/native-encounter.md>) pela operação `Encounter`. |
| `trade.metallib` | `hc_history_v1` | [Venda, crédito, pagamento e consumo da porção](<../../docs/engineering/native-trade.md>) e [confiança no fiado](<../../docs/engineering/native-credit.md>) pela operação `Trade`. |
| `village.metallib` | `hc_village_v1` | O [piloto anual](<../src/village/mod.rs>) recebe uma receita de 24 palavras e gera uma linha de 65.536 palavras por vila. |
| `advance.metallib` | `hc_advance_v1` | A [continuação](<../src/village/resume.rs>) recebe a revisão conferida e uma nova data. A segunda metade da linha de 131.072 palavras contém o resultado. |

O buffer 0 é o registro em memória de dispositivo. O buffer 1 contém a contagem `u32`. A grade tem uma dimensão e grupos inteiros de 64, 128 ou 256 threads. As quatro coordenadas de lançamento vêm do dispositivo. Cada linha de `draws` ocupa 11 palavras `u32`, entre guardas de 16 palavras antes e depois do conjunto. As posições 0 e 1 contêm a chave. De 2 a 5 fica o contador. De 6 a 9 ficam as quatro saídas. A posição 10 recebe `0x80000000 | (índice << 16) | largura`. São aceitas de 1 a 1.025 linhas. O consumidor deve conferir todas as saídas, a marca de conclusão de cada linha e os guardas.

Cada linha de `history` ocupa 512 palavras. As primeiras 16 e as últimas 16 são guardas. As 256 de entrada incluem a operação e o comprimento. As palavras 272 e 273 registram a conclusão e a propriedade da linha. A partir de 274, o consumidor recebe o estado, a contagem e os valores. Uma recusa conserva a contagem de saída em zero. O [exemplo](<../../crates/engine/examples/check_rules/local.rs>) usa o mesmo arquivo de referências da verificação CUDA.

## Fronteira de compilação

A [ponte de compilação](<bridge.py>) prepara cópias isoladas dos fontes revisados. Adapta a assinatura de lançamento e troca os quatro registradores NVPTX por parâmetros do dispositivo. Na sonda, a comparação dos quatro campos do cabeçalho vira quatro comparações de palavras com as mesmas leituras voláteis e na mesma ordem. A comparação de arrays original produz um inteiro de 128 bits que falhou na compilação nativa com `metal-tt`. A montagem e a validação da biblioteca sozinhas não detectaram essa incompatibilidade.

O Rust gera LLVM IR sem código executável do host. A ponte restringe os módulos a uma função por biblioteca. Preserva as operações de domínio e ajusta a sintaxe de ponteiros tipados, os espaços de endereços e as indicações de otimização para AIR 2.9. Os [metadados da interface](<abi.ll.in>) identificam os dois buffers e a geometria. O conjunto de ferramentas da Apple monta o AIR, liga cada biblioteca, confere seu símbolo, valida o formato e traduz a entrada para `applegpu_g13g-apple-macosx27.2` sem executar na placa.

A [preparação de história](<history_bridge.py>) distribui os braços revisados de `history::apply` entre bibliotecas especializadas e preserva a recusa de operação desconhecida. Para especializar a chamada, o parâmetro do resolvedor recebe o tipo de ponteiro da função que já era passada. O compilador incorpora as funções auxiliares na entrada e mantém a verificação de estouro. Em [Branch](<../src/history/identity.rs>), o adaptador expande a comparação dos dois campos de cada registro em ordem, conservando a interrupção na primeira diferença. Assim o compilador consegue incorporar a comparação sem uma pilha local. A construção recusa avisos de limite excedido do compilador de destino mesmo quando o processo termina com código zero. O adaptador só admite os blocos terminais de falha identificados na revisão do IR (14 em história, 54 em geografia, 78 no estado individual, 15 no planejamento, um na produção, 53 em encontros e dois no comércio), com asserções e verificações de estouro de soma, subtração, multiplicação e deslocamento à esquerda. Cada um interrompe a execução por `llvm.trap` e `unreachable`. Um comando com falha ou uma linha sem conclusão descarta todo o lote. As recusas previstas das regras continuam como dados de cada linha.

Os resumos SHA-256 das fontes, do LLVM IR e das bibliotecas são controles obrigatórios. O manifesto inclui também o resumo do texto AIR. Uma divergência interrompe a construção. Para mudar o perfil, revisar as fontes, o IR e a interface, reconstruir em dois diretórios independentes e repetir os vetores positivos e negativos no dispositivo. O Metal e o PTX geram artefatos distintos. O resultado de uma placa não comprova o da outra.

## Vila e continuação

A [ponte do piloto](<village_bridge.py>) usa o mesmo código Rust dos kernels CUDA e o mesmo formato HCV1. Cada grupo inteiro coopera em uma vila. A adaptação substitui os registradores da grade e a sincronização por `air.wg.barrier(1, 5, 1)`, a operação emitida pelo compilador Metal para `threadgroup_barrier(mem_flags::mem_device)`. O compilador Rust pode duplicar uma chamada de barreira ao separar o dono das demais threads. Para mantê-la em um ponto comum, a última barreira recebe e devolve o estado de conclusão de cada thread. A ponte exige nove barreiras na fundação e onze na continuação.

As verificações de intervalos usam iteração na mesma ordem com parada na primeira falha. A publicação expande em ordem os doze campos de totais. Isso evita manter iteradores em pilha privada. A compilação conserva a verificação de estouro. As 153 ou 218 saídas de falha do IR convergem para um único bloco terminal com `llvm.trap`. A primeira tradução da continuação com blocos separados excedeu o limite de fluxo do compilador nativo.

A thread zero devolve a geometria e o marcador `DONE` em caso de sucesso. Em caso de recusa da regra, a interface Metal devolve `0x484301ff` no lugar de `DONE`. A marca de recusa é interna ao executor. Um arquivo publicado usa a mesma representação canônica do piloto. Consulte o [exemplo reproduzível](<../../docs/engineering/native-metal-village.md>).
