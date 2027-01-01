# Lares, empregos e rotinas mutáveis

## Plano de testes de FUT-04

1. **T1** · Comparar todas as colunas do mapa antes e depois da ocupação. Uma porção por pessoa no primeiro dia deixa 40 em falta para 100 moradores com 60 porções. Reduzir a capacidade para 99 e conferir o diagnóstico de moradia. Usar as mesmas colunas de um mapa gerado. Confirmar Ana com dois familiares e nenhuma procuração automática.
2. **T2** · Concluir um turno e conferir presença, insumos, produção e os dois saldos. Recusar pagamento sem insumos e encerramento retroativo. Encerrar o vínculo antes do segundo turno. Conservar a primeira visita e o primeiro salário. Confrontar fome alta e chegada tardia com uma oferta vigente.
3. **T3** · Bifurcar o mesmo corte. Localizar o primeiro encontro perdido por mudança de caminho. Confirmar que uma busca sem contato não concede emprego. A presença de terceiros não informa a demissão.
4. **Transporte** · Conferir quadros congelados, referências, limites, etiquetas e recusas sem GPU. No consumidor físico, repetir as três provas nas larguras 64, 128 e 256.

## Formação e vínculos

Na [API Rust](<../../crates/engine/src/routines.rs>), `Households::form` recebe o mapa emprestado do jogo ou a visão de um mapa gerado. `Horizon` declara o estoque em porções individuais e o intervalo de avaliação em segundos inteiros. Em toda a versão 1, a necessidade inicial é de uma porção por pessoa nesse intervalo. A [ocupação](<native-occupation.md>) verifica moradia, acesso de ida e volta e oferta de alimento. A distribuição inicial é única. Estender a janela não repõe alimento.

O diagnóstico distingue a falta de camas da falta de porções. A população inteira precisa caber nos prédios acessíveis. Com 100 vagas acessíveis e 60 porções para 100 pessoas, a receita de crise admite a ocupação com déficit de 40. Com 99 vagas, falta uma cama e a GPU deixa a tabela de ocupação vazia. O cenário conserva a população solicitada e todas as colunas originais.

`Routine::start` inicia uma continuação privada no começo da residência declarada. O [kernel](<../../kernels/src/society/routines.rs>) encontra a faixa da moradora na ocupação, liga o prédio ao lugar e confirma os vínculos. A residência liga a pessoa à moradia. A função de produtora de alimentos liga a trabalhadora a um empregador e ao posto de produção. `Relative` identifica um familiar. `Signatory` registra uma autorização explícita para uma conta, cuja movimentação cabe ao responsável pelo saldo. Cada relação tem período próprio. Morar junto, ser parente ou trabalhar ali não concede acesso à conta de outra pessoa.

