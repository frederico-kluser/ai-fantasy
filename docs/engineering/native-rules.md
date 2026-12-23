# Contratos de simulação da biblioteca nativa

A [migração](<native-migration.md>) liga cada operação às fontes históricas. Os nomes e números publicados estão no [catálogo de operações](<../../crates/schema/src/rule.rs>). O consumidor forma `Call::new(Rule::…, &campos)` e envia uma lista por `Gpu::evaluate`. Cada conjunto de campos representa a entrada inteira de um cálculo independente. Um resultado pode alimentar o próximo cálculo depois de confirmada a execução.

## Formato comum

- De 1 a 8.192 pedidos por lançamento. Um lote aceita operações diferentes do mesmo módulo. Um lote que misture módulos exige separação antes do envio. Larguras permitidas de 64, 128 e 256 threads.
- Uma linha de 512 palavras de 32 bits em ordem de bytes little-endian. Os campos de aplicação são inteiros sem sinal, com complemento de dois para campos assinados. `-1` em um campo opcional representa ausência e em uma coluna assinada representa o número negativo.
- Nas tabelas abaixo, `[a b]` indica quantidade de linhas seguida dos pares `a b`. Os demais grupos repetidos usam a mesma convenção. IDs de pessoas e os índices de linhas começam em zero. Um conjunto de até 32 IDs pode ser uma máscara, com o bit menos significativo representando o ID zero. Os IDs nos grupos maiores podem ser remapeados por uma tabela de identidade estável do recorte.
- O transporte reserva 16 palavras de proteção de cada lado. A entrada contém o número da operação, a quantidade de campos e até 254 campos. A GPU publica a marca de conclusão, o índice e a largura, o código da decisão, o comprimento do resultado e até 220 valores. A linha de uma operação recusada contém o motivo e zero valores. Truncamento, corrupção do transporte ou recuo invalidam todo o lote.
- As [amostras de referência](<../../eval/native/history.txt>) usam `operação entrada => motivo saída`. O motivo zero indica sucesso. Os demais são códigos do tipo `Refusal`. Qualquer quantidade, referência ou versão inválida precisa levar a uma recusa explícita dentro dos limites da operação. Exceder um limite de formato exige outro recorte causal autorizado. Truncar uma lista de participantes pode mudar o resultado.
- A API é uma fronteira de confiança entre o programa que possui todos os dados e a GPU. O proprietário recebe inclusive o eco das entradas e o estado privado. Para expor informações a terceiros, oferecer somente os campos autorizados de uma projeção.

## História

[Implementação](<../../kernels/src/history/mod.rs>) e [vetores](<../../eval/native/history.txt>).

