# Escolha de refeição e revisão do plano

## Plano de testes de NPC-02

1. **T1** · Comparar o mesmo morador saciado e após seis horas de jejum.
   Alterar separadamente a lembrança de ajuda, a sociabilidade e o medo.
   Só quem recebeu uma impressão pessoal pode escolher o contato.
2. **T2** · Identificar a casa pela ocupação. Comparar a viagem de duas
   ruas com a rota direta e verificar o prazo no relógio, inclusive acima
   de 32 bits. A duração da viagem deve poder alterar a escolha.
3. **T3** · Revelar a porta trancada na chegada. Replanejar localmente,
   conservar a fome e seu resto, as porções e a versão anterior.
   Recusar uma notícia de outro ator, uma chegada prematura e uma tentativa
   repetida no plano revisto. Verificar os limites e as três larguras.

## O que o jogo recebe

Para [NPC-02](<society-dag.md#npc-02>), a [API Rust](<../../crates/engine/src/planning.rs>) devolve uma intenção privada por vez. Um morador passa seis horas sem comer e decide ir para casa. O caminho mais rápido leva 30 segundos por duas ruas. Quando chega, a porta está trancada. Sem um contato conhecido a quem recorrer, ele decide procurar comida ali perto. Ainda sente a fome acumulada durante o percurso.

1. Use um [morador](<native-resident.md>) já avançado pela GPU. Passe a `LocalGpu::plan_meal` esse estado e um `MealContext` com o mapa, a [ocupação](<native-occupation.md>) confirmada daquele mapa e o local atual.
2. Se o plano for `WalkHome`, guarde o itinerário de `walk()`. Enfileire seu `event(id, plano.actor())` no [relógio](<native-timeline.md>). A rota não desloca o ator por si só. Apenas uma chegada confirmada permite apresentá-lo à porta.
3. Se o morador observar a porta trancada, use `LocalGpu::discover_locked` com o plano e o estado do mesmo ator atualizado até a chegada. A observação também pode ocorrer ao tentar comer em casa, no próprio instante da decisão. O plano revisto registra a descoberta, o local da porta e a necessidade atual. O original continua disponível para comparação.

O coordenador da simulação conserva a identidade do ramo, o vínculo com o mapa de origem e a confirmação da chegada. A biblioteca confere cenário, saldos, referências, capacidades e formato das faixas. Mapas distintos com os mesmos IDs e capacidades podem passar por essas verificações. A API exige o mapa original e não autentica sua procedência. O retorno físico do jogo deve passar pelo [contrato de ações](<society-dag.md#jog-01>) antes de gerar uma observação. Uma nova chamada inicial de `plan_meal` avalia a situação anterior à descoberta. O consumidor guarda a revisão para continuar o plano.

`EatAtHome` pede a porção da pessoa. `AskForFood` identifica alguém a quem pedir ajuda. A escolha não confirma estoque alheio, aceitação do pedido, transferência ou consumo. Os efeitos da refeição em estoque e fome cabem a [MER-02](<society-dag.md#mer-02>). Nenhum dos dois métodos usa sorteio.

## Regra de escolha

A [regra compartilhada](<../../kernels/src/history/planning.rs>) usa inteiros e apenas a perspectiva do próprio ator. Os números de escolha são hipóteses locais desta prova de conceito. O limiar de refeição rotineira não altera a [urgência corporal](<village-needs.md>) de 7.500.

- Abaixo de 1.000 pontos de fome, equivalentes a quatro horas desde o déficit zero, a intenção é `Wait`. Com fome suficiente, porção e acesso no local da casa, a preferência é `EatAtHome`.
- O candidato a ajudar é a fonte reconhecida do ganho pessoal significativo mais recente. A força é a parte inteira de `importância × fidelidade / 10.000`. Força zero, origem desconhecida e o próprio ator ficam de fora. Uma ameaça ou ofensa significativa posterior do candidato cancela essa opção. A janela contém até oito impressões pessoais em ordem de recebimento.
- A confiança momentânea é a força do ganho mais a sociabilidade menos o medo atual. Se o valor for negativo, o ator evita o pedido. Caso contrário, escolhe `AskForFood` se a porção estiver inacessível ou se a confiança somada ao custo da viagem chegar a 7.000. Cada segundo vale um ponto até 10.000.
- Sem um pedido preferível, o morador escolhe `WalkHome` se tiver uma porção acessível ou `SeekFood` para procurar comida localmente. Uma porta trancada bloqueia o acesso sem apagar a porção atribuída.

No [exemplo físico](<../../crates/engine/examples/check_planning.rs>), o ganho de força 6.000, a sociabilidade zero e o medo de 500 dão confiança de 5.500. Somando 30 segundos, o morador prefere caminhar. Com uma viagem de 1.500 segundos, o mesmo morador pede ajuda. Outro morador que não recebeu a impressão não pode escolher aquele contato.

## Transporte e limites

`Rule::Planning` tem código 17 em `History`. Cada palavra tem 32 bits. Tempos de 64 bits usam a parte baixa primeiro. A sociabilidade usa complemento de dois. A primeira palavra define a operação. A tabela cobre a escolha e a descoberta na chegada. As operações 3 a 5 tratam da [pausa, confirmação e revisão por bloqueio no caminho](<native-walk.md>).

| Operação | Entrada após o código | Resposta incluindo o código |
| --- | --- | --- |
| 0 · localizar | Ator, população, quantidade de casas, faixas com prédio, local, primeiro morador, quantidade e porções | 0, ator, prédio, local, indicador de porção |
| 1 · escolher | Estado privado, referência ao lar, dois zeros, lembranças | 1, estado da decisão e intenção |
| 2 · revisar | Estado privado atualizado, referência ao lar, ator e intenção do plano anterior, lembranças | 2, estado da decisão e intenção |

O estado privado inclui ator, instante, pontos e resto de fome, sociabilidade e medo. A referência ao lar leva o local de origem, prédio, destino, indicador de porção e instante de chegada. As lembranças começam pela quantidade. Cada uma leva destinatário, reconhecimento, fonte, sinal, importância, fidelidade e instante. O reconhecimento permite distinguir a pessoa zero de uma fonte desconhecida.

A decisão tem 15 palavras. Após a operação vêm ator, instante, pontos e resto, local atual, prédio, destino, indicador de porção, chegada, intenção, alvo e indicador de porta trancada. As intenções em ordem de 0 a 4 são `Wait`, `WalkHome`, `EatAtHome`, `AskForFood` e `SeekFood`. Só um pedido nomeia um alvo.

Cada plano inicial usa três submissões. A GPU localiza a faixa do morador, resolve a [rota](<native-geography.md>) e escolhe. A rota é uma opção avaliada antes da escolha, inclusive para quem acaba esperando. Sem caminho ou em caso de estouro de tempo, a API preserva o `RouteError` da viagem. Uma revisão usa uma submissão. Outro ator recebe `Denied`, o instante errado recebe `Time` e um plano sem tentativa de acesso recebe `Conflict`. Uma falha encerra a chamada sem publicar um plano parcial.

## Reprodução

Os [vetores de referência](<../../eval/native/history.txt>) cobrem a caminhada, a revisão e a notícia prematura. O consumidor físico usa 64, 128 e 256 threads por bloco, com lotes de 1, 31, 32, 33 e 1.025 linhas. Siga as restrições de carga e memória do [ambiente Metal](<native-metal.md#execução-local>).

```bash
cargo test --frozen -p hermeneutic-core --lib planning::
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_planning
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_planning" "$target_dir/release/hc-guard"
```
