# Verificação da conversão após RIG-08

A [conversão](<../engineering/native-migration.md>) está **pausada com uma falha de retomada**. A revisão de referência do motor é `464940e`, a partir da base `8dbe8f5`. O [roteiro](<../../ROADMAP.md>) mantém oito fichas aceitas. Estas provas conferem o recorte histórico e preservam as obrigações de VRM-01 em diante.

## Fontes e reprodução

- Os [447 nomes públicos](<../engineering/native-exports.csv>) foram importados com Node 24 e verificados por identidade de função em 192 arquivos da referência. Há 236 outros valores em tempo de execução. O índice orienta a busca de amostras e lacunas.
- Foram usados os [dois workspaces](<../engineering/native-build.md>), com as travas existentes na revisão da prova, as distribuições fixadas e o alvo `nvptx64-nvidia-cuda`. Um único trabalho por vez no Linux x86-64. A compilação do dispositivo usa `sm_89` e PTX 7.8.
- A primeira tentativa de recompilar o catálogo sob outra raiz detectou identificadores diferentes no código gerado. A variante com o [manifesto local da GPU](<../../kernels/schema/Cargo.toml>) resolveu a diferença no módulo principal. Em 11 famílias ainda divergiam sufixos internos do LLVM. Fixamos uma unidade de geração de código por kernel. O [construtor](<../../xtask/src/ptx/recipe.rs>) verifica a configuração real.
- Duas cópias extraídas por `git archive` em diretórios distintos, sem rede e com fontes somente para leitura, passaram pelos mesmos 698 testes. O inventário de pacotes, as versões, as duas travas e o PTX principal coincidiram. Duas execuções limpas de `cargo xtask ptx` produziram os mesmos 49 módulos e 49 manifestos da [revisão](<../../kernels/probe/reviewed/>). A maior imagem (`play`) tem 976.254 bytes. A configuração com CPU de destino `sm_80`, sozinha ou combinada com `sm_89`, falhou antes da emissão de um pacote aprovado.
- No host Linux, 698 testes aprovados. A cobertura instrumentada do host atingiu 6.200 de 7.138 linhas (86,9%) e 1.052 de 1.314 ramos (80,1%). No pacote do núcleo foram 1.812 de 1.918 linhas (94,5%) e 248 de 292 ramos (84,9%). Na diferença em relação a `8dbe8f5`, 2.758 de 3.091 linhas novas (89,2%). Os dois workspaces passaram na formatação, no Clippy e na geração da documentação. Na verificação adicional dos limites de linhas, parâmetros e complexidade cognitiva, o Clippy ficou sem avisos.
- O [registro do protocolo](<../../crates/schema/tests/registry.txt>) preserva as 50 identificações de modo, os símbolos das entradas e os 122 códigos de operação com o destino de cada um. O teste do carregador procura o símbolo em cada uma das imagens embutidas.
- Na comparação anterior do protótipo, 5.174 testes passaram no Mac mini. Não houve uma execução completa do CI remoto para esta pausa.

Os controles de ausência de campos foram acrescentados depois da revisão do motor e validados separadamente. O código dos kernels e do supervisor permaneceu igual ao da revisão de referência.

## Na placa

Repetimos 251 casos do protocolo RIG na RTX 4070 Laptop, driver 610.57.04. Entre os casos de recusa há entradas barradas antes de criar um contexto.

| Protocolo | Aceites | Recusas esperadas | Verificação |
| --- | ---: | ---: | --- |
| [Carga](<2026-12-22-rig-06-gpu.md>) | 2 | 19 | Duas origens limpas, placa oculta, manifesto, tamanho, símbolos e arquivos inválidos. |
| [Contrato binário](<2026-12-22-rig-07-gpu.md>) | 60 | 24 | Cinco tamanhos, três larguras de bloco, quatro padrões e alterações de campos, bordas ou cabeçalhos. |
| [Despacho](<2026-12-22-rig-08-gpu.md>) | 118 | 28 | 18 combinações, 100 ciclos repetidos, 15 falhas de espera induzidas e 13 outras recusas. |

Nas 15 falhas provocadas após a submissão, nenhum resultado foi confirmado e todos os códigos de liberação foram zero. As chamadas aceitas fecharam os recursos criados. As 3.733 amostras indicaram no mínimo 15.434 MiB de RAM e 7.155 MiB de VRAM disponíveis. O pico de RSS amostrado por grupo foi de 186,9 MiB.

### Operações do protótipo

