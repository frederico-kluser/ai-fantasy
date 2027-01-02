# Parâmetros da vila de referência

## Plano de testes de CAL-01

O [cenário CAL-01](<society-dag.md#cal-01>) parte da [vila do criador](<authored-village.md>). A calibração automática e a escolha de contratados pertencem a etapas posteriores. As escolhas assistidas e os números do criador passam pelas mesmas regras de domínio na GPU.

1. **T1** · Consultar unidades, faixas e campos fixos. Comparar a configuração assistida com seus oito parâmetros explícitos. Alterar a duração de um ciclo, os materiais e o caixa. Verificar o potencial da oficina sem consumir recursos nem pagar antecipadamente. Recusar valores fora da faixa, local impróprio e escassez em desacordo com o pedido.
2. **T2** · Fazer surgir fome e desgaste por tempo e uso da ferramenta. Comparar a escolha de uma só atividade em janelas de 59, 60 e 300 segundos. Procurar, pagar e falhar na retirada devem preservar as duas necessidades. Distinguir a refeição da conclusão do reparo. Recusar uso superior ao tempo decorrido e conclusão de uma atividade indisponível.
3. **T3** · Formar uma vila de 100 pessoas com contas, vínculo, propriedade e endereço fornecidos pelo criador. Conferir casas e lotes autorizados, competências, ferramentas iniciais e vagas sem titular. Comparar as opções assistidas, os valores explícitos e a repetição com a mesma semente. Mudar apenas a semente. Repetir com 60 porções e crise solicitada, conservando o déficit de 40. Recusar ferramentas em excesso e uma ocupação sem vagas suficientes.

Testar a recusa de recibos que apresentam uma refeição de um segundo ou um reparo de 60 segundos. Antes de aceitar um recibo, testar também uma vaga reduzida a um segundo, a transferência da ferramenta do morador 19 ao 20 sem mudar a quantidade e um potencial anulado com a folha de pagamento preservada. A prova usa blocos de 64, 128 e 256 threads. Os testes locais de transporte cobrem o programa HCS1 de código 18, quadros incompletos, referências trocadas e divulgação acidental de dados privados. A demonstração do consumidor e a qualificação física permanecem pendentes.

## Configuração pelo criador

A [API Rust](<../../crates/engine/src/parameters.rs>) recebe um `AuthoredVillage` importado, o ID do edifício da oficina, uma semente de 64 bits e uma escolha de configuração. O criador fixa o mapa, as permissões, os moradores de origem, seus vínculos, contas, bens e postos. A geração usa o perfil de 100 pessoas e uma oficina de alimentos. O local da oficina precisa de um ID diferente de zero, pois o relógio reserva o recurso zero para acontecimentos sem disputa. A importação de UNI-01 aceita o local zero, inclusive para a oficina do seu exemplo. A ocupação não exige exclusividade temporal. Para oferecer turnos em CAL-01, o criador precisa fornecer uma oficina em outro local. O [relógio](<../../kernels/src/history/timeline.rs>) serializa os concorrentes pelo recurso e o [contrato de produção](<../../crates/engine/src/production.rs>) usa o local da oficina como recurso. A configuração recusa a oficina no local zero com `Refusal::Conflict`, sem remapear seus IDs. Outros prédios e moradias ainda podem usar o local zero. Um mercado ou uma oficina com capacidade zero não serve como posto de produção.

Use `Catalog::load` para consultar os limites e tempos correntes e `Design::assess` para comparar cenários antes de gerar os moradores. O [programa 18](<../../kernels/src/society/parameters.rs>) traduz as opções assistidas em campos inteiros e submete ambas as formas de configuração à mesma validação. Os valores não são ajustados silenciosamente. Nenhuma etapa depende de IA.

| Campo de `Values` | Unidade | Faixa inclusiva | Configuração assistida |
| --- | --- | --- | --- |
| `portions` | Porções iniciais | 0 a 300 | 120 com `Enough`, 60 com `Shortage` |
| `materials` | Unidades de insumo | 0 a 4.096 | 48 |
| `cash` | Unidades de dinheiro da oficina | 0 a 1.000.000 | 28.800 |
| `seconds_per_portion` | Segundos de trabalho por porção | 60 a 3.600 | 600 com `Standard`, 300 com `Fast` |
| `inputs_per_portion` | Unidades de insumo por porção | 1 a 16 | 2 |
| `wage_per_second` | Unidades de dinheiro por segundo trabalhado | 1 a 8 | 1 |
| `vacancies` | Períodos consecutivos de uma hora | 1 a 8 | 4 |
| `tools` | Ferramentas iniciais dos novos moradores | 0 a 100 | 20 |

O cenário regular exige pelo menos 100 porções. Uma crise alimentar exige menos de 100. A ocupação independe da velocidade de produção futura. Um estoque inicial insuficiente continua insuficiente mesmo que a oficina possa produzir o que falta depois.

### Como interpretar o potencial da oficina

A GPU calcula três limites em porções inteiras, com descarte das frações.

1. O limite de tempo multiplica o número de vagas por quantos ciclos completos cabem em 3.600 segundos. O tempo que sobra em um período não passa ao seguinte.
2. O limite de material divide o estoque de insumos pelo consumo de cada ciclo.
3. O limite financeiro divide o caixa pelo produto entre os segundos de um ciclo e o salário por segundo.

O menor dos três valores dá o potencial. O leitor confere que o potencial atinge um dos limites declarados sem exceder os demais. Confere também se a folha corresponde aos ciclos, à duração e à remuneração informados, sem extrapolar o caixa. Os testes de regressão reproduziram a aceitação de potencial zero apesar dos três limites positivos e de uma diferença de uma unidade na folha. A folha prevista cobre apenas esses ciclos completos. Com quatro períodos, seis ciclos por hora e 48 insumos, o potencial é de 24 porções. Dobrar a velocidade mantém o limite de material em 24. Subir o estoque para 96 insumos permite 48 porções. Reduzir o caixa para 900 nessa última configuração permite três.

A estimativa supõe a presença de pessoas em todos os períodos necessários. Nenhum pagamento ou consumo de insumo ocorre na estimativa. A presença, o contrato e a [produção efetiva](<native-production.md>) exigem novas decisões e autorizações. A calibração automática e o teste de especializações livres ficam para as próximas fichas.

## Necessidades concorrentes

O [ensaio de autoria](<../../crates/engine/src/parameters/needs.rs>) compara hipóteses independentes. Cada `Trial` informa fome, desgaste, tempo transcorrido até a escolha, segundos de uso da ferramenta dentro desse intervalo, tempo disponível e uma hipótese de resultado. O tempo decorrido pode chegar a 86.400 segundos. A janela oferece de zero a 3.600 segundos.

A GPU acrescenta 250 pontos de fome por hora transcorrida e 2.000 pontos de desgaste por hora de uso. A representação de [necessidade](<native-resident.md>) conserva o resto em unidades de 1/3.600 de ponto. Cada déficit satura em 10.000. A partir de 1.000 pontos, uma necessidade disputa o tempo se a ação couber na janela. Uma refeição ocupa 60 segundos e um reparo, 300. A maior necessidade elegível vence. A fome vence o empate. Sem ação elegível, a pessoa espera.

Na hipótese de seis horas transcorridas e uma de uso, os déficits são 1.500 e 2.000. Com 59 segundos, a pessoa espera. Com 60, pode comer. Com 300, o reparo tem prioridade. Procurar um prestador, pagar ou falhar na retirada conserva ambos os déficits. A refeição concluída reduz a fome em até 1.200 pontos e o reparo concluído zera o desgaste. Concluir uma ação diferente da escolhida produz uma recusa.

O ensaio devolve a escolha, o tempo exigido e os déficits resultantes. O leitor confere a duração exata de cada ação, inclusive o zero da espera, e exige que caiba na janela. Os dois testes de regressão reproduziram a aceitação de durações menores. Não altera o relógio nem os bens de uma partida. Ele não comprova pagamento, retirada, posse ou prestação real do serviço. A execução usa os registros de seus próprios domínios, como o [livro de retirada](<native-pickup.md>). As regras de desgaste, duração do reparo e desempate são fixas neste perfil de referência.

## Formação de uma vila

O método [Design::form](<../../crates/engine/src/parameters/founding.rs>) avalia a configuração, chama `AuthoredVillage::populate` no programa 17 e envia ao programa 18 os IDs confirmados, a quantidade de moradores de origem, a semente, a oficina e as quantidades de períodos e ferramentas. O coordenador só publica a fundação após receber e verificar todas as tabelas. A falha de uma etapa deixa a entrada preservada.

- A ocupação conserva as casas autorizadas, os IDs de pessoas, as contas, os direitos às porções e as propriedades declaradas. O estoque não distribuído alimenta o saldo inicial da oficina. Receber o direito a uma porção não reduz a fome.
- Cada pessoa recebe duas competências iniciais, para produção de alimento e reparo. O contador Philox usa `[0, pessoa, 18, 0]` e a chave usa as metades baixa e alta da semente. Os restos das duas primeiras palavras por 10.001 fornecem os valores em pontos. O perfil conserva o sorteio completo para conferência.
- A quantidade de ferramentas deve caber entre os moradores gerados. A GPU atribui uma a cada um dos primeiros novos moradores até atingir o pedido. O desgaste inicial usa o resto da terceira palavra por 10.001. A ferramenta inicial é identificada pelo proprietário em um espaço próprio. Nenhum bem informado pelo criador é substituído. O leitor exige que os IDs dos proprietários coincidam, em ordem, com os primeiros novos moradores autorizados. O teste de regressão transferiu a ferramenta do morador 19 ao 20 sem alterar o total. A conferência anterior aceitava essa troca.
- As vagas são intervalos semiabertos de uma hora na mesma oficina, em ordem a partir do segundo zero. Cada uma tem um índice local e nenhum titular. O leitor exige o primeiro início no segundo zero, continuidade e 3.600 segundos exatos por vaga. O teste de regressão reproduziu a aceitação indevida de uma vaga final de um segundo. Os postos originais da ocupação UNI-01 continuam separados. O consumidor de referência não fornece postos nem contrata pessoas.

O alcance se limita a uma estação, duas competências iniciais e uma ferramenta adicional por novo morador. A definição de turnos não resolve a seleção de candidatos, o aprendizado, a viagem ou a manutenção de um estoque ao longo de 30 dias. Os perfis e saldos ficam com o coordenador de confiança.

## Transporte e conferência

A ABI HCS1 e os limites de memória permanecem os mesmos. Cada linha usa uma operação do programa 18.

| Operação | Palavras de entrada | Palavras de resposta |
| --- | --- | --- |
| 0 · Catálogo | 1 | 24, com oito pares de limites e oito constantes |
| 1 · Avaliação | 9 assistidas ou 15 explícitas | 13, com oito valores e cinco resultados |
| 2 · Perfis | 108, com 100 IDs de pessoas | 800 mais quatro por período ofertado |
| 3 · Necessidades | 9 | 6 |

As primeiras verificações falharam por ausência da API Rust, de `Program::Parameters`, da identidade do módulo e do plano de prova. Uma entrada incorreta da ocupação também passou da validação de bibliotecas até que o coletor vinculasse os dois programas. Os [testes da API](<../../crates/engine/tests/village_parameters.rs>) verificam a ausência do dispositivo. Os [testes de transporte](<../../crates/engine/src/parameters/tests.rs>) usam quadros fixos. Para repeti-los, use os [alvos descartáveis](<version-evidence.md#descarte-automático>) com `cargo test --frozen -p hermeneutic-core --test village_parameters` e `cargo test --frozen -p hermeneutic-core --lib parameters`.

O [consumidor](<../../crates/engine/examples/check_parameters.rs>) verifica os dois fundadores da casa fechada, 60 lugares em três casas abertas e outros 38 em um lote autorizado. Confere o direito inicial à comida, os 20 novos equipamentos, os quatro turnos, os sorteios e a escassez solicitada. Uma alteração na metade alta da chave deve preservar a ocupação e mudar o sorteio de um novo morador.

A inspeção do LLVM gerado no Linux com Rust 1.100.1 mostrou a anotação de intervalo `range(i32 0, 36000001)` no resultado e no primeiro argumento de operações de mínimo. O limite corresponde aos 10.000 pontos em unidades de 1/3.600. A [ponte para AIR 2.9](<../../kernels/metal/bridge.py>) remove essas duas anotações no programa de parâmetros. O [teste de regressão](<../../kernels/metal/test_build.py>) falhou com a anotação e depois confirmou que o mínimo e os dois operandos foram mantidos. A inspeção não executou a simulação. A confirmação da biblioteca exige o compilador do perfil Apple.

O [plano Metal](<../../scripts/metal/plans/parameters.py>) prevê 45 chamadas de uma linha e um lote de quatro por largura. As três larguras juntas somam 138 despachos e 147 linhas por modo. O lote mistura um catálogo válido e três entradas recusadas. Na revisão limpa e com a supervisão do [perfil Metal](<native-metal.md#execução-local>), use `bash scripts/metal/qualify.sh parameters DIRETORIO_NOVO SHA_BASE` e verifique a prova com `python3 -B scripts/metal/record.py parameters DIRETORIO_NOVO`. A [prova no Apple M1](<../evaluation/poc/CAL-01.md>) confirmou a mesma saída nos quatro modos antes e depois da integração do programa de viagens.