| Operação | Entrada | Resultado |
| --- | --- | --- |
| Calendar | Quantidade de versões de 1 a 12. Cada versão tem ID, dia absoluto inicial, ano, mês, dia da âncora e `[duração do mês]`. Segue a consulta. | A primeira versão vale inclusive antes do dia zero. Reformas mantêm a ordem das datas. Anos e segundos assinados. |
| Draw | `chaveBaixa chaveAlta domínio propósito causa entidade segundo posição tentativas limite [peso]`. Limite zero ativa os pesos. | Seleção, palavra bruta, tentativa, massa, teto em duas palavras, próxima posição opcional e quatro palavras do endereço. |
| Counter | Duas palavras da chave e quatro do contador. | Quatro palavras do Philox4x32 após dez rodadas. |
| Registry | `próximoFato [tipo fato nascimento família ordinal]`. Tipos 0 fato, 1 residente, 2 lar, 3 lugar. | Próximos IDs das quatro classes e alocações na ordem pedida. Repetição compatível conserva o ID. |
| Agenda | `agora limitePorSegundo ondaMáxima filhosMáximos [causa ação fato revisão segundo fase]`. Ações 0 criar, 1 remarcar, 2 cancelar. Causa ausente para raízes. Até 30 ações. | Contagens processadas, pendentes e canceladas. Decisão por ação, em seguida `fato revisão segundo onda fase causa` para processadas e pendentes. Canceladas contêm fato e revisão. |
| Advance | `agora alvo pausa [id nível resto taxa escala mínimo máximo] [id limiar direção]`. Nível, taxa e limites assinados. Subida 0, descida 1. | Segundo de parada, motivo 0 alvo, 1 limiar, 2 pausa, próximo despertar, triplas de ID, nível e resto, e tabela dos limiares atravessados. |
| LedgerOfDraws | `[segundo entidade causa posição domínio propósito chaveId pedidoId]`. Os últimos dois IDs referem-se a valores internados sem colisões no recorte. | Índices das primeiras reivindicações em ordem canônica. Conflito de conteúdo recusa o conjunto. |
| Branch | Campanhas esquerda e direita, corte, domínio, duas palavras da chave, indicador de choque pareado, duas da chave de choque, duas tabelas `[manifesto raiz]`. | Prefixo comum, primeira diferença opcional, manifesto e raiz no corte e chave aplicável. |
| Reconstruct | Par e óbito documentados ou ausentes, orçamento, viajante, exigência de presença, três pesos de união e dois de óbito. | Para a década de Vale e Porto, 0 candidato com massa, titular, censos e seis pesos, 1 impossível com massa zero, 2 inconclusivo. |
| Join | Seis titulares, inicial e final de três janelas. | 1 e duas pontas se a cadeia fecha nas duas ordens, 0 se recusada. |
| Bridge | Variante 0 rumor, 1 retratação, 2 uniforme. Total de dias de cuidado, mínimo de trabalho até o dia 20, exigir cuidado no dia 16 e usar pesos. | Massa inteira ou número de padrões em duas palavras, após concordância entre propagação e soma reversa. |
| Reflection | Dias de 1 a 3.650, sucessos exigidos e modo 0 semente histórica, 1 zero, 2 extremo superior. | Total, resto, decisões forçadas e última decisão. |

Consultas civis de `Calendar` após as versões

| Consulta | Saída |
| --- | --- |
| `0 segundo` | Ano, mês, dia, segundo dentro do dia e versão. |
| `1 ano mês dia versãoOpcional` | Segundo e versão. |
| `2 nascimento ano` | Segundo, ano, mês, dia, indicador de supressão e versão. Vazio se não há aniversário. |
| `3 nascimento instante` | Idade já completada. |
| `4 assinatura ano mês dia` | Vencimento e versão vigente na assinatura. |

## Arquivo

[Implementação](<../../kernels/src/archive/mod.rs>) e [vetores](<../../eval/native/archive.txt>). O arquivo trabalha com recortes ordenados. Os fatos têm até 32 posições. Direitos de leitura e participantes são máscaras locais.

| Operação | Entrada | Resultado |
| --- | --- | --- |
| Project | Observador, segundo de leitura e três tabelas de fatos, campos e recebimentos. Observador ausente designa o arquivista. | Contagens, fatos e notícias visíveis em espaços de nomes independentes. |
| Publish | `campanha raizInicial [pedido revisãoEsperada campanha raizAnterior revisão raiz blocoPedido blocoPresente]`. Um identificador de bloco identifica a sequência conferida pelo proprietário. | Revisão e raiz finais, depois revisão, raiz e indicador de reaproveitamento para cada pedido. Publicação concorrente obsoleta falha. |
| Record | `estadoInicial instanteInicial orçamento corte [posição instante antes depois pausado]`. Cada estado é uma referência a bytes imutáveis conferidos pelo proprietário. | Posição, instante, estado e pausa no corte e os três últimos campos no fim da cadeia. Valida toda a cadeia antes de publicar o prefixo. |
| Digest | 0 para iniciar ou 1 seguido de duas palavras do estado anterior. Depois `[byte]` da representação canônica. | FNV-1a 64 histórico em duas palavras. É um diagnóstico de repetição, sem autenticação. |