A separação entre o lugar visitado e o motivo da visita acompanha a questão estudada nas [rotinas de Talk of the Town](<https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/routine.py#L26-L80>). A distinção entre mudar de casa e sair de um emprego aparece nos [eventos de Neighborly](<https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/events/defaults.py>). O motor mantém a atribuição exclusiva da [formação](<../../kernels/src/home/foundation.rs>) e os limites semiabertos dos [direitos de moradia](<../../kernels/src/home/housing.rs>).

## Ida, presença e retorno

O coordenador fornece um `Journey` por jornada, com identificação crescente, saída, janela de chegada, duração de um ciclo, insumos por porção, remuneração por segundo e necessidades em pontos-base. A praça serve para procurar trabalho ou companhia. A presença opcional de outra pessoa vem de uma permanência já confirmada pelo coordenador. A GPU calcula separadamente a ida e a volta da casa ao posto e à praça pelas [rotas dirigidas](<native-geography.md>). Em um mapa estático, o prazo de retorno calculado com partida em zero fornece a duração do trajeto de volta.

A versão 1 da decisão segue estes passos.

1. A oferta existe se o vínculo está ativo na saída. Para trabalhar, a chegada precisa cair na janela e o ciclo deve terminar até o fim do emprego. Todos os intervalos incluem o início e excluem o fim.
2. A referência para escolher a atividade é 5.000 pontos. Se o trabalho for possível, acrescentar a remuneração do ciclo, limitada a 3.000 pontos. O produto usa 64 bits. São pesos de ensaio.
3. Com fome igual ou superior à referência, a pessoa fica em casa. Com necessidade de companhia superior à referência, procura convivência. No empate de companhia, a praça vence se a primeira palavra de Philox for ímpar. A GPU usa a semente do corte e o endereço `[evento, pessoa, 4, 0]`, preservando a palavra no recibo. Nos demais casos, a pessoa trabalha se puder e procura emprego na praça se a oportunidade falhar.
4. O ciclo ocupa o tempo indicado na proposta, inclusive quando a finalidade muda. A GPU só confirma um encontro se os lugares coincidirem e os intervalos se sobrepuserem. Registra o primeiro segundo comum. O retorno precisa ocorrer dentro da residência vigente.
5. O [relógio](<native-timeline.md>) confirma o evento e avança até a volta. Apenas o trabalho concedido vai à [produção](<native-production.md>), com a revisão da oficina e o segundo de conclusão. A liquidação produz uma porção e publica juntos material, estoque, pagamento e contas. Uma recusa deixa o corte anterior intacto.

## Continuação e sigilo

`Routine::dismiss` encerra o vínculo entre viagens. O instante efetivo deve alcançar pelo menos o corte confirmado e ficar estritamente dentro do intervalo do emprego. O novo corte mantém a sequência de visitas, a posição do próximo sorteio, os estoques, as contas e a compra anterior, inclusive eventual dívida. Uma jornada proposta antes da demissão precisa passar novamente por `step` na continuação escolhida. Uma busca não contrata ninguém. Para comparar ramos, guarde o mesmo corte e passe a mesma jornada a ambos.

`Routine`, `Profile` e `Visit` pertencem ao coordenador de confiança. `Visit::arrival` prepara uma permanência para um evento próprio de chegada da [biografia](<native-biography.md>). A permanência omite salário, empregador, propósito e causa. Um encontro não gera aviso. A divulgação depende de recibo autorizado do canal de percepção. Esta versão não distribui notícias de demissão. Uma compra a crédito já confirmada fica disponível para o responsável pelo [comércio](<native-trade.md>). A rotina não decide uma quitação.

## Transporte e limites

O [adaptador](<../../crates/engine/src/routines/wire.rs>) usa o programa 4 de HCS1, uma linha por decisão. A CPU valida formatos, referências e ecos da resposta. O programa aceita três pedidos.

| Operação | Entrada em palavras de 32 bits | Saída em palavras de 32 bits |
| --- | --- | --- |
| 0 · Registro | 12 de cabeçalho, 3 por faixa de ocupação, 2 por prédio, 5 por vínculo adicional | 4 para pessoa, prédio, lugar e posto |
| 1 · Encerramento | 5 para operação, corte, intervalo do emprego e fim solicitado | 1 para o fim confirmado |
| 2 · Jornada | 30 para corte, emprego, semente, evento, oferta, rotas, necessidades e presença local | 10 para evento, oferta, finalidade, sorteio, lugar, intervalo, retorno e encontro |

A continuação admite uma produtora, um posto serial, até oito vínculos adicionais, uma compra anterior e 64 viagens completas. O mapa admite 16 lugares, 16 prédios e 32 rotas. As duas alternativas precisam ter ida e volta. As datas da rotina e os custos de retorno devem caber em 32 bits. Eventos usam IDs de 1 até `u32::MAX - 1`. O valor máximo indica ausência de interlocutor e fica reservado nos lugares usados na biografia. O coordenador serializa o uso do posto e das contas. A página não resolve disputas entre várias trabalhadoras nem salva uma continuação em arquivo.

## Reprodução

Os [testes offline](<../../crates/engine/src/routines/tests.rs>) usam quadros estáticos. Execute `cargo test --frozen -p hermeneutic-core --lib routines::`.

O [consumidor físico](<../../crates/engine/examples/check_routines.rs>) usa a semente 91 para a rotina. Ana é a moradora 7, parente de 6 e 8. No dia 3 compra a crédito por 300 no balcão local, com uma porção própria separada da oferta inicial. A primeira jornada começa no dia 4. No dia 5, um segundo antes da próxima saída, uma continuação encerra o vínculo. A outra conserva a oferta. O ensaio exige o mesmo prefixo e o mesmo sorteio nos dois caminhos. Compara o caixa de 250 e 490 e a perda do encontro com 2 no segundo 367350.

O [plano de coleta](<../../scripts/metal/plans/routines.py>) prevê 50 despachos de histórico e 11 de sociedade por largura, uma linha em cada um. Para o [perfil Metal](<native-metal.md#execução-local>), use uma revisão técnica limpa e uma pasta nova fora da árvore sob supervisão. Execute `bash scripts/metal/qualify.sh routines DIRETORIO_NOVO SHA_BASE` e confira com `python3 -B scripts/metal/record.py routines DIRETORIO_NOVO`.

## Vínculo do estoque inicial

Testar a reapresentação das porções já entregues às casas e a troca do local de abastecimento. Na abertura de uma rotina, a oficina deve referenciar exatamente o local e o remanescente da ocupação inicial. Depois da abertura, cada continuação preserva a oficina confirmada pelo programa de produção.