Repetimos a [regressão conjunta](<../engineering/native-migration.md#regressão-conjunta-das-regras>) nas 48 famílias com o mesmo binário de supervisão. O [CSV por módulo](<2026-12-23-port-families.csv>) identifica os nove grupos na ordem de execução. Em cada grupo, passe os nomes separados por vírgula ao `check_rules` com `--cache-in`. Repita com `boundaries` antes da opção de cache. Cada invocação tem cache privado próprio. O tempo de GPU no CSV soma todos os lançamentos das duas invocações por módulo. O máximo é o maior lançamento individual. A última coluna representa apenas os bytes do maior lote. O contexto e o código da placa têm custo adicional.

| Execução | Comparação | Grupos supervisionados | Lançamentos | Soma GPU | Maior lançamento |
| --- | --- | ---: | ---: | ---: | ---: |
| Referências e permutações | 345.055 chamadas, 16.391 casos | 275 | 12.638 | 8,373 s | 30,73 ms |
| Entradas perturbadas | 109.304 pares, 69.317 recusas repetidas | 48 | 190 | 0,438 s | 42,89 ms |

O módulo `play` respondeu por 11.037 lançamentos e 6,903 s na GPU. `month` respondeu por 1.499 e 0,488 s. A carga por família varia, por isso os totais ajudam a escolher onde investigar nesta bateria. O lançamento mais longo veio de `milling`. Os 18 verificadores levaram 314,73 s, incluindo o custo dos processos, do monitor, da compilação pelo driver e da comparação pelo consumidor.

Nas 4.321 leituras dos ensaios concluídos, houve no mínimo 16.482 MiB de RAM e 6.864 MiB de VRAM livres. Pico de RSS de 366,47 MiB por grupo e intervalo máximo entre amostras de 142,31 ms. A maior queda global de VRAM livre desde a primeira leitura de um grupo foi 767,25 MiB. Nenhum grupo confirmou RAM fixada. Todos encerraram sem recursos pendentes.

Durante uma tentativa de `insight`, `menu` e `utility`, o monitor externo detectou queda rápida de RAM e cancelou o grupo com 14.332 MiB disponíveis. O RSS amostrado do grupo atingiu 85 MiB. Com a carga parada a disponibilidade caiu até 12.499 MiB. Só repetimos o grupo depois de 68 s estáveis com pelo menos 17.243 MiB disponíveis e sem novas escritas em swap. O resultado parcial ficou fora da tabela.

O [inventário por operação](<2026-12-23-port-operations.csv>) contabiliza 14.229 linhas de referência nos 48 arquivos em [eval/native](<../../eval/native/>), excluídos os comentários. Ao sufixar a coluna `module` com `.txt`, `accepted_line` indica a primeira linha aceita desse arquivo para a operação. Há 12.828 saídas com código zero e 1.401 recusas numéricas. A quantidade de linhas aceitas e a quantidade de lançamentos da regressão coincidem por acaso. Uma decisão de domínio desfavorável pode ser um resultado válido de uma operação.

Todas as 122 operações têm referência aceita. Em 28 delas, o conjunto histórico não traz recusa numérica explícita. Como controle separado, `check_rules` no modo `missing` confrontou cada operação com um pedido vazio e o primeiro caso aceito no mesmo lote. As 122 chamadas incompletas retornaram `Invalid` sem dados. As 122 vizinhas preservaram todos os valores. A verificação adicional percorreu 49 lotes com 510 lançamentos. A ausência do corpo testa a validação de formato. Outras entradas inválidas e as decisões de domínio continuam exigindo seus próprios vetores.

### Histórico, vila e sessões

- `check_history` confirmou a ida e volta dos 18.250 dias e os dois agrupamentos das 4.096 cadeias. Foram 256 aceitas e 3.840 recusadas. É um teste de calendário e de composição de registros.
- `check_exposure` comparou os 16.777.216 limiares da função histórica byte a byte. O resumo SHA-256 foi `c6db83b2f828d3e243a9b9227260796e1381228cbe4c323c88c8b84aadce80e4`.
- `check_village` confirmou as 16 receitas de fundação e os cortes da simulação. O teste também reabriu 64 revisões, continuou 32 delas, confrontou os arquivos com a execução direta e recusou tanto um arquivo adulterado como um lote com entrada inválida.
- `check_scene` produziu e reabriu um diário de 12 entradas, tick 13, 18.948 bytes. Os casos de adulteração, truncamento e extensão do arquivo foram recusados. O teste seguinte parou em `resume`.
- Os resultados anteriores do mês de dois lares, da campanha e da comparação de desempenho permanecem como evidência histórica. A rodada atual não repetiu essas partes depois do bloqueio.

## Falha em aberto na retomada da cena

Em 23/12, com o cache do driver desligado, `check_scene write` e `read` passaram. Na abertura do arquivo `cut.hcs` em `resume`, bloco de 256 threads, a espera por progresso se esgotou. O consumidor recebeu `Transport(Worker)` antes de usar as sete entradas restantes. A [abertura](<../../crates/engine/examples/check_scene.rs>) sinalizou a falha no `unwrap` do exemplo. O supervisor interrompeu e recolheu o processo. A última autorização de memória ocorreu em 11.320.113 µs. Decorreram 24 leituras até a interrupção em 13.724.386 µs, com 17.358 MiB de RAM disponível no mínimo durante a tentativa. Nenhum dado novo foi publicado.

```text
reservation_sample_us=11320113
at_us=13724386 decision=Interrupt(Missing) fault=Worker signal_us=13724406 reaped_us=13927445
Erro: lote interrompido (Late) — Solução: confira o lote, a placa e o registro do supervisor
Transport(Worker)
```

O trecho acima reúne os campos relevantes do registro. A ordem de carga e a atividade do processo sugerem investigar o custo da compilação a frio e a chegada de pedidos entre a última medição e a decisão de cancelar. O relatório conserva só a amostra da última autorização. Sem os instantes e a sequência dos demais pedidos, a causa e o módulo exato ainda são incertos.

### Caso de diagnóstico proposto

Rascunho não executado, preservado no ponto da pausa. Destino previsto em [tests/inspect.rs](<../../crates/driver/src/bin/hc-guard/tests/inspect.rs>). O supervisor ainda não emite a série `permit=` esperada neste rascunho. A próxima sessão precisa testar o diagnóstico com o relógio controlado e preservar as interrupções na ausência de progresso ou de telemetria válida.

```rust
#[test]
fn given_a_cold_program_when_loading_expires_then_grants_identify_the_stalled_step() {
    let mut h = Fake {
        program: vec![500_000, 1_000_000, 3_700_000],
        loaded_at: 4_500_000,
        ..Fake::default()
    };
    let mut lab = Lab::program();
    assert_eq!(lab.load(&mut h, key()), Err(Failure::Late));
    let mut out = Vec::new();
    lab.report(&mut out).unwrap();
    let report = String::from_utf8(out).unwrap();
    let steps: Vec<_> = report.lines().filter(|s| s.starts_with("permit=")).collect();
    assert_eq!(steps, ["permit=1 sample_us=600000", "permit=2 sample_us=1100000"]);
    assert!(report.ends_with("reservation_sample_us=1100000\n"));
    assert_eq!(h.us, 3_500_000);
    assert_eq!(h.kills, [1]);
}
```

### Como confirmar a correção

1. Reproduzir o problema com a [sequência de cena](<../engineering/native-migration.md#sessões-observação-e-ramos>) em diretório privado novo. Conservar os tempos de pedido, autorização, resposta e encerramento por módulo. Diferenciar tempo de compilação, espera por sensores e execução.
2. Isolar a causa com um teste que falhe antes da correção. Confirmar o comportamento no último instante permitido e no instante seguinte. Não ampliar prazo, ocultar falhas ou recorrer a repetição automática para obter um aceite.
3. Repetir em processos separados `write`, `read`, `resume`, `fork`, `observe`, `campaign` e `reunion`. Exigir igualdade dos bytes entre continuação e execução direta, distinção do ramo, perspectivas sem vazamento e liberação dos recursos. Verificar também o cache privado e a [continuação do mês](<../engineering/native-migration.md#primeiro-mês-no-contrato-histórico>).
4. Revalidar os testes afetados e os limites de memória. Uma falha deve interromper a tentativa sem alterar o corte original. Só continuar a fila formal após resolver a pendência e conferir as evidências.

## Interpretação

A geração em lote e a latência de uma única trajetória têm resultados distintos. Os [tempos comparáveis](<2026-12-23-port-village.md>) incluem sobrecargas do host. A publicação usa arquivos imutáveis e formatos próprios. As referências históricas seguem necessárias para testar cenários além dos já exercitados, incluindo a composição dos contratos e as diferenças entre representações.

A execução da GPU e os testes instrumentados de host medem superfícies distintas. Não se projeta um percentil 95 de uma simulação de 50 anos a partir de poucos ensaios de um ano. A carga deve recuar diante da pressão de memória. Tentativas interrompidas não entram nas séries completas.