O vocabulário de tipos, atributos, origem e perspectivas segue a [ordem histórica](<../../packages/engine/src/village/archive-types.ts>). A versão e o ID de uma pessoa são campos diferentes.

- Fato com `tipo instante consolidação autoridade participantes causas`.
- Campo com `fato atributo valor origem tipoDeSujeito sujeito causa visívelEm leitores arquivista`. Sujeito 0 significa o próprio fato, 1 outro fato. Outros tipos conservam o ID do sujeito.
- Recebimento com `fonte perspectiva percebidoEm destinatário recebidoEm versão origem`. Perspectiva 4 indica cópia de uma notícia anterior e herda a percepção da primeira testemunha.
- Fato visível com `apelido tipo instante autoridade participantes geração causasVisíveis` e tabela de campos. Cada campo contém atributo, valor, origem, tipo, sujeito, causa e instante de visibilidade. Os apelidos começam em 1. Somente fatos visíveis podem receber apelido.
- Notícia com `apelido fatoVisível testemunha perspectiva percebidoEm destinatário recebidoEm versão origem notíciaAnterior profundidade` e tabela de campos. Uma cópia não amplia os direitos de origem. O recorte não inclui diagnósticos internos.

## Liquidação

[Módulo](<../../kernels/src/settlement/mod.rs>) e [vetores históricos](<../../eval/native/settlement.txt>). A execução fecha um instante por livro. A ordem do lote é livre entre livros independentes.

### Settle

A entrada tem `último agora chaveBaixa chaveAlta próximoEfeito próximaReserva [saldo] [capacidade] [reserva] [anterior] [pedido] [linha]`. Até 32 contas e recursos, 26 reservas ativas e 22 pedidos, sujeitos ao tamanho da linha.

- Reserva com `id recurso titular quantidade início fim operação`. O fim é exclusivo.
- Recibo anterior com `operação hashBaixo hashAlto bloqueador primeiroEfeito quantidade`. As referências ausentes usam `-1`.
- Pedido com sete campos. Choque `0 operação conta delta 0 0 causa`, contrato `1 operação devedor credor valor 0 causa` ou intenção `2 operação direito urgência prazo espera causa`. Delta assinado, causa e prazo opcionais.
- Linha de intenção com `pedido 0 origem destino valor 0 0` ou `pedido 1 recurso titular quantidade início fim`. Pedido identifica a posição da intenção. Todas as linhas da intenção precisam caber juntas.

Saída com `próximoEfeito próximaReserva [saldo] [reserva] [recibo] [sorteio]`. Um recibo tem `operação decisão bloqueador primeiroEfeito quantidade hashBaixo hashAlto`. Decisões de 0 a 11 significam aplicação, falta de direito, prazo, transferência a si mesmo, intervalo, recurso desconhecido, vaga, saldo, atraso, conflito de ID, repetição e excesso numérico. Cada sorteio registra entidade, posição, índice escolhido, palavra bruta e tentativa aceita.

### Ledger

Uma quantia `Q` ocupa duas palavras, baixa antes da alta. Os saldos respeitam o limite histórico de inteiros exatos de 53 bits. O relatório acumula os totais em 64 bits. A entrada tem `agora origem [diasDoMês] contas [tipoDeRecurso] estado [recibo] [ordem]`. A origem é o ordinal assinado do dia zero da versão do calendário vigente ao contratar. Tipo 0 moeda, 1 bem. Até 64 pares de conta e recurso, 16 recursos e 24 linhas por tabela de reservas, dívidas e ordens.

- Estado com `último próximaEntrada próximaReserva`, uma quantia por conta e recurso em ordem de conta, depois `[reserva] [obrigação]`.
- Reserva com `id conta recurso Q operação protegida`. Obrigação com `devedor credor recurso principalQ saldoQ abertura fato vencimento protegida`. Uma reserva ou dívida protegida exige a via do contrato de crédito.
- Recibo com `operação hashBaixo hashAlto conflito entrada obrigação reserva`. Os índices ausentes valem `-1`. O valor zero indica aplicação. Os conflitos começam em um e seguem o [catálogo histórico](<../../packages/engine/src/village/ledger-types.ts>).
- Ordem com `operação tipo origem destino recurso Q fato ano mês dia`. Preencher os campos sem uso com zero. Tipos de 0 a 6 para produção, perda, transferência, reserva, liberação, empréstimo e pagamento. A origem na liberação é a reserva e no pagamento é a obrigação. A data e o fato pertencem ao empréstimo.

A saída contém o estado atualizado, a tabela de recibos com um indicador de repetição antes de cada recibo e uma tripla de quantias por recurso com saldo, reserva e obrigações abertas. Cada lançamento aplicado referencia a ordem de origem. O fechamento verifica a conservação por recurso depois de somar a produção e descontar as perdas.

## Crédito

[Contrato](<../../kernels/src/credit/mod.rs>) e [vetores](<../../eval/native/credit.txt>). `Credit` recebe a oferta pronunciada, os titulares e suas permissões, a política do credor, as parcelas, a informação que chegou e o diário de ações. O recorte identifica uma oferta financeira de moeda válida com fato livre e o risco da tarefa já calculado na data da oferta. A posição inicial reserva o índice zero para uma eventual garantia. Cada recorte admite até 16 parcelas, 22 ações, 30 causas de notícia e 32 atrasos registrados, sujeitos ao limite comum de palavras.

1. `instante horizonte fato reunião moeda principal dias autor alvo ato direto`. Ato 0 pedido do devedor, 1 oferta do credor. A fala deve ter um só destinatário direto.
2. Duas partes, credor antes do devedor. Cada uma tem `pessoa conta tipo titular membro mandato acessoLocal saldo reserva`. Tipo 0 individual, 1 familiar.
3. `política limite exposição perda penalidade bem quantidade reservar liberar estoqueLivre`. Política 0 caixa, 1 fixa, 2 conhecida. Garantia ausente usa bem ausente e quantidade zero. Os IDs de reserva e liberação são exclusivos. A exposição soma os contratos já ativos entre os dois titulares na mesma moeda.
4. `[parcela vencimento principal encargo] [causa chegada leitor devedor sinal tipo direta marca] [operaçãoUsada] [ação]`. Notícias nascem da projeção com quatro campos de história direta e marca 806. Tipo 0 pagamento, 1 ocorrência, 2 fala. Sinais de 1 a 5 para quitação, atraso, perda do credor, perda do devedor e rumor. A GPU filtra por tempo, origem, leitor e devedor, unifica cada causa e rejeita contradição.
5. Ação com `operação instante autor tipo alvo valor revisão seloBaixo seloAlto`. Tipos de 0 a 8 para concordar, desembolsar, lançar encargo, cobrar, pagar, estimar, propor extensão, efetivar emenda e propor perdão. O alvo é a parcela ou a proposta ao concordar ou efetivar. Uma concordância inicial usa alvo ausente. O valor da extensão é a nova data. O selo reproduz a serialização histórica dos termos e, para emendas, inclui a proposta e a versão anterior da parcela.

A saída contém `seloBaixo seloAlto limiteEfetivo permitido situação garantia estimativa posição [causa chegada sinal] [parcela] [atraso] [ação]`. Situações de 0 a 4 para proposta, autorizada, aberta, vencida e quitada. A posição tem os dois caixas, direito, dívida e os dois patrimônios líquidos, com o último assinado. Os campos individuais deste recorte ocupam uma palavra. Uma soma que excede o formato recusa a chamada.

- Parcela com `id vencimento valor encargo revisão lançado encargoRestante pago perdoado saldo`.
- Atraso com `parcela revisão vencimento saldo`. A mudança do prazo mantém o registro anterior.
- Ação com `operação recusada posiçãoPosterior`. A posição inicial e as posições sucessivas permitem recuperar o antes e o depois de cada ação. A estimativa pertence ao credor. Somente um perdão aprovado pelas duas partes reduz o valor nominal sem pagamento.
