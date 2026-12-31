# Contratos de simulação da biblioteca nativa

A [migração](<native-migration.md>) liga cada operação às fontes históricas. Os nomes e números publicados estão no [catálogo de operações](<../../crates/schema/src/rule.rs>). O consumidor forma `Call::new(Rule::…, &campos)` e envia uma lista por `Gpu::evaluate`. Cada conjunto de campos representa a entrada inteira de um cálculo independente. Um resultado pode alimentar o próximo cálculo depois de confirmada a execução.

O consumidor pode enumerar os modos com `Mode::ALL` e as operações com `Rule::ALL`, na ordem dos códigos públicos. O [teste de compatibilidade](<../../crates/schema/tests/registry.rs>) compara os códigos, símbolos e vínculos entre operações e modos com um registro independente. Códigos reservados ficam fora das listas.

## Formato comum

- De 1 a 8.192 pedidos por lançamento. O orçamento cooperativo aceita até 128 famílias. Os módulos `Customs` e `Journey` admitem até 2.048 pedidos. O limite de `Milling` é de 512 pedidos. Um lote aceita operações diferentes do mesmo módulo. Um lote que misture módulos exige separação antes do envio. Larguras permitidas de 64, 128 e 256 threads.
- Uma linha comum de 512 palavras de 32 bits em ordem de bytes little-endian. Os campos de aplicação são inteiros sem sinal, com complemento de dois para campos assinados. `-1` em um campo opcional representa ausência e em uma coluna assinada representa o número negativo.
- Nas tabelas abaixo, `[a b]` indica quantidade de linhas seguida dos pares `a b`. Os demais grupos repetidos usam a mesma convenção. IDs de pessoas e os índices de linhas começam em zero. Um conjunto de até 32 IDs pode ser uma máscara, com o bit menos significativo representando o ID zero. Os IDs nos grupos maiores podem ser remapeados por uma tabela de identidade estável do recorte.
- O transporte reserva 16 palavras de proteção de cada lado. Na linha comum a entrada contém o número da operação, a quantidade de campos e até 254 campos. A GPU publica a marca de conclusão, o índice e a largura, o código da decisão, o comprimento do resultado e até 220 valores. A linha de uma operação recusada contém o motivo e zero valores. Truncamento, corrupção do transporte ou recuo invalidam todo o lote.
- Nas linhas de 2.048 palavras, `Milling`, `Customs` e `Journey` recebem até 1.022 campos e devolvem até 988 valores. Consulte os limites de cada [formato de registro](<../../crates/schema/src/batch.rs>) com `Mode::inputs`, `Mode::values` e `Mode::limit`. A biblioteca reserva apenas o espaço usado por cada pedido e preenche a linha ao montar o lote.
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
| Agenda | `agora limitePorSegundo ondaMáxima filhosMáximos [causa revisãoDaCausa ação fato revisão segundo fase]`. Ações 0 criar, 1 remarcar, 2 cancelar. Raízes têm causa ausente e revisão da causa zero. Até 30 ações. | Contagens processadas, pendentes e canceladas. [Decisão por ação](#agenda), em seguida `fato revisão segundo onda fase causa` para processadas e pendentes. Canceladas contêm fato e revisão. |
| Advance | `agora alvo pausa [id nível resto taxa escala mínimo máximo] [id limiar direção]`. Nível, taxa e limites assinados. Subida 0, descida 1. | Segundo de parada, motivo 0 alvo, 1 limiar, 2 pausa, próximo despertar, triplas de ID, nível e resto, e tabela dos limiares atravessados. Ver o [resto no teto](#advance). |
| LedgerOfDraws | `[segundo entidade causa posição domínio propósito chaveId pedidoId]`. Os últimos dois IDs referem-se a valores internados sem colisões no recorte. | Índices das primeiras reivindicações em ordem canônica. Conflito de conteúdo recusa o conjunto. |
| Branch | Campanhas esquerda e direita, corte, domínio, duas palavras da chave, indicador de choque pareado, duas da chave de choque, duas tabelas `[manifesto raiz]`. | Prefixo comum, primeira diferença opcional, manifesto e raiz no corte e chave aplicável. |
| Reconstruct | Par e óbito documentados ou ausentes, orçamento, viajante, exigência de presença, três pesos de união e dois de óbito. | Para a década de Vale e Porto, 0 candidato com massa, titular, censos e seis pesos, 1 impossível com massa zero, 2 inconclusivo. |
| Join | Seis titulares, inicial e final de três janelas. | 1 e duas pontas se a cadeia fecha nas duas ordens, 0 se recusada. |
| Bridge | Variante 0 rumor, 1 retratação, 2 uniforme. Total de dias de cuidado, mínimo de trabalho até o dia 20, exigir cuidado no dia 16 e usar pesos. | Massa inteira ou número de padrões em duas palavras, após concordância entre propagação e soma reversa. |
| Reflection | Dias de 1 a 3.650, sucessos exigidos e modo 0 semente histórica, 1 zero, 2 extremo superior. | Total, resto, decisões forçadas e última decisão. |
| [Timeline](<native-timeline.md>) | Instante atual, destino, chave e cursor de 64 bits, seguidos da agenda de até 16 eventos. | Corte, cursor, próximo bloco e eventos ordenados com estado e sorteio. |
| [Geography](<native-geography.md>) | Semente e quantidade de locais ou origem, destino, instante e rotas. | Tabelas imutáveis do mapa ou chegada e caminho de menor duração. |
| [Resident](<native-resident.md>) | Pessoa, intervalo de atividade, traços, corpo, curvas e percepções recebidas. | Necessidades, dez emoções, pressão, pista de tensão e lembranças privadas. |

Consultas civis de `Calendar` após as versões

| Consulta | Saída |
| --- | --- |
| `0 segundo` | Ano, mês, dia, segundo dentro do dia e versão. |
| `1 ano mês dia versãoOpcional` | Segundo e versão. |
| `2 nascimento ano` | Segundo, ano, mês, dia, indicador de supressão e versão. Vazio se não há aniversário. |
| `3 nascimento instante` | Idade já completada. |
| `4 assinatura ano mês dia` | Vencimento e versão vigente na assinatura. |

### Lifespan

Depois das versões do calendário, enviar `inícioQ fimQ certeza mínimoQ máximoQ posição`. Cada Q ocupa as duas palavras de um inteiro assinado de 64 bits, baixa primeiro. Certeza 0 exige extremos iguais. Certeza 1 usa o ponto médio inferior. Certeza 2 exige extremos zero e posição inicial entre 0 e 15. Nos dois primeiros casos, a posição de entrada fica ausente.

O retorno contém `certeza nascimentoQ idade posição fase dependência autonomia mobilidade trabalho cognição [tipo instanteQ anoOuPosição suprimida]`. Fases de 0 a 4 para bebê, criança, adolescente, adulto e idoso. O evento 0 marca aniversário e o 1, a mudança de posição. Uma data desconhecida permanece desconhecida, com idade ausente e lista vazia. Até 41 acontecimentos no intervalo, que deve cobrir menos de 65 anos civis de aniversários.

### Agenda

A tabela descreve um único segundo. As raízes montam a agenda antes dele. Cada filho informa o fato e a revisão que o causaram e só é avaliado quando essa revisão é processada. A decisão por ação é 0 não avaliada, 1 aplicada, 2 cancelamento de revisão vencida, 3 cancelamento aplicado ou 4 cancelamento repetido.

- Uma revisão processada continua na resposta. O próprio fato ou outra causa pode remarcá-lo. Ele ganha a revisão seguinte e, se o segundo for o mesmo, entra na onda seguinte. Criar de novo um fato já processado é recusado com o motivo 9.
- Uma raiz pode continuar um fato processado em outro segundo. Para isso, a criação informa a última revisão processada e a entrada recebe a seguinte. Num filho, a criação usa sempre revisão zero.
- A resposta traz só o fato da causa. A revisão dela está na ação que gerou a entrada.
- Uma raiz pode apontar para um segundo anterior a `agora` se outra raiz a cancelar ou remarcar. Se ela continuar pendente, o motivo é 10.

### Advance

Um contador pode começar no nível máximo com resto acima de zero, por exemplo quando uma regra fixa o nível e conserva o resto. Esse resto entra no cálculo do próximo limiar, também na consulta pausada. Fechar qualquer segundo satura o nível e zera o resto, mesmo que o alvo seja igual a `agora`.

### Conferir com o protótipo

O [verificador](<../../scripts/eval/native-rules.ts>) recalcula com o protótipo as linhas de `Agenda`, `Advance` e `Publish` e aponta as que diferem. Nas recusas de `Agenda` e `Advance` ele confere só a decisão, porque o protótipo usa outros códigos.

```bash
node scripts/eval/native-rules.ts verify eval/native/history.txt
node scripts/eval/native-rules.ts verify eval/native/archive.txt
```

## Arquivo

[Implementação](<../../kernels/src/archive/mod.rs>) e [vetores](<../../eval/native/archive.txt>). O arquivo trabalha com recortes ordenados. Os fatos têm até 32 posições. Direitos de leitura e participantes são máscaras locais.

| Operação | Entrada | Resultado |
| --- | --- | --- |
| Project | Observador, segundo de leitura e três tabelas de fatos, campos e recebimentos. Observador ausente designa o arquivista. | Contagens, fatos e notícias visíveis em espaços de nomes independentes. |
| Publish | `campanha raizInicial [pedido revisãoEsperada campanha raizAnterior revisão raiz blocoPedido blocoPresente]`. Um identificador de bloco identifica a sequência conferida pelo proprietário. | Revisão e raiz finais, depois revisão, raiz e indicador de reaproveitamento para cada pedido. Publicação concorrente obsoleta falha. |
| Record | `estadoInicial instanteInicial orçamento corte [posição instante antes depois pausado]`. Cada estado é uma referência a bytes imutáveis conferidos pelo proprietário. | Posição, instante, estado e pausa no corte e os três últimos campos no fim da cadeia. Valida toda a cadeia antes de publicar o prefixo. |
| Digest | 0 para iniciar ou 1 seguido de duas palavras do estado anterior. Depois `[byte]` da representação canônica. | FNV-1a 64 histórico em duas palavras. É um diagnóstico de repetição, sem autenticação. |

O vocabulário de tipos, atributos, origem e perspectivas segue a [ordem histórica](<../../packages/engine/src/village/archive-types.ts>). A versão e o ID de uma pessoa são campos diferentes.

- Uma publicação repetida é reconhecida pelo pedido, pela revisão esperada e pelo bloco pedido. O motor não lê os outros campos e devolve o recibo, mesmo que os blocos já não existam. O mesmo pedido com outra revisão ou outro bloco é recusado com o motivo 4.
- Num pedido novo, a campanha, a revisão e a raiz vêm antes do bloco. Quem publica atrasado recebe o motivo 4, mesmo que também falte um bloco. O motivo 3 indica só o bloco ausente.
- Uma linha comporta 31 pedidos em `Publish`, sempre a partir da revisão zero, e 49 registros em `Record`.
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
5. Ação com `operação instante autor tipo alvo valor revisão seloBaixo seloAlto`. Tipos de 0 a 8 para concordar, desembolsar, lançar encargo, cobrar, pagar, estimar, propor extensão, efetivar emenda e propor perdão. O alvo é a parcela ou a proposta ao concordar ou efetivar. Uma concordância inicial usa alvo ausente. O desembolso só é aceito no dia civil da oferta, porque a prova conta o prazo a partir dele. O valor da extensão é a nova data. O selo reproduz a serialização histórica dos termos e, para emendas, inclui a proposta e a versão anterior da parcela.

A saída contém `seloBaixo seloAlto limiteEfetivo permitido situação garantia estimativa posição [causa chegada sinal] [parcela] [atraso] [ação]`. Situações de 0 a 4 para proposta, autorizada, aberta, vencida e quitada. A posição tem os dois caixas, direito, dívida e os dois patrimônios líquidos, com o último assinado. Os campos individuais deste recorte ocupam uma palavra. Uma soma que excede o formato recusa a chamada.

- Parcela com `id vencimento valor encargo revisão lançado encargoRestante pago perdoado saldo`.
- Atraso com `parcela revisão vencimento saldo`. A mudança do prazo mantém o registro anterior.
- Ação com `operação recusada posiçãoPosterior`. A posição inicial e as posições sucessivas permitem recuperar o antes e o depois de cada ação. A estimativa pertence ao credor. Somente um perdão aprovado pelas duas partes reduz o valor nominal sem pagamento.

## Casas, presença e visitas

[Implementação](<../../kernels/src/home/mod.rs>) e [vetores](<../../eval/native/home.txt>). Recortes de até 32 pessoas e 32 locais. `Foundation` e `Housing` começam por `população [casaDoLar] [tipo capacidade permitidos] [pessoa lar] [local proprietário] [progenitor filho]`. Tipos 0 casa, 1 oficina, 2 praça. Locais e lares usam sua posição como ID. Entrada, propriedade, moradia, conhecimento e presença são relações distintas. As ligações de parentesco precisam estar ordenadas e livres de ciclos.

| Operação | Restante da entrada | Resultado |
| --- | --- | --- |
| Foundation | `[local oferta conhecedores] [pessoa local desde até] [pessoa novoLar] instante`. Até 32 ofertas ordenadas, tipos 0 abrigo, 1 refeição, 2 trabalho, 3 lazer e 4 encontro. As presenças iniciais incluem o segundo zero. | `[lar casa locaisPróprios presença entradas ofertasConhecidas] [presentes]`. A primeira tabela segue as pessoas e a segunda, os locais. Mudanças preservam identidade e laços de origem. |
| Housing | `[casa custo] [mudança] consulta`. Custos são opcionais, em ordem crescente de casa sem repetição. Uma casa sem custo declarado vale zero na consulta. Aplica mudanças com referências a direitos já emitidos. As datas de vigência podem ser futuras. | `[tipo local titular início prazo fatoFinal fim motivo] direitosAtivos [dono ocupantes vagas custo] [casa alternativas] [fato pessoa dataConhecida]`. A posição na primeira tabela é o ID do direito, até 32. O direito mantém a causa do fim mesmo depois da transferência. |
| Visits | Começa diretamente por `população [capacidade permitidos] [pessoa local desde até] [evento pessoa local início fim atividade] [evento pessoa origem destino saída chegada] [evento local início fim atenção] instante participantes inícioConsulta fimConsulta`. | `[local viagem reunião] [local início fim] [evento início fim quantidade destinatários]`. Mostra a posição ou trânsito de cada pessoa, encontros possíveis para o conjunto pedido e projeções para gravar cópias das reuniões confirmadas. |

Mudança com `fato tipo instante local ator alvo escopo prazo conjunto`. Os tipos 0 e 1 concedem uso e posse. Escopos 1 moradia, 2 trabalho, 3 custódia. Conjunto é a máscara de causas permitidas na ordem transferência, fim de contrato, saída, despejo e vencimento. Tipo 2 vende o título e o conjunto identifica direitos a encerrar. Tipo 3 muda o ator e seus dependentes, indicados no conjunto. Tipos 4 e 5 encerram a ocupação por saída ou despejo. Tipos 6 e 7 registram que o ator aprendeu da transição ou do direito identificado pelo alvo. O campo alvo nas operações de saída ou mudança é o próprio ator. Os tipos de direito na saída são 0 título, 1 uso, 2 posse e 3 ocupação.

Visitas usam intervalos com fim exclusivo. A atividade distingue trabalho, visita, repouso e lazer nessa ordem. A presença inicial e as estadias têm lotação comum. Estadas contíguas podem cobrir uma reunião. Cada deslocamento exige presença até a saída e uma estadia no destino a partir da chegada. A atenção limita as cópias de memória. Presença física sozinha não concede uma cópia.

## Contatos, rotinas e filas

[Módulo](<../../kernels/src/daily/mod.rs>) e [vetores](<../../eval/native/daily.txt>).

### Contacts

Entrada `população instante pessoa chaveBaixa chaveAlta causa ocupada [pessoa local] [pessoa contato desde vínculoReal] [pessoa fonte recebido] [pessoa contato desde evento revisão revisãoAtual cancelado vencimento]`. Fornecer as presenças no instante, os vínculos conhecidos junto às evidências de filiação, as fontes ainda identificáveis na memória e as atribuições vinculadas à revisão efetiva da agenda. O cálculo unifica contatos sem contar duas vezes as mesmas pessoas. Os eventos remotos vencidos sobrevivem à ausência de encontro.

Saída `próximoVencimento contato decisão palavra tentativa [pessoa sinais] [pessoa evento]`. Decisão 0 esperar, 1 aproximar-se, 2 lembrar. A primeira opção é esperar. Os sinais agrupam presença no bit 0, família no bit 1, notícias a partir do bit 2, recusa no bit 16 por ocupação ou 17 por ausência e peso no byte superior. Até 104 contatos dentro da capacidade de uma linha.

### Routine

1. Entrada `dia pessoa conta lar fadiga fome intervaloDeLazer abertura [tipo titular saldo reservado] [capacidade permitidos ofertasConhecidas]`. Até 32 contas, tipo 0 pessoal, 1 do lar. O recorte usa uma moeda. Os bits das ofertas indicam trabalho, repouso, refeição e lazer na ordem de 0 a 3.
2. Seguem `[evento pessoa local início fim atividade] [operaçãoUsada] [aceite] [pendência] [oferta]`. Atividades do calendário anterior de 0 a 6 para trabalho, visita, repouso, lazer, presença inicial, deslocamento e reunião. Na reunião o campo pessoa é a máscara de atenção.
3. Aceite e pendência usam `evento operação origem destino quantia`. O aceite vem do diário anterior. A pendência também precisa de comprovação na agenda.
4. Até 18 ofertas com `evento tipo local início fim preferência operação contraparte valor pagamento companhia aceitou reunião`. Usar ausência para operação, companhia ou reunião inexistentes. Sem contraprestação, o valor é zero e o instante de pagamento é o fim.
5. Resultado com segundos anteriores, em trânsito, de trabalho, repouso, alimentação, lazer e livres. Seguem caixa inicial, remuneração acumulada, receitas, despesas, caixa final, tabela de pendências e tabela de decisões. Cada decisão contém início, escolhida, segunda opção e `[evento motivo]` de recusas. Cada opção tem evento, pontuação assinada, valor líquido assinado, duração e pagamento. Evento `-1` é espera e `-2` indica inexistência de segunda opção. Motivos de 1 a 14 representam passado, entrada negada, agenda ocupada, falta de vaga, convite recusado, companhia ausente, atenção ocupada, saldo insuficiente, saldo reservado, conta inexistente, mesma conta, evento reutilizado, falta de local comum e excesso numérico.

### Queue

Entrada `chaveBaixa chaveAlta recurso [início fim] [intervalo titular operação urgência prazo indicadores]`. Até 40 pedidos. Os quatro bits indicam conhecimento, permissão, consentimento e uso. Para cada intervalo, a saída traz `titular usou [titular motivo] [âncora posição escolha palavra tentativa]`. Motivos de 1 a 6 indicam desconhecimento, falta de direito, recusa, renovação sem uso, prazo perdido e indisponibilidade. A espera acumulada só beneficia um concorrente que perdeu por indisponibilidade no intervalo contíguo.

### Leisure

A operação [Leisure](<../../kernels/src/daily/leisure.rs>) reutiliza a abertura de `Routine` até as pendências inclusive. O intervalo de repetição da rotina fica em zero. O prazer usa a história da própria atividade. Após as pendências enviar os campos abaixo.

1. `início fim orçamento tédio solidão déficitBásico donoDosValores dataDosValores [pessoa confiança apego raiva] seloBaixo seloAlto`. Na primeira consulta, com histórico vazio, o selo pode ser o par de palavras ausentes.
2. `[atividade início fim prática] [atividade operação contraparte preço] registro`. Uma atividade contém `evento local tipo assunto variação aceitou reunião`. Tipos 0 caminhada, 1 passatempo e 2 visita. O assunto é o tema do passatempo ou o convidado. Caminhadas usam assunto zero e não cobram ingresso. O registro vale zero para a consulta. Para confirmar uma prática, usar `1 pessoa evento instante segundos`.
3. Retorno com `escolha seloBaixo seloAlto [evento motivo] [evento interesse prazer vínculo habilidade preço benefício pontos]`. Motivos de `Routine` e 15 quando a despesa excede o orçamento. Seguem o uso do tempo, o caixa e as pendências de `Routine`. No fim há um indicador de registro. Se houve confirmação, seguem `evento interesseAnterior novoInteresse habilidadeAnterior novaHabilidade novoSeloBaixo novoSeloAlto`.
4. O selo FNV-1a do histórico ordenado inclui a pessoa, o intervalo, o local, a modalidade, o evento e a prática real. A visita requer aceite, encontro com atenção das duas pessoas e estadia da companhia. A falta de cobertura invalida a reabertura.

## Necessidades e saúde

O [módulo Vital](<../../kernels/src/vital/mod.rs>) fecha uma linha por pessoa com seus recursos e sua agenda privada. Os [vetores](<../../eval/native/vital.txt>) incluem a mesma rotina com passos fracionados. A abertura de `Activity` exige que os demais participantes e as reservas de recurso do recorte estejam confirmados.

1. `instante pessoa população aptosACuidar dependência trabalho primeiroFato saúde`. Dependência vale 0, 1 ou 2 conforme a pessoa precise de zero, 40 ou 80 minutos de base. Saúde 1 aplica as restrições e os compromissos da clínica.
2. Quatro pares `nível resto` na ordem fadiga, fome, sede e higiene. Quatro pares `saldo reservado` para caixa pessoal, comida, água e caixa de contraparte. Seguem `[dívida] [instante operação obrigação valor] [operaçãoUsada]`.
3. `[capacidade permitidos ofertas] [evento pessoas local início fim tipo]`. Ofertas conhecidas nos bits 0 a 3 para abrigo, trabalho, lazer e refeição. Tipos de intervalo 0 presença inicial, 1 estadia, 2 deslocamento, 3 atenção.
4. `[fato pessoa causa início fim] [fato eventoAjudante eventoDependente ajudante dependente local marcação aceitou início fim recebidoDesde recebidoAté]`. Causas 0 lesão, 1 doença, 2 incapacidade. O agendamento pode estar confirmado sem recebimento.
5. `[atividade fim local evento operação quantidade antecedência preferência alvo pausa]`. Atividades de 0 a 7 para esperar, repousar, trabalhar, divertir-se, comer, beber, lavar e continuar. Até 20 trechos concluídos. Pausa mantém os compromissos e não cria consumo adicional.

A saída contém o instante, os quatro pares de necessidades, quatro saldos, `[dívida] cobrançasRestantes atividadeAtual despertar urgências alarme conclusão restrição cobrança [atividade início fim evento urgências alarme conclusão restrição]`. A restrição vale 0 livre, 1 saúde, 2 cuidado. Seguem os minutos exigidos, reservados, recebidos e descobertos, os quatro indicadores de trabalho, sociabilidade, autonomia e ajuda, os segundos de repouso e trabalho, porções consumidas, bebidas, lavagens, observadores de sintomas, `[episódio] [fato reservado recebido motivo]`. Motivos de 0 a 5 para aceitação, recusa, ajudante indisponível, acesso, agenda e lotação.

## Família e nascimentos

[Módulo Family](<../../kernels/src/family/mod.rs>) e [referências](<../../eval/native/family.txt>). As duas operações usam versões de `Calendar` e `chaveBaixa chaveAlta início fim`. Até 32 residentes incluindo recém-nascidos. Datas de nascimento Q usam o formato de `Lifespan` e o mínimo de i64 para data desconhecida.

- `Kinship` recebe `consulta pessoa [nascimentoQ] [progenitor filho] [instante fato papel origem alvo]`. Papéis 0 adoção, 1 autoridade legal, 2 cuidado, 3 coabitação e 4 encerramento com o fato de abertura no campo origem. A coabitação é simétrica. A consulta não admite nascimentos futuros. A saída contém nove máscaras de progenitores, filhos, adotantes, adotados, responsáveis legais, filhos legais, cuidadores, dependentes e coabitantes. Seguem dois grupos `origem palavra tentativa sorteio valor` para novidade e ritmo. A ordem dos IDs não define a geração.
- `Births` recebe `primeiroFato falecidos [fatoUsado] [nascimentoQ posição lar filhos] [lotação últimoOrdinal titulares direitoDeUso] [cuidador dependente]`. O lar é a ocupação vigente. Os direitos são máscaras para cada destino e precisam cobrir a janela até o movimento. Filhos e cuidadores vêm dos livros já verificados. A presunção da chamada é que a agenda desses direitos não muda por uma causa exterior ao plano.
- Seguem `[instante fato pessoa progenitores cuidadores contexto modo] [instante fato pessoa destino dependentes] [instante fato pessoa]`. Até oito oportunidades, mudanças e perdas sujeitas ao espaço da linha. Contexto 0 estável, 1 sob pressão. Modo 0 natural, 1 nascimento dirigido, 2 ausência de nascimento dirigida. A etapa muda no dia 120 e o resultado ocorre no dia 240. A ordem no mesmo segundo é perda, mudança, resultado, mudança de etapa e abertura.
- O retorno traz `próximoFato falecidos [caso] [fato instante criança caso pessoa lar ordinal moradia progenitores] [dependente demanda cuidadores descoberta] [larAtual]`. Moradia 0 sem lar, 1 sem vaga, 2 assentada. Caso com `fato lar fase marco prazo término [limiar palavra tentativa sorteio]`. Fases 0 a 6 para inelegível, sem início, inicial, avançada, interrompida, encerrada sem nascimento e com nascimento. Para verificar uma retomada do plano, reenviar a abertura e o plano reservado com o novo fim.

## Mortalidade e população

[Módulo Cohort](<../../kernels/src/cohort/mod.rs>) e [vetores](<../../eval/native/cohort.txt>).

- `Threshold` recebe um quantil de 24 bits e devolve o limiar como duas palavras, baixa primeiro. `Thresholds` recebe o primeiro quantil e a quantidade entre 1 e 220. Devolve a sequência de limiares em unidades anuais.
- `Census` recebe `residentesIniciais próximoFato fim [fato instante pessoa tipo]`. Tipos de 0 a 7 para nascimento, morte, entrada, saída, viagem, retorno, visita e fim de visita. Devolve nascimentos, mortes, entradas e saídas e quatro grupos `final pico segundosPessoaQ diasPessoa resto` para residentes, presentes, viajantes e visitantes. O pico é medido após fechar cada segundo.
- `Mortality` começa por `população pessoa início fim posição chaveBaixa chaveAlta fato primeiroFato falecidos primeiraNotícia [fatoUsado] [instante posição] [fato pessoa causa início fim] [fato instante causa] [testemunha] [fonte destinatário chegada]`. Até 32 pessoas. Causas 0 a 5 para idade, doença, lesão, incapacidade, acidente e desastre. Uma retransmissão exige que a fonte tenha recebido a notícia antes desse instante.
- Seguem `[evento início fim tipo] [evento instante operação origem destino recurso valor] [operaçãoUsada] [titular] [moeda] [conta recurso saldo reserva] [pessoa início fim] [devedor credor saldo] [dependente]`. Tipos de agenda 0 trabalho, 1 visita, 2 cuidado, 3 oferta.
- Resultado com `palavra tentativa limiarQ restanteQ segundos [início fim posição quatroTaxas] término [evento situação segundos]`. Até 30 segmentos. Situações 0 completo, 1 interrompido, 2 cancelado, 3 previsto, 4 ativo. Término ausente ocupa uma palavra. Se houver óbito, esse campo traz `instante causa origem palavra tentativa [concorrente]`. Depois da agenda vem o espólio, apenas se houve óbito, com `[conta] [recurso saldo reserva livre] [direito] [obrigação] [pagamento] [dependente]`. O final da linha sempre traz `[destinatário chegada cópiaAnterior]`.

## Memória e crença

[Módulo Mind](<../../kernels/src/mind/mod.rs>) e [referências](<../../eval/native/mind.txt>). Cada linha de notícia tem `recebimento pessoa marcas importância versão`. As notícias são a projeção autorizada do arquivo. Um relato aponta para uma cópia anterior. Os bits das marcas seguem a tabela.

| Bits | Informação |
| --- | --- |
| 0 a 5 | Índice da cópia anterior mais um. Zero para a percepção original. |
| 6 a 7 | Perspectiva direta, vista, fragmento ou contada. |
| 8 e 9 | Ocorrência de fala e identificação do interlocutor imediato. |
| 10 a 15 | Presença dos campos quantia, contagem, indicador, termo, valor e aviso de morte. |
| 16 a 18 | Só para `Claims`. Zero sem declaração, 1 observação, 2 relato, 3 retratação, 4 correção. |
| 19 a 20 | Pista de origem própria, desconhecida, interlocutor ou fonte citada. |
| 21 a 26 | Declaração alvo mais um, zero se ausente. |

- `Episodes` recebe `pessoa instante modo índice [notícia] [cópia atributo valor]`. Modo 0 consulta no corte, 1 recupera pelo apelido da cópia na recepção, 2 consulta interna pelo índice da cópia. A leitura devolve `[apelido recebimento perspectiva importância fidelidade interlocutor versão [atributo valor]]`. Os apelidos públicos começam em um. Os detalhes e a versão se perdem abaixo de 3.000 pontos. O interlocutor se perde abaixo de 5.000. Quem recebe um relato parte da fidelidade que a fonte tinha na transmissão.
- `Claims` recebe `pessoa instante proposição [notícia proposição confiança]`. O alvo da retratação ou correção pertence à mesma pessoa e ao mesmo assunto. Uma observação própria prevalece sobre os relatos. Uma fonte identificada só tem um voto. Cópias anônimas de uma versão com fonte conhecida não reforçam o suporte. A saída começa com `[instanteDeRevisão]` e termina com o julgamento descrito a seguir.
- `Evidence` recebe sinais já elegíveis em ordem de entrega, com `[versão origem interlocutor observou instante fidelidade confiança]`. Julgamento com `versãoAceita motivo [versão suporte [canal origem interlocutor instante força]]`. Motivos 0 a 5 para decisão clara, empate, ausência de evidência, suporte fraco, margem estreita e mais de 16 contribuições independentes. O canal 0 é observação, o canal 1 é relato. Até 36 notícias com declaração ou sinais avulsos, dentro da capacidade da linha.

## Emoções, formação e reflexão

[Módulo Disposition](<../../kernels/src/disposition/mod.rs>) e [vetores](<../../eval/native/disposition.txt>). Os dados sobre experiências e apoio pessoal são projeções privadas das operações anteriores. Preservar a associação de cada linha com a sua fonte ao formar um pedido.

### Emotions e Justice

- `Emotions` recebe o instante inicial e dez bases na ordem alegria, tristeza, medo, raiva, repulsa, surpresa, vergonha, culpa, ciúme e tédio. Segue `[instante atividade [apelido sinal importância fidelidade deslocamento pessoa recebimento háDetalhes]]`. Atividades de 0 a 6 como em `Activity`. Recebimento ausente representa uma cópia recebida naquele instante. Os sinais seguem a [ordem do catálogo](<../../packages/engine/src/village/emotion-profile.ts>). Cada instante admite um lote com apelidos distintos. Até 32 impactos ao todo.
- Retorno `instante últimoLote`, onze grupos `nível base alteração idade causas leitura` para as dez emoções e a pressão e por fim `sobrecarga tensão`. A máscara de causas identifica as linhas de impacto na entrada. A idade acumula segundos ponderados pela atividade, sem arredondar um nível intermediário em cada leitura. Tensão 0 ausente, 1 perceptível e 2 marcada.
- `Justice` recebe `déficit resto segundos` e devolve déficit e resto em segundos depois dos dias completos. Um déficit inferior a dez deixa de diminuir por arredondamento.

### Formation

Uma chamada por pessoa e traço, até 61 exercícios. A entrada usa `pessoa população início fim novidade ritmo [instante número estímulo evidência]`. Novidade e ritmo vêm de `Kinship`, idade de `Lifespan` e a experiência de `Episodes`. A numeração do exercício vem do campo de contagem visível.

- Estímulo com importância nos 14 bits baixos, fidelidade nos 14 seguintes, canal em dois bits e sinal nos dois finais. Canais 0 lição, 1 hábito, 2 exemplo e 3 experiência. Sinais representam -10.000, -5.000, 5.000 e 10.000 nessa ordem.
- Evidência com idade em oito bits, valor 255 se desconhecida. Bit 8 para cuidador, perspectiva nos bits 9 e 10, interlocutor mais um nos bits 11 a 16 e apelido a partir do bit 17.
- Retorno `fixo tendência efetivo pendência [instante antes depois tendência janela] [taxa tendência]`. Pendência zero ou um seguido de janela. Janela com `primeiro último quantidade dias desde até`. O fechamento exige 30 amostras qualificadas em pelo menos dois dias e duração de um dia inteiro. Um novo dia pode desfazer a tendência sem remover uma mudança já consolidada.

### Reflect

Entrada `início alvo pessoa chaveBaixa chaveAlta estilo nívelDePressão idadeDePressão [assunto motivo saliência pendente] [instante mudança assunto] [assunto instante hipótese] [revisão versão canal origem] [ocupadoDesde até] [despertar atividade]`. Até oito assuntos, 24 revisões, 16 fontes por revisão e 256 avanços internos. Estilo 0 amortecido, 1 ruminante. Motivos arrependimento, rumor e preocupação. Mudanças 0 atualizar, 1 resolver e 2 escolher. Cada revisão identifica a leitura privada efetiva de `Claims`. Um conjunto vazio registra a perda das evidências. As atividades de reflexão usam a ordem espera, trabalho, repouso, lazer, refeição, bebida, higiene e inatividade. Inatividade é o resultado de encerrar a atividade anterior.

A saída contém `instante segundosUsados próximoEvento pressão mudançasRestantes [assunto] [episódio] ativo`. Assunto com `id pendente sustentado disponível baseQ hipótese repetições restante taxa palavra tentativa vencido`. Vencido vale zero ou um seguido de gatilho, instante e atividade. Ativo vale zero ou um seguido de episódio. Episódio com `assunto gatilho atividade vencimento início fim fontes hipótese mudou palavra tentativa baseQ`. A base FNV-1a usa versões, canais e origens ordenados. O gatilho espontâneo vale zero e a escolha vale um. A admissão exige um minuto livre, intervalo de dez minutos e no máximo dois inícios no dia.

## Valores e metas materiais

[Módulo Appraisal](<../../kernels/src/appraisal/mod.rs>) e [vetores](<../../eval/native/appraisal.txt>).

### Values

Entrada `início limite corte [instante empatia] [instante apelido eixo tipo alvo causa] [recebimento apelido sujeito referência contagem termo indicador éPreço estímulo]`. Os tipos são casa, ideal, objeto e pessoa. Os eixos são preço, utilidade, apego, dever, identidade, confiança e raiva. Sujeitos 0 pessoa, 1 local e 2 evento da própria cópia. Para objetos e ideais, termo é o alvo e o indicador vale 1 ou 2 respectivamente. Uma declaração só muda o eixo se corresponder à evidência recebida.

A saída agrupa por alvo em ordem de tipo e ID. Cada grupo contém tipo, alvo, os sete valores e `[apelido antes estímulo empatia depois]`. O preço pode estar ausente. Dever pessoal usa a última empatia duradoura à época. Apego, dever e identidade percorrem um quarto da distância ao objetivo a cada experiência.

### Benefits

Entrada `início fim disponível déficitBásico piso curva custo promessa quebrada penalidade [beneficiário dimensão causa antes depois peso]`. Curva 0 linear, 1 quadrática. As dimensões usam a ordem alfabética das chaves inglesas do [catálogo](<../../packages/engine/src/village/value-schema.ts>), começando por autonomia e terminando por água. A saída traz `duplicatas custo promessa penalidadeAplicada totalQ [beneficiário dimensão antes depois peso bruto retenção pontos [causa]]`. Total é assinado. Agregar os alívios precede a aplicação da curva. Penalidades são aplicadas uma vez. O agrupamento requer todas as causas da mesma alternativa. A linha comporta até 40 causas e está sujeita à capacidade de saída.

### Material

Abertura `corte pessoa moeda saldo reserva caixaFinal [início fim] [tipo alvo identidade apego utilidade origens identidadeOrigens apegoOrigens] [instante apelido marca sujeito referência quantia valor contagem termo características direta]`. As janelas representam os intervalos ocupados. Cada máscara de origem usa o apelido menos um como índice do bit. Saldo e reserva vêm do livro, caixa final de `Routine` e valores de `Values`. Enviar as evidências pessoais até o corte diário, sem reutilizar apelidos. A linha admite até 22 evidências e 32 apelidos.

- Marcas de 610 a 612 declaram aluguel, compartilhamento e compra. A 613 registra ausência de casa. As marcas de 620 a 622 descrevem a casa desejada. Quantia, valor, contagem e termo representam estabilidade, privacidade, prestígio e autonomia nessas declarações.
- Marcas de 630 a 634 representam propostas de aluguel, compartilhamento, compra, saída e aquisição. Quantia, valor e contagem indicam preço, duração e moeda. Características guarda o apelido de outra evidência do mesmo instante ou zero. As marcas de 641 a 645 registram medo, comparação, posse de item, desistência e crédito.
- A saída tem os apelidos de moradia, comparação e medo, seis grupos `lacuna peso origens` para abrigo, privacidade, estabilidade, autonomia, prestígio e apego e em seguida `caixaLivre reserva crédito origemCrédito maiorJanela [meta]`.
- Meta com `apelido tipo alvo larOriginal características dinheiro segundos`, os seis efeitos e a utilidade, depois `estado motivo prioridade revisão fim data motivoFinal objeto`. Estado 0 aberta, 1 adiada, 2 satisfeita, 3 abandonada. Motivo 0 nenhum, 1 recursos, 2 tempo, 3 sem ganho. Objeto zero ou um seguido de lacuna, peso, apego e origens. O primeiro fato que encerra uma meta permanece como prova.

## Inferência e futuros possíveis

[Módulo Reason](<../../kernels/src/reason/mod.rs>) e [vetores](<../../eval/native/reason.txt>).

A formação traz `pessoa corte confiançaNosOutros`. O perfil usa `percepção inteligência autoconfiança limite`. Uma pista traz `versão canal origem relator recebimento força`, com canal 0 direto ou 1 relato. Uma estimativa traz `sujeito profundidade base versão confiança`. As bases são declaração, possível blefe, expectativa do ouvinte e fonte citada. Um caminho guarda até três identificadores mais um em grupos contíguos de dez bits, começando pelos menos significativos. Os demais campos ficam zerados.

- `Infer` recebe `pessoa corte proposição formação perfil versãoAceita motivo [pista] [id consulta] deslocamento`. Os dois bits superiores da consulta distinguem atribuir, perguntar e esperar. Os outros 30 contêm o caminho. A versão aceita e o motivo vêm da visão privada de `Claims`.
- Retorna profundidade máxima, custo, versão, motivo, frequências por versão e até oito respostas a partir do deslocamento. Cada resposta contém `id tipo parada incerta gasto [estimativa] [oculta versão]`. Custo com `limite gasto saldo`, três contadores de expansão e a quantidade descartada. Todas as consultas consomem o mesmo orçamento, inclusive as anteriores ao deslocamento.
- `Outlook` recebe `pessoa corte fim formação perfil importância tensão detalhar corteAnterior [proposição versãoAceita] [proposição pista] [origem id pontos segundos prazo] [origem id [passo]] [origem id passo proposição versão aceita probabilidade] índice`. Passo com `id segundos ganho proposição versão caminho perda`. A proposição zero indica passo incondicional. A última tabela reúne expectativas da revisão anterior.
- O retorno traz a referência e a melhor opção, ambas com origem, ID e valor, os limites de profundidade, largura e custo, o custo consumido, as paradas e valores esperados de cada opção, o percurso de avaliação e os erros frente às previsões anteriores. Para o índice selecionado seguem `[passo proposição versão inferida aceita probabilidade apoios total [estimativa]] [passo recusado probabilidade valor]`. Cada bifurcação conserva a massa restante. Um relato futuro fica fora do cálculo.

Nas decisões, origens 0 a 3 significam tarefa, material, lazer e espera. `Outlook` admite ainda corpo, dever, sobrevivência, necessidade e anterior. Nas demais operações a origem 4 indica necessidade. Uma pontuação opcional ausente usa o menor inteiro assinado de 32 bits. A ordem de parada é conclusão, sem pista, ambiguidade, profundidade, orçamento, ciclo, referência, inelegível, largura, tempo, risco e incerteza.

## Projetos e reservas de tempo

[Módulo Goal](<../../kernels/src/goal/mod.rs>) e [vetores](<../../eval/native/goal.txt>).

`Goals` recebe `pessoa população corte [falecido visívelDesde apelido] [projeto] [mudança] [janela]`. Até 16 projetos, 12 reservas e 40 transições, também sujeitos ao limite da linha. A máscara de projetos usa a posição na lista em ordem de abertura. Um aviso só começa a valer quando recebido e visível.

- Projeto com `id início causa motivo importância prazo atrasoPorHora assunto parceiro`. Motivos na ordem vocação, estudo, compromisso e cuidado. Mudança com `id instante causa transição relacionado`. Transições de início, suspensão, retomada, abandono, conclusão, substituição, luto e vencimento.
- Janela com `início fim despertar corteMaterial caixa crédito dinheiroLivre fadiga fome sede higiene [tipo início fim assunto] [origem id projetos segundos dinheiro prioridade motivo] [origem id]`. Os tipos de intervalo são atividade corporal, visita ou viagem, reflexão ativa e reflexão passada. As últimas linhas identificam reservas requeridas na janela.
- Retorno com `próximaRevisão adiamento tempoReservado pesoTotal [id prioridade adiamento resto estado revisão] [mudança] [origem id início fim dinheiro projetos] [origem id projetos segundos dinheiro prioridade motivo atraso pontos peso]`. Estados na ordem adiado, ativo, suspenso, vencido, abandonado, substituído e concluído. Os segundos que ainda não somaram uma hora permanecem na revisão. A mesma janela não pode ser comprometida duas vezes.

## Risco e princípios

[Módulo Risk](<../../kernels/src/risk/mod.rs>), [módulo Moral](<../../kernels/src/moral/mod.rs>), [vetores de decisão](<../../eval/native/risk.txt>) e [vetores de consciência](<../../eval/native/moral.txt>).

- `Weigh` recebe `impulsividade paralisia índiceDaEspera [utilidade]`. Retorna temperatura, excesso, melhor índice e os pesos base e final de cada grupo. `Fallback` recebe o tamanho do conjunto e devolve o peso unitário limitado pela massa de 2³¹.
- `Risk` usa `pessoa corte fim donoValores corteValores chaveBaixa chaveAlta causa impulsividade paralisia inteligência coragem pressão autoconfiança variante parâmetro assuntoEspera versão perda [ensaio] [efeito] [opção] índice`. Variantes de expectativa, tolerância e assimetria. Ensaio com `recebimento contagem termo valor direto`. Efeito com `origem id passo resultado pessoa alvo mudança apego dever utilidade`. Resultado 0 referência, 1 recusa, 2 sucesso. Pessoa vale um para alvo pessoal.
- Opção com `origem id [projeto] segundos custo pontos esperado referência [assunto versão probabilidade inferida] [passo resultado probabilidade valor]`. Até 12 opções. O módulo agrupa alternativas equivalentes antes do sorteio endereçado. A saída contém temperatura, excesso, melhor opção e escolhida, palavra, tentativa, resultado e massa, depois `[representante utilidade pesoBase peso] [origem id esperado perda penalidade custoDePressão utilidade grupo peso]`. Para o índice solicitado, também publica o aprendizado e os ramos com o efeito individual de cada valor em jogo.
- `Conscience` recebe `pessoa princípio início amigo convicçãoInicial corte [aviso] [proposta]`. Aviso com `recebimento percepção apelido marca termo contagem valor quantia direto apelidoDaMemória importância fidelidade detalhes`. Proposta com `pessoa princípio início amigo abertura corte fim causa violação origem id resultado grupo dependente perda [quebra]`. Quebra com `causa tarefa ato instante culpa antes depois`. A sequência anterior e a fonte própria dão sustentação ao registro de uma quebra.
- A saída de `Conscience` tem `convicção dependente perda [quebra apelido tentativa instante resposta dataResposta] [apelidoDaAvaliação]`. Respostas 0 ausente, 1 recusada e 2 aceita. `Conduct` recebe a entrada de `Risk`, as tarefas de manter e violar, `pessoa princípio início amigo abertura corte`, a saída da consciência e `[pessoa corte causa princípio início [entradaAnterior]]`. Confere o histórico anterior à escolha e publica a consciência, `grupo vantagem resistência diferença veredicto violação` e o painel de risco até os pesos das opções. O veredicto pode indicar bloqueio, resistência, preferência pela quebra ou empate.

## Planejamento e execução

[Módulo Plan](<../../kernels/src/plan/mod.rs>) e [vetores](<../../eval/native/plan.txt>).

Uma etapa contém `id segundos ganho proposição versão caminho perda preço recebedor ferramenta dono aprendizado causa objetivo exige concede`. As três posições do caminho seguem `Infer`. Uma revisão é um resumo FNV-1a de 64 bits na ordem baixa, alta. Um abandono é zero ou um seguido de `instante objetivo raiz etapa causa motivo observado pago`.

- `Routes` recebe `pessoa corte fim conta moeda caixa donoAnterior corteAnterior ativoAnterior últimoAbandono etapaPerdida [ferramenta] [etapa] [origem id segundos dinheiro motivo pontos [projeto prazo]]`. Os vínculos da etapa precisam ser conhecidos pelo autor da rota. O retorno lista `origem id motivo pontos prazo plano [idDaEtapa]`. Uma etapa que falhou só volta depois de novo aprendizado.
- `Rank` recebe `[origem id motivo parada utilidade]`. Retorna referência e seleção, ambas com origem, ID e valor, e `[id exclusão]`. Os códigos de exclusão a partir de 100 carregam a parada de `Outlook`. Esperar continua sendo uma alternativa.
- `Execute` recebe `pessoa início conta moeda objetivo prazo [etapa] abandono revisãoDaDecisão instanteDoLivro titular próximaReserva [conta saldo livre] [ferramenta livre] [operação] dono corte operação revisãoEsperada [comando]`. O plano aprovado é a origem da revisão da decisão. A partir da reserva, a GPU calcula a revisão de cada novo estado e exige correspondência antes de alterar o livro.
- Comando com `tipo pessoa instante operação revisãoEsperada etapa início livreAté preço recebedor ferramenta acesso habilitado liberação reserva quantidade [assunto dono corte versão últimaAceita últimaPista]`. Tipos 0 tentativa, 1 notícias, 2 desistência. Acesso aberto, negado, fechado ou ocupado. A liberação opcional representa uma operação externa anterior ao comando.
- Retorno `estado corte pago revisão [reserva conta recurso quantidade operação] [fim início etapa preço operação] abandono instanteDoLivro próximaReserva [conta saldo livre] [ferramenta livre] [novaOperação]`. O estado pode ser ativo, concluído ou abandonado. Abandonar solta o que restou reservado. As despesas de etapas concluídas permanecem no livro. A lista de operações é ordenada pelo identificador.

## Aprendizado individual

[Módulo Skill](<../../kernels/src/skill/mod.rs>) e [vetores](<../../eval/native/skill.txt>).

`Skills` recebe `corte instanteDoLivro [pessoa início ritmo corte] [conta dono recurso livre] [pessoa início fim] [encontro início fim atenção] [pessoa apelido recebimento direta técnica índice observado] [operação] [técnica] [evento] foco técnicaDoFoco`. Participantes em ordem crescente de ID. As máscaras de atenção, presença e audiência usam suas posições na tabela. Permanências excluem repouso. A coluna direta requer cópia direta com os quatro campos do manual e a marca 707. Até 12 pessoas, 32 posições de estoque, 20 técnicas, 24 eventos e 12 pares de pessoa e técnica com memória.

- Técnica e evento começam pela quantidade de palavras do próprio registro. Técnica com `id segundosPorParte ferramenta material quantidade retenção [passo]` seguida dos requisitos até o fim do registro. Até oito passos e 16 requisitos diretos. Dependências desconhecidas, duplicadas ou cíclicas invalidam o catálogo.
- Evento com `id tipo pessoa instante` e a técnica para todos os tipos exceto saída. Leitura 0 acrescenta `apelido índice entendido qualidade`. Ensino 1 acrescenta uma testemunha. Imitação 2, prática 3 e uso 4 acrescentam conta, qualidade e as testemunhas até o fim do registro. Saída 5 encerra a participação. Testemunha com `aluno encontro qualidade [índice entendido]`. Índices de passo começam em um.
- O diário é reordenado por instante e ID. O encontro precisa cobrir o gesto e ambos precisam estar atentos. Uma aula exige toda a janela e destreza mínima de 3.000. Somente uma prática correta registra o aprendizado. Um erro pode consumir material e ser imitado. Cada parte vence no próprio instante de expiração.
- Sem foco, o retorno é `instanteDoLivro ativos [saldoLivre] [pessoa técnica estado ensina aprendizado causa uso destreza ferramenta] [evento motivo segundos material unidades correto audiência]`. Estados parcial, pronto, conhecido, perdido e bloqueado. Motivos sucesso, saiu, sem contato, ocupado, ausente, sem qualificação, requisito, incompleto, ferramenta, conta e material.
- Com foco, os registros cronológicos são `0 fonte canal autor instante recebimento índice observado entendido qualidade encontro apelido expiração` ou `1 operação tipo instante qualidade correto antes depois [fonte]`. Canais leitura, observação e ensino. O registro final traz `2 [índice entendido fonte expiração canal]`.
- `Learned` recebe `pessoa corte dono instante ativo [técnica estado ferramenta aprendizado causa] [técnica ferramenta]`. Produz `[técnica dono aprendizado causa]` para ofertas compatíveis com as provas ainda válidas. A rota de `Routes` usa essas provas pessoais.

## Patrimônio e estoques

[Módulo Inventory](<../../kernels/src/inventory/mod.rs>) e [vetores](<../../eval/native/inventory.txt>).

`Inventory` recebe `corte população [lugar praça permitidos] [conta pessoal titular membros] [conta recurso saldo livre] [operaçãoUsada] [fatoOcupado] [lugar direito encerramento] [recurso unidade] [lote] [ferramenta titular guardião atributos] [atributos] [evento]`. São até 32 habitantes, 24 posições de estoque, 10 origens, 18 lotes, oito ferramentas e 22 eventos por chamada.

- Atributos com `autor lugar qualidade condição`. Lote com `id conta recurso quantidade validade atributos`. Unidades saco, quilograma, litro e peça. Titular pessoal 1 para residente e 0 para lar.
- Direito com `id tipo titular escopo início fim`. Tipos título, uso, posse e ocupação. Escopos integral, moradia, trabalho e custódia. Os intervalos têm fim exclusivo.
- Evento com instante, fato, tipo e seis posições preenchidas com zero depois dos campos utilizados. Tipos 0 dividir `lote filho quantidade`, 1 reunir `origem destino`, 2 perder `lote quantidade operação`, 3 autorizar lote `lote de para operação`, 4 autorizar fração `ferramenta de para quantidade herança`, 5 liquidar `autorização`, 6 emprestar `ferramenta por para fim`, 7 reparar `ferramenta por início condição lote operação`.
- O dispositivo confere os saldos, aplica os fatos até o corte e preserva a origem de cada parcela. A saída começa pelo instante do livro e pelos pares saldo e livre nas mesmas posições da entrada. Seguem `[novaOperação] [fato] [recurso unidade] [lote pessoal titular unidade [raiz quantidade]] [lote reparo fato operação [raiz quantidade]] [ferramenta guardião atributos usuário início fim [titular fração]] [atributos [direito]]`.

## Transformação física

[Módulo Factory](<../../kernels/src/factory/mod.rs>) e [vetores](<../../eval/native/factory.txt>).

`Produce` abre a jornada com `dia chaveBaixa chaveAlta instanteDoLivro próximaReserva grão farinha farelo alimento fonte conta lugar início fim quantidade rendimento`. `Contracted` substitui o dia pelo segundo de abertura do serviço. O início e o fim da fonte delimitam a época de colheita.

- Seguem `[conta recurso saldo livre] [operaçãoUsada] [loteJáEmitido] [fatoOcupado] [lote] [ferramenta lugar guardião condição usuário início fim] [evento operação instante] [trabalho início fim pessoa lugar conta] [ordem] foco`. No trabalho contratado, as tabelas de fatos ocupados e ofertas diárias ficam vazias e os turnos vêm de `Service`.
- Lote com `id conta recurso lugar autor qualidade condição validade quantidade [raiz quantidade]`. Ordem com `trabalho receita pedido saída retomada interrupção perda lote ferramenta`. Receitas colheita, moagem e panificação. Até dez trabalhos, 18 lotes, seis origens por lote, 32 posições e 12 ferramentas.
- A GPU encerra turnos em ordem de término e ID, libera as sobras e considera as reservas antes de abrir o próximo grupo. Sem foco, devolve `restoDaFonte instante próximaReserva [saldo livre] [lote] [ferramenta condição] [trabalho] [trabalho instante recusa] [instante entidade causa posição massa valor tentativa resultado]`. Recusas por época, falta de estoque, ferramenta ou capacidade.
- Com foco em um trabalho, devolve `trabalho receita conta pessoa lugar início fim entrada ferramenta retomada progressoAnterior capacidade reservado minutos lotesCompletos consumo descarte liberado progresso desperdício [operação] [raiz quantidade] [lote recurso quantidade]`.

## Contratos de trabalho e folha

[Módulo Payroll](<../../kernels/src/payroll/mod.rs>) e [vetores](<../../eval/native/payroll.txt>).

A entrada comum a `Service` e `Payroll` tem o instante vital e as tabelas seguintes, em ordem. O conjunto admite até 12 turnos e 24 posições de caixa.

1. `[conta pessoal titular membros] [lugar oficina lotação permitidos informados] [pessoa lugar início fim] [unidade conta lugar]`. Lugar ausente na ocupação indica deslocamento.
2. `[pessoa conta moeda aptidão fadiga fome sede higiene] [oferta instante unidade pessoa familiar valorPorMinuto] [resposta instante oferta aceita] [saída instante contrato demissãoVoluntária]`.
3. `[trabalho contrato início fim presente] [trabalho pedido interrupção perda] [episódio pessoa início fim] [cuidado estadiaDoCuidador estadiaDoDependente cuidador dependente lugar marcação aceito início fim cuidadorIndependente] [fatoOcupado]`.

`Service` devolve `pagamento [contrato] [atividade] [trabalho início fim pessoa lugar conta interrupção perda]`. Contrato com `id instante oferta pessoa unidade familiar valorPorMinuto empregador lar moeda saída instanteDaSaída demissãoVoluntária`. Atividade com `trabalho contrato pessoa unidade início fim presente fimEfetivo segundos minutos motivo`. Motivos conclusão, ausência, indisponibilidade, urgência, cuidado, término, interrupção e material.

`Payroll` acrescenta à entrada `instanteDoLivro próximaOperação [conta moeda saldo livre] [trabalho minutos] [trabalhoRecusado]`. A resposta `pagamento instanteDoLivro [saldo livre] [atividade] [salário] [conta recurso aPagar aReceber]` conserva a dívida de quem pagou parcialmente. Salário com `contrato trabalho pessoa empregador lar moeda instante minutos minutosPagos devido pago atraso operação`.

## Mercado e informação de preço

[Módulo Market](<../../kernels/src/market/mod.rs>) e [vetores](<../../eval/native/market.txt>).

- `Auction` recebe `rodada lugar abertura corte grão moeda kgPorLote anúncio regra chaveBaixa chaveAlta permitidos informados instanteDoEstoque instanteDoLivro próximaReserva maiorOperação [instante operaçãoPendente] [conta pessoal titular membros fundos] [lote] [ordem]`. Fundos incluem saldo e livre em moeda, depois saldo e livre em grão. Regras de preço em ordem de leilão, preço anunciado e alternância. Até 24 contas, 20 lotes e 16 ordens por livro neste formato.
- Lote com `id conta lugar quantidade validade qualidade condição emQuilos pessoal titular totalDasOrigens`. Ordem com `id venda agente conta limite expectativa envio validade lote`. O motor classifica os participantes, resolve os empates pelo endereço do sorteio e fecha as duas transferências da negociação.
- Resposta `preço instanteDoLivro próximaReserva [fundos] [lote conta pessoal titular] [ordem motivo] [ordem reserva recurso quantidade operação liberação instante] [comprador vendedor lote preço operaçãoDoGrão operaçãoDaMoeda] [massa valor tentativa resultado]`. Os motivos indicam conta desconhecida, falta de autoridade, distância, janela, duplicação, grão, dinheiro, lote inválido, vencimento e falta de contraparte.
- `Quote` recebe `observador permitidos informados corte lugar grão kgPorLote moeda anúncio preço volume`. Só um observador local informado recebe as oito últimas colunas. Os testes reordenam os quatro primeiros livros em todas as 2.166 permutações.

## Renda, compromissos e escolhas de consumo

[Módulo Finance](<../../kernels/src/finance/mod.rs>) e [vetores](<../../eval/native/finance.txt>). [Módulo Budget](<../../kernels/src/budget/mod.rs>) e [vetores](<../../eval/native/budget.txt>).

`Income` recebe `conta moeda início corte [tipo operação instante de para recurso quantidade encargos] [trabalho empregador lar moeda instante minutos minutosPagos devido pago atraso operação] mercado`. Movimentos de transferência, empréstimo e pagamento. Mercado ausente 0 ou 1 seguido de `instante moeda grão kgPorLote preço [ordem venda conta lote] [comprador vendedor lote preço operaçãoDoGrão operaçãoDaMoeda]`. O motor cruza as provas com o livro e devolve `devido renda atraso crédito principalAnterior encargosAnteriores comprasDeEstoque vendasDeEstoque`.

`Dues` recebe `lar conta moeda início corte instanteDoLivro membros [caixa] [pessoa teto] [operaçãoUsada] [instante operaçãoPendente] últimoFim [operaçãoDaProposta] [lugar custo ocupantes] lugar fornecedor operação [obrigação devedor credor recurso resto] [obrigação operação pedido]`. Caixa com `conta lar saldo livre`. A resposta `instanteDoLivro próximaBaixa próximaAlta disponível principal [saldo livre] lugar estado operação projetado pago resto ocupantes [obrigação operação pedido pago resto] [benefício]` registra primeiro a moradia e depois a liquidação do principal. Estados ausente, indisponível, pago e insuficiente.

`Basket` parte do mesmo retrato de abertura e do livro depois de `Dues`. Recebe `conta lar moeda alimento grão corte instanteDoLivro membros próximaBaixa próximaAlta saldoInicial livreInicial recibosIniciais renda principalAnterior principalPago moradiaPaga [pessoa teto] [caixa] [fornecedor recurso saldo livre saldoDoComprador] [proposta] detalhes`.

- Proposta com `evento tipo proponente preço operação fornecedor recurso quantidade [pessoa unidades importância meiaSaturação]`. Tipos refeição, bem compartilhado e lazer. Ordem crescente de evento e pessoa. No lazer, acrescentar `início fim lugar vagas participantes pontos conta moeda saldoSimulado livreSimulado recibosSimulados`, da visita já avaliada. A GPU confere o bilhete, os choques de participação e a lotação comum. Os intervalos de lazer começam no corte.
- A avaliação cobre até 16 pessoas, 20 posições de cada livro, 26 porções e 12 propostas. Uma linha ocupa 32.768 palavras incluindo a área temporária, que volta zerada. As threads do bloco distribuem até 4.096 subconjuntos. Cada uma calcula preferências e alternativas sem uma oferta. A redução conjunta maximiza a utilidade da comida e depois a utilidade total, minimiza o custo e usa a sequência de IDs para desempatar. A preferência individual usa pontos, custo e a primeira máscara em ordem numérica.
- Detalhes 0 retorna `pontos instanteDoLivro próximaOperação disponível principal consumo poupança saldoFinal [saldo livre] [saldo livre saldoDoComprador] máscara [evento entrega consumo custoAlternativo comidaAlternativa pontosAlternativos máscaraAlternativa] [evento motivo]`. Os motivos são teto, dinheiro, estoque e classificação. As máscaras indexam propostas, começando na primeira.
- Detalhes 1 retorna `[benefício] [pessoa pontos máscara]`. Benefício com `evento operação tipo pessoa unidades pontos custo`. A moradia de tipo 3 sai em `Dues`. Cada bem tem utilidade marginal e a soma das parcelas de custo preserva o preço, distribuindo os centavos restantes por maior resto e ID.

## Conversa, prova de crédito e confiança

[Módulo Exchange](<../../kernels/src/exchange/mod.rs>), [vetores](<../../eval/native/exchange.txt>), [módulo Relation](<../../kernels/src/relation/mod.rs>) e [vetores](<../../eval/native/relation.txt>).

### Exchange

A decisão, o evento da cena e o registro do arquivo têm de coincidir. O proprietário envia os trechos seguintes, nesta ordem.

1. `encontro fato intenção assinatura condições`. A intenção contém `motivo alternativa projeto consulta cobrança omissão valorOmitido`. As condições contêm `tipo recurso quantidade dias`. Tipos 0 empréstimo, 1 pagamento e 2 item. Ausência usa quatro valores ausentes.
2. `encontro instante pendência aguardando [atenção] [residente célula] largura altura visão [bloqueios]`. Até oito personagens e 48 por 48 células. Cada palavra de bloqueios representa 32 células na ordem da grade. O cálculo de visibilidade usa o [traçado de raios](<../../kernels/src/ray.rs>), incluindo os dois lados das quinas.
3. `instante tick duração executado fato fatoDaCena autor residente rótulo [personagem residente perspectiva]`. O rótulo tem `ato tom objeto tópico pessoa volume intensidade falsidade destino culpado chaveDoTópico grupo [alvo]`. Índices nos catálogos da cena. Grupo 1 requer lista vazia. A chave do tópico identifica o conteúdo integral por igualdade no recorte.
4. `tick duração fatoDaCena autor rótulo [personagem perspectiva tom]`. Segue a prova do arquivo com `fato ocorrido consolidado observação autor termo [participante] [notícia residente recebimento observador percepção perspectiva]`.
5. `[residente instante projeto ativo] [residente instante consulta] [residente instante cobrança]`. Cada intenção precisa de uma causa compatível com as entradas privadas disponíveis.

O resultado traz `encontro fato instante autor grupo [alvo] conteúdo intenção fatoDaCena assinatura [recibo residente origem instante perspectiva interpretação conteúdoId tom assinatura]`. O conteúdo tem `sentido ato objeto tópico sujeito condições`. Sentidos em ordem de código são pedido, oferta, promessa, relato, aceitação, recusa, silêncio e outro ato. Perspectivas são direta, vista, fragmento, relatada e silêncio.

- `Interpret` recebe o registro e `leitor corte`. Zero indica ausência de percepção. Um traz `instante autor grupo [alvo] perspectiva assinatura tom presente` e o conteúdo quando disponível. A intenção e o valor omitido ficam privados.
- `Disburse` acrescenta ao registro `operação corte calendário versão [conta pessoal titular] [residente lar] [operação instante dívida origem destino recurso valor] [dívida abertura credor devedor recurso principal causa vencimento]`. Exige uma única operação, a prova de audição direta e a correspondência de valores, titulares e prazo. Retorna `operação instante vencimento origem destino valor recurso dívida`.

### Relationship

Entrada com `residente outro início confiança corte`, confiança assinada, seguida dos grupos abaixo. Até 12 disputas, 12 promessas e 48 eventos.

- `[proposição adversa prejudicado versãoAtual] [promessa encontro fato proposição] [proposição instante versão] [proposição instante testemunha]`. Uma nova testemunha pode reativar um conflito. Retificar a crença preserva a história do dano.
- `[recebido percebido observador oficial profundidade perspectiva campos próprios marca valor termo código]`. Marcas 8020 a 8026 indicam fechamento, abertura, mediação, aceitação, recusa, perdão e recibo.
- `[encontro fato instante perspectiva autor alvos alvo sentido sujeito condição recurso quantidade chaveDeIgualdade] [conta titular] [operação instante origem destino recurso valor moeda]`. O recebimento precisa de uma transferência demonstrável.
- `donoDaConsciência amigo [causa instante tentativa oferta resposta respostaEm]`. Resposta zero pendente, 1 rejeitada, 2 aceita.

Retorna `residente outro corte contato confiança reputação conflito mediador mediaçãoEm opções`, seguido das disputas, promessas e reparações. Cada disputa contém `proposição versão dano reativação dívida perdão [testemunha] [instante versão]`. Promessa com `id proposição instante recurso quantidade resposta respostaEm quitação operação`. Reparações usam o formato da entrada. `Consent` recebe as quatro primeiras palavras de cada direção. A permissão exige titulares recíprocos no mesmo instante e dois contatos diretos. Contato 0 direto, 1 fechado, 2 mediado.

## Aprendizado e produção no mesmo lançamento

[Módulo Milling](<../../kernels/src/milling/mod.rs>) e [vetores](<../../eval/native/milling.txt>).

- `Research` recebe o ID da técnica alternativa e os campos de `Skills`. O evento 6, experimento, leva `técnica conta` e os passos até o fim do evento. A ideia correta registra origem própria 3. Exige prática posterior para habilitar o método. O motivo 11 recusa a repetição já conhecida.
- Divida cargas maiores em lotes de até 512 com `Mode::Milling.limit()`. Um lançamento de 2.048 registros atingiu 108,2 ms na RTX 4070 Laptop e acionou o limite de 100 ms. O teto de tempo permanece ativo, inclusive no lote menor.
- `Milling` recebe `tradicional alternativa ofertada custoEmMinutos trabalhador ordem início fim últimaAlteraçãoDoEstoque [pessoa lugar início fim]`, os campos de `Skills` com foco ausente e os de `Produce`. Apenas uma ordem de moagem e dois métodos distintos. O alternativo depende do tradicional. O fim efetivo inclui interrupções. Livro, permanências, materiais e ordem do turno precisam corresponder.
- A resposta começa pelo resumo de aprendizado. Cada baixa de prática inclui `1 evento lote [raiz quantidade]`. Um zero encerra as baixas. Seguem a saída física de `Produce` e `versão motivo minutos prática início ofertada custo trabalhador ordem técnica usada`. As versões 1 e 2 consomem 60 e 30 minutos por lote. Os motivos, na ordem, são melhoria, ausência de método, indisponibilidade, recusa e falta de treino. Uma oferta pode ser aceita e não resultar em produção.

## Costumes e percepção do grupo

[Módulo Customs](<../../kernels/src/customs/mod.rs>) e [vetores](<../../eval/native/customs.txt>).

`Customs` recebe `versão residente corte população corteDoTreino inícioDaFamília fimDaFamília tamanhoDaFamília chegada [aluno]`. Versão 1. Depois vêm as tabelas seguintes.

1. `[prática reconciliação técnica índice gesto] [vínculo grupo membro início fim] [norma grupo prática fundador início fim expectativa] [ocasião instante prática encontro outro]`. Expectativa 1 executar ou 2 recusar. A reconciliação requer outro participante.
2. `[saídaDe instante] [pessoa outra instante confiança reputação direto] [cuidador instante fato] [vínculo encerramento] [encontro início fim atento]`. Intervalos de participação no grupo são semiabertos. A readmissão cria outro vínculo.
3. `[técnica índice entendido observado instante recebido via por origem encontro expira] [técnica instante qualidade operação imitação oitoOrigens]`. As posições de passo ausentes usam -1. A prática prolonga uma memória viva. A experiência pessoal precede o prestígio do modelo.
4. `[apelido tipo oficial ocorrido marca norma emissor custo causa]`. Tipos 0 ocorrência e 1 observação. Cada notícia tem `fato profundidade observador direta percebido destinatário recebido quantidade` e cinco grupos de `campo valor direto sujeito`, com preenchimento ausente para fragmentos. Campos 0 a 4 identificam marca, norma, emissor, custo e causa. A notícia completa precisa corresponder ao fato. Somente a marca 8801 admite sanção.

A saída contém residente, corte, vínculos próprios e avisos. Aviso com `norma emissor custo causa instante grupo prática fundador início expectativa vínculoDoDestinatário vínculoDoEmissor`. Cada decisão começa com 1, os cinco campos da ocasião, `aprovação influência pressão total ato motivo [testemunha]`, um exemplo opcional, uma experiência opcional e os avisos aplicáveis com a postura. O zero final encerra o fluxo.

- O ato 0 significa aguardar. Motivos em ordem são influência, coerção, experiência, indecisão e indisponibilidade. Cada postura distingue inatividade, conformidade e dissidência.
- O exemplo presente tem `1 origem encontro instante por via recebido cuidador prestígio [grupo]`. A experiência presente tem `1 instante qualidade operação`. Zero indica ausência de cada um. Até 32 entradas por índice ordenado.
- `Witnessed` acrescenta `leitor instante` e só emite blocos `1 residente instante encontro prática ato` para atos vistos. Um zero encerra a resposta. Um inventor mantém a origem da ideia e prestígio próprio zero.

## Histórias pareadas

[Módulo Journey](<../../kernels/src/journey/mod.rs>) e [vetores](<../../eval/native/journey.txt>). Este recorte de DIL-03 começa com o censo de uma década já fechado. A avaliação original mantém o mesmo calendário de ano fixo, uma técnica com um passo e um encontro direto. A biblioteca dispõe de operações separadas para mudanças de calendário, formação de outras turmas e encontros com obstáculos.

- `Journey` recebe `residente nascimento anoEmSegundos abertura segundoCorte terceiroCorte fim proposição versãoAdversa versãoDesejada confiança custo variação perda duração acessoÀOficina`. Nascimento, confiança, variação e perda são assinados. O último corte decide o uso da ferramenta.
- A aula tem `método ferramenta material ferramentasDisponíveis estoque retenção ritmo inícioDaVisita fimDaVisita segundos leitura observado entendido prática qualidade`. Usa uma unidade de material. O encontro seguinte recebe `início fim ouvinte [atento]`.
- O braço privado recebe `posição [destinatário instante causa objeto estímulo] [notícia]`. Há um contato inicial e uma segunda lembrança. Notícias têm as sete colunas de `Claims`. O cálculo usa a mesma memória e revisão de evidências de `Mind`. Documentos que chegam no mesmo segundo entram juntos.
- A resposta contém `aprendizado causa destreza expiração saldo`, dois sorteios com `palavra tentativa resultado`, `instante idade estímulo apego`, três decisões e o fechamento. Os sorteios usam as chaves fixadas pelo controle de DIL-03. Cada decisão traz `instante`, a revisão de testemunhos no formato de `Evidence`, `confiança [instante versão] probabilidade utilidade espera escolhida`. Em empate, a espera prevalece. Fechamento com `concluída passo reservasDurante fim contou ouviuRelato direto reservasRestantes reconciliado`.
- `Contrast` recebe o mesmo cabeçalho e dois braços. Publica o efeito da aula uma vez e os dois resultados privados. Depois emite `eixo cego estímulo mudançaPrivada mudançaDeUtilidade mudançaDeEscolha antecipação trajetóriasIguais falaDiferente`. Eixos 0 intensidade do acontecimento, 1 acesso do residente, 2 destinatário da correção. O controle cego verifica se uma informação privada de outra pessoa mudou a trajetória. A comparação cobre os campos simulados desta operação.

## Cenas, tempo e sorteios

As operações de [Entropy](<../../kernels/src/entropy/mod.rs>) conservam a sequência social anterior para [comparação](<../../eval/native/entropy.txt>). A vila usa Philox por endereço. As chaves dos dois formatos permanecem independentes. Tentar sortear mais de 64 palavras seguidas sem encontrar um valor admissível recusa a operação.

| Operação | Entrada | Saída |
| --- | --- | --- |
| Streams | `início tick provável [tipo id alvo resultado] [fluxo espécie propósito alvo parâmetros]`. Até 15 instruções. | Estado posterior e tabela de sorteios. |
| Clock | `minutoInicial tick máscara`. Bits de iluminação local, escurecimento, tempestade exposta e neblina exposta. Cada tick vale cinco segundos. | Minuto do dia, fase, luz e alcance visual. |
| Text | `[unidade UTF-16]`. Um substituto isolado produz U+FFFD. | FNV-1a de 32 bits, FNV-1a de 64 bits em duas palavras e `[byte UTF-8]`. |
| Interpolation | `a b taxa piso teto`, assinados. | Divisão truncada, limite aplicado a A, produto em pontos-base, aproximação de A para B e relaxamento em torno de B. Recusa divisão por zero, produto fora da precisão inteira segura e resultado fora de i32. |

O início `0 sementeElenco sementeCena tentativa` cria os oito fluxos. O início `1 estado` restaura a próxima sequência e quatro palavras sfc32 por fluxo, em ordem de geração, preparação, turno, escolha, sinal, percepção, resolução e partida. O tipo 0 escolhe uma sequência. O tipo 1 seleciona um propósito com alvo opcional. Vale só a primeira entrada correspondente, mesmo quando o resultado desejado é impossível. O modo provável e a escolha forçada consomem a mesma aleatoriedade do percurso natural.

Cada sorteio devolve `sequência tick fluxo espécie propósito alvo limite amostra probabilidade resultado forçado provável`. A espécie 0 recebe um limite exclusivo, a espécie 1 recebe a probabilidade em dez mil e a espécie 2 recebe `[peso]`. A amostra uniforme é anterior à intervenção. A probabilidade das outras espécies é ausente.

## Movimento e percepção no mapa

[Space](<../../kernels/src/space/mod.rs>) processa um mapa por bloco, até 256 no mesmo lote. Cada bloco possui três filas de custos consecutivos. O mínimo atômico da dupla custo e primeira célula preserva a prioridade em empates. Uma aresta custa um ou dois ticks. Toda atualização empatada termina antes de a célula começar a expandir os próprios caminhos. O bloco limpa o espaço temporário depois de qualquer decisão. Os [casos](<../../eval/native/space.txt>) incluem um labirinto de 48 × 48, cantos, janelas, concorrência e desistências.

Um mapa contém `largura altura [pacote]`. Os pacotes seguem a ordem linear de linhas, da esquerda para a direita. Cada um contém até seis células de cinco bits, começando pelo menos significativo, com zeros no preenchimento. Tipos 0 piso, 1 piso difícil, 2 porta aberta, 3 porta fechada, 4 janela, 5 obstáculo baixo, 6 parede. Os bits 3 e 4 indicam saída e cobertura. A distância é o maior deslocamento em X ou Y. Os volumes são 0 sussurro, 1 normal, 2 grito. O alcance classifica cada ouvinte em 0 direto, 1 fragmento possível ou 2 fora de alcance.

| Operação | Entrada | Saída |
| --- | --- | --- |
| Grid | `largura altura [símbolos] [saída] [início]`. Até 48 por eixo. Quatro bytes por palavra, em ordem little-endian. Cada byte representa um de `. , d D = o #`, com o bit 7 para cobertura. | Mapa conferido. Pelo menos uma saída de borda e oito pontos iniciais transitáveis, sem repetição em cada conjunto. |
| Sight | `mapa de até volume ruído visão` | Distância, linha livre, visível, alcance aberto, alcance efetivo, classe de audição e `[célula atravessada]`, incluindo vizinhas no canto. |
| Audience | `mapa falante volume ruído destinatário [pessoa célula]` | Exclusividade atual do sussurro, célula de aproximação privada em até seis ticks ou ausência, depois `[pessoa classe]` por ID. |
| Navigate | `mapa origem alvo modo [ocupada]` | Modo 0 entrega `[passo]` sem cortar cantos. Modos 1 aproximação, 2 recuo e 3 saída entregam a célula escolhida. Caminho impossível tem motivo 3. |
| Movement | `mapa [pessoa célula progresso meta referência]` | A mesma tabela em ordem de ID. Meta 0 parada, 1 célula, 2 perto de alguém, 3 saída. Limite de 16 participantes também em Audience. Uma célula recém-liberada pode ser tomada por quem ainda vai agir. |

## Vivência de uma cena

[Pulse](<../../kernels/src/pulse/mod.rs>) aceita até 64 cenas de uma a oito pessoas em simultâneo. Cada bloco calcula o corpo, o efeito da hora e da temperatura, as emoções, a ameaça, os desejos e a consciência de cada par. O dono da sequência registra os sorteios pela ordem original. Cada observador atualiza a sua própria percepção em paralelo. O emissor, a causa real e a interpretação têm campos separados. Os [testes](<../../eval/native/pulse.txt>) incluem cenas densas com oito personagens, listas concorrentes de intervenções e envelhecimento de sinais sem confirmação.

A ordem numérica das listas de propriedades segue [os catálogos históricos](<../../packages/engine/src/presets/index.ts>), começando em zero. O contexto é `mapa perigo conforto ruído temperatura luzLocal tags exposto clima temperaturaDoClima ruídoAdicional minutoInicial`. As temperaturas e valências são bipolares. O elenco é uma quantidade seguida de 287 campos por pessoa, na ordem do ID, de zero a sete.

| Posição inicial | Conteúdo por pessoa |
| --- | --- |
| 0 | Célula linear. |
| 1, 11, 21 | Dez traços bipolares, dez tendências bipolares e três aptidões. |
| 24, 34, 44 | Dez desvios assinados da linha de base, dez valores de base e dez emoções. |
| 54, 61, 76 | Sete estados físicos, quinze pesos e quinze déficits de impulso. Usar zero nos quatro déficits dirigidos. |
| 91, 92, 102 | Máscara de associações por etiqueta, dez valências e ameaça atual. |
| 103 | Oito grupos de 23 campos, um por alvo, incluindo posições ausentes. |

Em cada grupo, a máscara de laços ou ausência precede os oito eixos. Seguem os déficits dirigidos de intimidade, desejo, cuidado e justiça, cada um opcional. Por fim vêm ameaça, hostilidade, interesse e sinceridade percebidos, emoção aparente e intensidade, e quatro marcas. A ameaça percebida ausente indica percepção ainda inexistente. Uma marca vale `4 × (idade + 1) + índice` para fadiga, frio, dor e intoxicação. Zero indica fim da lista.

**Pulse** recebe `contexto tick modo passos silêncio andaram interessados mentiram elenco início provável [tipo id alvo resultado]`. O bit 0 do modo ativa a atualização física, emocional e motivacional. O bit 1 ativa os sinais. De um a oito passos compartilham as mesmas máscaras e o mesmo contexto. O início e os controles seguem Streams. Os propósitos 0, 1 e 2 significam emitir, notar e interpretar. Cada sorteio usa o ID da pessoa que o executou.

A resposta contém o elenco atualizado, o estado dos oito fluxos, os detalhes de cada passo e o perfil final de cada participante. Cada passo devolve fase, luz, visão, ruído, etiquetas presentes, tabela de sorteios, `[emissão]` e `[leitura]`. A emissão usa os campos emissor, sinal e causa nas posições de bit 0, 3 e 8. A leitura usa observador, emissor, sinal, causa real e causa interpretada nas posições 0, 3, 6, 11 e 15. O perfil contém necessidade máxima, faixa, excitação, máscara de impulsos dominantes, quinze máximos de déficit, quinze pesos efetivos, quatro alvos e dez traços efetivos. Se o histórico exceder o espaço, o lote devolve a recusa de capacidade da cena sem expor alterações parciais.

**Personality** recebe dez traços, dez tendências, dez desvios de base, dez triplas de evidência `atos fatias últimaFatia` e `[fatia ato tom objeto marcas medo raiva ameaça valorDado valorRecebido]`. As marcas indicam falsidade, obrigação, revelação alheia, interrupção e existência de resposta. A saída contém dez sinais por ato com ausência em -10.001, traços, tendências, triplas de evidência e novas linhas de base. A mudança permanente exige pelo menos trinta atos e duas fatias, com controle do sinal da tendência.

## Elenco, passado e abertura

[Cast](<../../kernels/src/cast/mod.rs>) aceita 128 formações por lote. Cada uma tem duas sementes, tentativa, abertura 0 ou 1, lugar, mapa, clima, etiqueta opcional, minuto, jogador opcional, controle manual, personagens, relações explícitas e travas de relações derivadas. As tabelas seguem os [catálogos](<../../kernels/src/cast/catalog.rs>) com índices a partir de zero. A identidade textual fica com o proprietário do elenco.

- Uma a oito pessoas. Cada entrada contém `arquétipo dia impulso1 impulso2 etiqueta afinidade x y travado`. Impulsos, etiqueta e posição são opcionais. Se travado, seguem o rascunho de dez traços, três aptidões, quinze pesos, nove déficits sorteados e `[etiqueta valor]`. Os déficits sorteados têm índices 2, 3, 4, 8 a 13.
- Até 28 relações explícitas. Cada entrada começa com `a b tipo travada`. Uma relação travada inclui dezesseis eixos, oito em cada direção. Depois vem `[evento autor segredo]`, com até 96 eventos no conjunto. O segredo é ausente para relação livre. As travas derivadas contêm os dois IDs e dezesseis eixos. A orientação é significativa.
- O fechamento transitivo verifica ciclos. Irmãos e avós surgem dos vínculos de ascendência. A ordem de sorteio segue o par de IDs em ordem crescente. O retorno dos rascunhos preserva a ordem de edição para a próxima tentativa.
- A saída inclui elenco, fluxos, sorteios, `[fato evento autor sujeito segredo ofensores importânciaDoAutor importânciaDoSujeito]`, marca de tensão acrescentada, rascunhos dos personagens e das relações. A importância ausente indica que o sujeito desconhece o fato. Cada relação devolve `a b derivada`, dezesseis eixos e `[segredo]`. Com abertura, seguem contexto, privacidade, jogador e modo manual.

Os propósitos 12 a 26 registram traço, aptidão, peso, déficit, quantidade de associações, etiqueta, medo, valência, eixo, segredo, autor da tensão, evento de tensão, estado físico, estado emocional e posição inicial.

[Create](<../../kernels/src/cast/scene.rs>) usa a mesma formação, exige abertura 1 e produz o pacote para a primeira decisão. A resposta começa pela lista dos sorteios de geração e abertura com 12 palavras por sorteio. A seguir vêm os dois grupos de `Play` com comprimento em palavras. O segundo tem tamanho zero. O primeiro contém a cena com os fatos históricos, uma cópia de cada fato para cada participante que o conhece e o estado dos fluxos após a abertura. Os rascunhos de edição continuam disponíveis em `Cast`.

## Registro social compartilhado

Os módulos sociais de uma fase processam até 32 cenas por lote. Cada linha tem 131.072 palavras. Até 32.766 campos de entrada, até 32.748 de resposta e memória temporária privativa a partir da posição 65.536. A [leitura](<../../kernels/src/scene.rs>) valida posições, intervalos, identidades das memórias e referências antes de usar os campos como endereços. O bloco constrói um índice de cópias por par de fato e observador. Ao terminar, retira o conteúdo temporário inclusive nas recusas.

A cena inicia com o contexto de `Pulse` e `privacidade tick fatia primeiroFato jogador manual silêncio turnoPedido saindo objetivos espera encerramento`. O jogador e o turno pedido são opcionais. Saídas e objetivos são máscaras. Espera vale zero, um ou dois para sem espera, aguardando ou aguardando após interrupção. Encerramento vale zero, um ou dois para em curso, sozinho ou silêncio. Seguem início dos fluxos, modo provável, `[tipo id alvo resultado]`, máscara dos presentes, elenco dos presentes em ordem de ID e as tabelas abaixo. A saída de alguém mantém as posições de bit dos demais.

| Tabela | Campos por linha | Limite |
| --- | --- | --- |
| Fato | ID, tick, autor, faixa, segredo, ofensores e onze campos do ato. Um fato histórico tem tick ausente e substitui o ato por evento, sujeito e nove zeros. | 512 |
| Memória | Dono, fato, perspectiva, fidelidade, pico, importância, ofensores alternativos opcionais, informante, detalhes perdidos, estado da crença, ofensores e força da crença. | 2.048 |
| Evidência | Dono, fato, origem opcional, versão, informante, relato, ofensores e força. | 1.024 |
| Obrigação | Devedor, credor, fato, ato, tipo e referência do assunto, tick e valência. `i32::MIN` quando a valência é ausente. | 128 |
| Resposta decidida | Fato, devedor e faixa. | 128 |
| Deslocamento | Pessoa, meta, referência e progresso. Meta 0 para célula, 1 para perto de alguém e 2 para saída. | 8 |
| Histórico aplicado | Pessoa e fato. | 800 |
| Compromisso | Pessoa, oferta, aceite, promitente, beneficiário, vencimento por fatia, estado e resolução opcional. | 96 |
| Associação | Pessoa, classe, referência e valência. Classes 0 etiqueta, 1 coisa e 2 pessoa. | 128 |
| Evidência de traço | Pessoa, traço, quantidade de atos e duas fatias opcionais. | 80 |

Um ato ocupa `ato tom alvos tipo referência intensidade volume falso objeto destino culpado`. Alvos ausentes representam o grupo e zero significa lista vazia. Os tipos seguem os [assuntos](<../../packages/engine/src/presets/topics.ts>). O sentimento é uma emoção ou um eixo com deslocamento dez. Volume 0 para sussurro, 1 para voz normal e 2 para grito. Perspectivas 0 direta, 1 fragmento, 2 vista e 3 contada. Faixas 0 a 4 vão de aceite entusiasmado a recusa dura, passando por aceite, aceite parcial e recusa. Os propósitos de sorteio 3 a 11 indicam leitura errada, tom alternativo, fragmento, crença na mentira, detecção, faixa, saída, escolha do ato e seleção do autor.

### Palavra, controle e partida

[Floor](<../../kernels/src/floor/mod.rs>) lê a cena e um indicador de avaliar saídas antes da escolha. Devolve `[pessoa sair ficar atoDeSaída tom urgência pressão abertura pausa familiaridade risco hierarquia]`, rota, pessoa, interrupção, saída forçada, encerramento, fluxos e sorteios. A urgência ausente usa `i32::MIN`. As rotas 0 a 3 são silêncio, ação, espera do jogador e saída. O pedido de turno prevalece sobre o sorteio dos elegíveis. Quem já está saindo fica fora desse sorteio.

**Enter** lê a cena e uma entrada. Os códigos são 0 continuar, 1 jogador e modo manual, 2 jogador pedindo o turno, 3 modo provável, 4 seletor e resultado forçado, 5 ato do jogador. Retorna rota, pessoa, interrupção, controle, modo provável, seletores, sorteios de turno e o ato quando determinado pela entrada ou saída. As rotas 0 a 4 significam espera, silêncio, saída, ato manual e decisão automática. Repetir uma espera conserva o fluxo.

### Ato, audiência e resposta

[Legality](<../../kernels/src/voice/validate.rs>) recebe a cena, autor, ato e `[alvo]` com a ordem original. Preservar a lista permite detectar repetições e ordem incorreta antes de usar a máscara. O resultado contém o primeiro [diagnóstico](<../../packages/engine/src/acts/validate.ts>) e o alvo. Ambos ausentes indicam ato válido.

**Hearing** recebe cena, autor e ato. Pode avaliar uma hipótese sem publicá-la. Devolve fluxos, sorteios, duração, interrupção, índice da obrigação respondida e `[ouvinte perspectiva atenção interlocutor tom leituraErrada probabilidade]`. A atenção segue conversa aberta, destinatário, voz alta, parceiro, familiar, outro parceiro e conversa privada. Seguem as obrigações novas. A liquidação por resposta e o vencimento por tempo têm cada qual uma tabela de índices restantes e `[índice ignorada]`. As três avaliações partem do registro original.

[Reply](<../../kernels/src/response/mod.rs>) recebe cena, devedor, manual e amostra em 0 a 9.999. Devolve fluxos, sorteios, `[índice humilhação chance cincoLarguras faixaDaAmostra]` e `[fato devedor faixa ato tons intensidade]`. A amostra só consulta o intervalo. O sorteio real segue o fluxo de resolução. Uma faixa pendente já conhecida continua sem novo sorteio.

**Deception** recebe cena, autor, ato, ato respondido opcional, fato e máscaras de ouvintes, descobertas anteriores e sinais interpretados como mentira desse autor. Devolve referência da mentira, faixa da resposta, novos descobridores, fluxos, sorteios e `[pessoa desfecho importânciaSeDescoberta confiança ressentimento sinceridade previsibilidade]`. Os desfechos são detecção, manutenção, crença ou dúvida. Os últimos quatro campos são variações assinadas.

### Consequências sociais

[Reaction](<../../kernels/src/impact/mod.rs>) recebe cena, autor, ato, faixa opcional e `[pessoa perspectiva tomLido]`. A resposta inclui faixa realizada, máscara de ofensores, importâncias, valências percebidas e valências do tom original em pares com o ID, tabela de alterações e elenco final. O cálculo distingue o autor, o destinatário e as testemunhas. Os efeitos que atingem o mesmo campo se acumulam. A primeira ocorrência fixa a ordem de aplicação. Uma surpresa positiva também afeta a previsibilidade. Um eixo de relação pode mudar no máximo 1.500 unidades por ato.

[Changes](<../../kernels/src/changes.rs>) recebe cena e `[classe pessoa alvo campo variação]`, até 2.048 alterações de magnitude até 100.000. As classes de 0 a 3 são emoção, eixo da relação, impulso e percepção. Um alvo é obrigatório para eixos, percepções e impulsos dirigidos. Devolve alterações reduzidas e elenco. Aplicar a primeira variação de percepção cria uma perspectiva a partir do vínculo que existe naquele ponto.

### Registros privados e compromissos

[Chronicle](<../../kernels/src/chronicle/mod.rs>) usa o elenco já afetado pela avaliação. A GPU separa o que aconteceu, o que chegou a cada pessoa e o que ela aceitou como verdadeiro.

- **Remember** recebe cena, autor, ato, faixa opcional, ofensores, máscara opcional de quem acreditou, `[pessoa perspectiva]` e `[pessoa importância]`. O autor já possui percepção direta. A lista inclui apenas outros presentes. Uma história contada exige que o narrador ainda tenha os detalhes. Um ouvinte direto pode receber a versão, enquanto uma testemunha com memória direta íntegra conserva a própria observação.
- A resposta contém o novo fato, as alterações de confiança, até 12 registros conhecidos pelo narrador e os dados da cena a partir da máscara dos presentes. A referência vem primeiro na seleção. Importância e recência decidem as outras vagas. Os registros selecionados saem em ordem de fato. O efeito de um segredo histórico pode ocorrer uma única vez no destinatário. A promessa aceita é copiada para as duas partes, desde que ambas tenham ouvido a troca necessária.
- **Versions** recebe até 128 afirmações `[origem versão informante instante ofensores força]`. A origem ausente também representa uma única fonte. Repetições competem com o registro anterior da mesma origem. Ordenam-se as duas melhores versões por apoio acumulado com até quatro fontes independentes cada. Aceitar exige apoio de pelo menos 3.000 e vantagem de pelo menos 1.000. Para cada entrada a GPU publica aceite, ofensores, força e a lista de afirmações retidas.

### Mudança de cena

[Interval](<../../kernels/src/interval/mod.rs>) e [Reunion](<../../kernels/src/reunion/mod.rs>) compartilham a representação de campanha. Ela começa com `sementeDoElenco próximaFatia próximoFato`, seguidos pelos dados a partir da máscara do elenco completo. Os campos temporários ficam em estado de repouso. A numeração de fatos segue o maior ID anterior à compactação, respeitando a reserva da cena.

- **Interlude** recebe semente do elenco, máscara de participantes, cena com os ausentes restaurados, horas e até 256 máscaras dos grupos que ficaram juntos. Só os participantes têm posição física a validar. IDs da campanha vão de zero a sete sem lacunas. A GPU computa apenas dias inteiros, encerra promessas vencidas e preserva a consolidação dos traços. Um vínculo forte pode gerar saudade durante a separação. Cada rotina de decaimento para ao alcançar o ponto em que a variação inteira desaparece.
- Cada pessoa conserva até 50 lembranças de importância a partir de 6.000. Em empate vence o fato mais recente. Depois de pelo menos um dia, fidelidade inferior a 3.000 elimina detalhes e evidências da cópia. Uma varredura regressiva preserva fatos históricos, fatos referidos por lembranças, evidências e compromissos e as referências anteriores necessárias para explicá-los.
- **Resume** recebe semente da cena, máscara dos escolhidos, abertura ativa com os sete campos de localização e controle de `Cast`, oito trios `estadoDoDia x y` por ID absoluto e a campanha. O jogador precisa participar caso definido. Posições explícitas devem ser livres e distintas. Apenas os presentes consomem sorteios de abertura. O resultado contém a lista de sorteios, a nova cena e os dados dos ausentes, com as máscaras e identidades preservadas. A lista de fatos fica somente na cena.
- **Adjourn** recebe a semente do elenco, os dois blocos de estado com tamanho tal como `Journal` os publica, as horas e os grupos de `Interlude`. A [união dos grupos](<../../kernels/src/interval/groups.rs>) usa uma região separada na memória da GPU. Ela reúne as fichas, preserva a ordem por ID, rejeita donos indevidos e mantém fatos, dívidas, respostas e trajetos exclusivamente no bloco de cena. A saída é a mesma campanha de `Interlude`.
- **Recast** recebe os argumentos de `Resume`. Depois dos sorteios de abertura vêm os dois grupos com tamanho, prontos para a próxima chamada. O segundo grupo tem tamanho zero quando não há ausentes. Só os escolhidos participam dos sorteios de colocação.
- **Series** usa o formato de `Journal` com opção zero. No lugar da receita de geração recebe os argumentos de `Recast`. Abre o subconjunto da campanha, monta o diário e processa a sequência de comandos na mesma alocação de GPU. As entradas posteriores usam `Journal` com opção um.

### Decisão do autor

A decisão em quatro operações preserva a ordem de geração do protótipo. Apenas a última consome um sorteio. Cada operação lê a cena e o ID do autor. Os resultados intermediários contêm informação privada.

1. [Insight](<../../kernels/src/insight/mod.rs>) devolve oito máscaras de destinatários em ordem de voz normal, grito necessário, distância até três, adjacência, visibilidade além do vizinho, privacidade, cumprimento anterior e acusação recebida. Seguem cinco campos de intenção (`origem alvo validade indício estratégia`) e onze de mediação (`fato fonte destinatário tensão relação oportunidade segurança autocontrole ajuste possíveis pausa`). Uma origem ou um fato ausente desativa a respectiva intenção. A lista prossegue com a máscara de ofertas e um registro por interlocutor, por ID, terminando pelo grupo. Cada registro traz ID, máscara de pedidos e nove listas de pares de assunto. A primeira lista é a geral. As demais correspondem aos atos 1, 2, 3, 4, 5, 6, 9 e 10.
2. [Candidates](<../../kernels/src/menu/mod.rs>) recebe essa saída. Cada tarefa expande as opções de um ato, interlocutor ou dívida. A soma de tamanhos determina as posições de publicação. A saída é uma tabela com os onze campos do ato e a indicação de resposta a obrigação. Duas ocorrências do mesmo ato podem ter pontuações diferentes.
3. [Utility](<../../kernels/src/utility/mod.rs>) recebe os primeiros 24 campos de `Insight` e até 1.536 candidatos. Publica `[alvo reputação cooperação intimidade [fato]]` com base nos últimos 18 episódios detalhados. Para cada candidato devolve a soma assinada, as 14 parcelas na ordem de [explainUtility](<../../packages/engine/src/decision/utility.ts>), a intensidade da necessidade física, o episódio motivador, a raiz do relato e as quantidades de destinatários e de informados.
4. [Verdict](<../../kernels/src/verdict/mod.rs>) recebe de um a 1.536 candidatos com a pontuação assinada após o campo de resposta. A redução ordena primeiro pela maior nota, depois pelo menor índice. Após cada vitória, exclui todas as ocorrências dos mesmos onze campos do ato. Até cinco opções distintas participam do sorteio ponderado, com ajuste pelo autocontrole efetivo. A resposta traz fluxos, sorteio, índice escolhido, quantidade de opções de toque, quantas dessas são agressivas e `[índice nota peso]` dos finalistas. Os índices começam em zero.

Listas intermediárias também precisam caber no limite total da operação. Um excesso causa recusa da chamada. Truncar candidatos mudaria os pesos e o andamento do fluxo aleatório.

### Destino e passagem de um tick

[Heading](<../../kernels/src/direction/mod.rs>) lê a cena anterior à avaliação, o autor, o ato, a máscara dos ouvintes diretos e até oito pares `[destinatário valênciaReal]`. Devolve modalidade (0 permanecer, 1 novo objetivo, 2 cancelar saída), célula de destino, indicador de aproximação em particular, máscara dos que estão saindo, duração, interessados e mentirosos. Em seguida vêm os deslocamentos, dez tendências do autor e as evidências de traços atualizadas desse autor. Uma nova meta conserva o esforço já realizado. A tentativa reservada exige confiança de pelo menos 6.500, segredo conhecido em detalhe, uma rota curta e um único ouvinte direto ao sussurrar.

[Tick](<../../kernels/src/march/mod.rs>) consome o contexto de cena, os doze campos de controle, fluxos já iniciados, modo e intervenções, máscara, elenco, obrigações, respostas e deslocamentos. Os últimos campos são silêncio, interessados e mentirosos. As outras tabelas ficam com o chamador. A caminhada segue a ordem de ID. Depois do movimento, cada pessoa avalia sua presença física, suas emoções e seus objetivos. O cálculo de percepção lê o conjunto atualizado. O vencimento de obrigações precede as saídas. Uma resposta pendente só sobrevive enquanto houver a respectiva obrigação após uma liquidação.

O resultado do tick começa pelos 33 campos de sorteios, contexto de luz e clima, sorteios e sinais nos formatos de `Pulse`. Seguem eventos de alteração `0 pessoa fato [alteração]` ou saída `1 pessoa célula`, o próximo tick, os presentes depois das saídas, os que estão saindo, as metas atingidas e o motivo de encerramento caso a ação termine agora. A lista de pessoas usa a máscara de **entrada**. Quem saiu já está em estado de campanha. As últimas tabelas são deslocamentos restantes, obrigações e respostas. O encerramento da cena é avaliado ao término dos ticks da ação.

## Cena integrada e perspectiva

[Begin](<../../kernels/src/floor/input.rs>) acrescenta à resposta de `Enter` o próximo número de sorteio, os 32 valores internos dos fluxos e a lista privada de oportunidades. Cada oportunidade reúne pessoa, urgência, abertura, pausa, familiaridade, risco, hierarquia e motivo. Os motivos 0 a 4 identificam pessoa saindo, pontuação insuficiente, escolha, derrota no sorteio ou prioridade de um pedido manual. Uma pessoa que já aguardava uma ação continua a partir da escolha anterior.

[Play e Witness](<../../kernels/src/play/mod.rs>) compartilham o [protocolo de cena residente](<../architecture/adr/0091-resident-scene.md>). Um lote comporta de uma a oito cenas. Cada uma tem 524.288 palavras de 32 bits, com até 65.534 campos de entrada e 131.052 de saída, incluindo todos os contadores da resposta. A memória privada começa na palavra 196.608. A GPU pode executar de uma a 64 entradas por cena, cada qual com sua própria duração em ticks.

### Entrada

Enviar opção, quantidade de entradas, entradas na ordem de aplicação e um estado. Cada entrada traz seu tamanho em palavras, seguido do conteúdo aceito por `Enter`. O estado contém dois grupos com tamanho explícito em palavras.

1. Cena ativa no formato do [registro social](<#registro-social-compartilhado>). Os fluxos usam a opção de continuação 1 e todas as 33 palavras do último corte.
2. Elenco ausente, começando na máscara de pessoas e incluindo todas as tabelas. Fatos, obrigações, respostas e caminhadas têm contagem zero nessa parte. Sem ausentes, o tamanho do segundo grupo vale zero.

As duas máscaras são disjuntas. A saída de uma pessoa preserva o ID, os vínculos e as memórias da campanha. A operação descarta os estados transitórios da cena para quem já saiu.

### Abertura pela semente

`Prologue` recebe as opções, a quantidade e as entradas de `Play`. No lugar dos dois grupos de estado, recebe diretamente os argumentos de `Create`, sem comprimento adicional. A GPU prepara a cena e aplica o roteiro sobre a mesma alocação. A área de criação tem 32.768 palavras e sua resposta se sobrepõe à entrada das operações seguintes. O controlador copia os dados vivos antes de emitir a próxima ordem e verifica as bordas de cada formato.

A resposta de `Prologue` contém, nesta ordem, a lista de sorteios iniciais se a opção 1 estiver ativa, o pacote da cena de abertura se a opção 4 estiver ativa e a saída completa de `Play`. Uma falha em qualquer fase descarta inclusive os dados de geração.

### Saída de Play

A opção é a soma dos valores 1, 2 e 4 desejados. Zero conserva somente o resumo de cada passo e o estado final. A resposta inicia pela quantidade de passos. Cada passo vem com seu tamanho em palavras, seguido de tick anterior, tick posterior, rota de `Enter`, espera e encerramento. Depois do resumo, na ordem dos bits, vêm os campos opcionais.

| Valor | Conteúdo |
| --- | --- |
| 1 | Lista de sorteios com 12 campos por registro e lista de eventos na ordem de ocorrência. Cada evento traz comprimento, código, tick e corpo. |
| 2 | Oportunidades de `Begin` e indicador de escolha. A escolha inclui autor, ato, total de candidatos, contadores de contato, reparação, mediação, pressão, progresso, histórico dirigido e finalistas com as 14 parcelas, utilidade e peso. |
| 4 | Estado completo após a entrada, no mesmo formato dos dois grupos de entrada. |

Ao fim da sequência, o estado completo sempre é publicado, inclusive com opção zero. Os eventos 0 a 6 representam ato resolvido, mudança de estado, pedido de representação, sinal percebido, saída de personagem, silêncio e fim de cena. Os [campos do ato](<../../kernels/src/play/events.rs>) preservam a interpretação particular de quem ouviu. A [passagem do tempo](<../../kernels/src/play/clock.rs>) registra sinais, prazos e partidas antes de avaliar o encerramento. O pedido de representação é um dado do mundo. Nenhum modelo gera texto ou muda o estado.

### Saída de Witness

A opção é o ID do observador de 0 a 7. A [projeção](<../../kernels/src/play/witness.rs>) percorre as mesmas decisões e emite a quantidade de passos e cada bloco com tamanho, tick anterior, lista contendo no máximo a oportunidade do observador, indicador e eventual escolha própria, e lista de atos percebidos por ele. Um ato percebido contém ID, perspectiva, causa da atenção, parceiro, tom lido, fato, tick e indicador de relato. Um relato retido pode acrescentar episódio, posição da crença e lista ordenada de fatos que serviram como evidência. O detector exige que o fato atual conste dessa lista.

A resposta projetada exclui o estado bruto. O chamador da API de baixo nível tem acesso ao pedido original no transporte. Ao atender um observador, entregar apenas os valores autorizados da resposta. O ID solicitado por si só não autentica esse observador.

### Diário de sessão

A operação `Journal` recebe origem, contagem, comandos com comprimento e os dados da origem. Origem zero usa a abertura de `Create` e admite de zero a 64 comandos. Origem um usa o estado confirmado de `Play` e admite de um a 64 comandos.

- Na abertura, o resultado começa pela lista de sorteios de criação e pelo marcador da cena inicial. Na continuação esse cabeçalho já está no diário.
- A seguir vêm a contagem e os passos no formato de `Play` com opção 1. Cada passo inclui mais duas palavras no final para o marcador. Seguem os dois grupos completos da cena final. Não há cópia integral do estado dentro de cada passo.
- A [GPU calcula o marcador](<../../kernels/src/play/journal.rs>) FNV-1a de 64 bits sobre as palavras do estado em ordem little-endian, incluindo o tamanho de cada grupo. Escreve metade baixa e depois alta. As posições na memória, a geometria do lote e os tempos de execução ficam de fora.

O [arquivo HCS1](<../../crates/engine/src/scene/archive.rs>) comporta até 16 MiB e 16.384 comandos, sujeitos aos limites dos estados e das tabelas. Todas as palavras têm 32 bits em ordem little-endian. Os campos aparecem na ordem abaixo.

1. Oito bytes ASCII `HCS1LE\r\n`, revisão das regras 1 e quantidade de palavras do corpo.
2. Receita com tamanho, sorteios da abertura e seu marcador.
3. Quantidade de passos e, para cada passo, comando com tamanho e resposta com tamanho. Os prefixos indicam quantas palavras vêm a seguir.
4. Comprimento total da cena final e seus dois grupos, cada um com seu tamanho.
5. FNV-1a de 64 bits do corpo do arquivo, itens 2 a 4, para detectar danos acidentais de armazenamento. O leitor rejeita truncamento, excesso de bytes, versão desconhecida e contagens fora do limite antes de oferecer um resultado.

A receita de geração tem a quarta palavra igual a um. Uma receita para continuar uma campanha começa por `sementeDoElenco 147 1 0` e contém em seguida o argumento completo de `Recast`, inclusive a campanha. O leitor verifica se as duas ocorrências da semente do elenco coincidem. O novo arquivo reconstitui a cena a partir desse corte. O histórico anterior exige os diários anteriores.

Só a [reprodução](<../../crates/engine/src/scene/replay.rs>) entrega uma sessão confiável. Os marcadores não autenticam autoria ou origem. Um arquivo completo contém dados privados, inclusive versões diferentes do mesmo acontecimento.

### Confirmação e temporização

Uma recusa descarta os passos anteriores da mesma cena. Código 14 indica que um limite de espaço foi atingido. O chamador pode dividir a sequência em cortes menores, preservando participantes, fatos e obrigações. Uma entrada após um encerramento leva a `Time`. Um erro de fila, transporte ou supervisão invalida todas as linhas.

`Timing::gpu_ns` e `wall_us` são os maiores intervalos individuais. `launches` conta todos os lançamentos, inclusive os do controlador. `total_gpu_ns` e `total_wall_us` somam seus respectivos intervalos. Esses tempos excluem o carregamento do processo, a compilação de módulos e as cópias de controle. O tempo externo da chamada precisa ser medido em separado.

## Encontros no relógio da vila

As regras [Gather](<../../eval/native/home.txt>), [Window e Minutes](<../../eval/native/floor.txt>) e [Confer](<../../eval/native/play.txt>) preservam a diferença entre a agenda de moradores, a percepção de uma fala e o registro no arquivo. Os identificadores locais são índices do elenco em ordem crescente de morador. O personagem 1 de uma reunião de moradores 1 e 7 corresponde ao morador 7.

### Projeção, tempo e arquivo

- `Gather` recebe os parâmetros da agenda de `Visits`, o ID do encontro e o segundo absoluto. O resultado é `versão encontro lugar abertura atenção presentes elenco excedentes observadores autorizados`. Os últimos seis campos são máscaras de moradores. Até oito dos que prestam atenção entram no elenco. Quem ficou de fora continua na agenda.
- Um evento externo possui `segundo ID tipo morador valor`. Os tipos 0, 1 e 2 indicam chegada, urgência e cobrança. A urgência omite o morador. Somente a cobrança admite valor diferente de zero.
- `Window` recebe `agora segundosAcumulados ticks [aplicado] [recebido]`. Aceita até 128 eventos aplicados e 64 recebidos. Descarta repetições idênticas e rejeita conflitos de identidade ou um evento novo no passado. Ordena por segundo e ID. Devolve `início fim acumulado executados cancelados urgência [consumido] [restante]`. Cada tick ocupa cinco segundos. O intervalo exclui seu fim. Uma urgência cancela o tick em curso antes dos seus sorteios e ainda permite registrar os demais eventos no mesmo segundo.
- `Minutes` recebe a projeção, o próximo fato e a próxima notícia, o tick da decisão, o resultado de `Window` até os consumidos inclusive e a lista de eventos da cena no formato de `Play`. A resposta traz os dois próximos identificadores, `[fato]` e `[notícia]`. São acréscimos ao arquivo anterior. Cabe ao controlador guardar a sequência completa e mantê-la privada.

Um fato contém `ID classe instante consolidação autor participantes quantia contagem indicador termo valor origem fonte tick`. A classe distingue fala, ocorrência, observação e pagamento. A origem distingue ato, silêncio, saída e evento externo. Os cinco atributos opcionais compartilham os leitores da máscara de participantes e ficam visíveis no instante do fato. Uma notícia contém `ID fato morador perspectiva instante`. O registro de um ato inclui somente participantes que o perceberam na emissão. Uma cobrança inclui apenas o morador cobrado.

### Decidir e retomar

[Confer](<../../kernels/src/play/meeting.rs>) aceita `modo quantidade comandos cena continuação`. Os comandos e os dois grupos da cena vêm com os tamanhos de `Play`. A continuação tem a projeção de `Gather` seguida de `agora acumulado próximoFato próximaNotícia vencimento rota ticks interessados mentiram [aplicado] [recebido]`. Sem decisão pendente, o vencimento é o instante atual e os quatro campos seguintes são zero.

| Modo | Execução |
| --- | --- |
| 0 | Decide, registra o que foi emitido e avança a duração disponível em cada passo. |
| 1 | Na última decisão guarda a rota, a duração e os grupos afetados para continuar antes do primeiro tick. Uma espera continua sem tempo pendente. |
| 2 | Recebe apenas um comando de uma palavra com código 6. Consome a decisão pendente sem sortear outro ato ou refazer as suas notificações. |

O resultado começa com a contagem e os blocos de `Play` com opção 1, cada um estendido com três campos do plano nominal (ticks, interessados e mentirosos), a janela até os eventos consumidos e a resposta de `Minutes`. O comprimento do bloco inclui a extensão. Ao final seguem os dois grupos da cena e a continuação, com as filas atualizadas. O processamento de cada cena ocorre na mesma alocação de dispositivo. A retomada usa um novo lote e exige o último estado confirmado da cena e da continuação.

## Primeiro mês de dois lares

[Month](<../../kernels/src/month/mod.rs>) é o experimento de [LAR-07](<../../scripts/eval/village-first-month.ts>). Usa oito moradores na fundação, um contrato de locação, um empréstimo, o trabalho e o convite do dia seguinte ao vencimento. Recebe `1 opções chaveBaixa chaveAlta aluguel salário modo comprimento prefixo`. O aluguel e o salário vão de 1 a 10.000. O valor do empréstimo inicial é igual ao aluguel. O credor começa com o valor do empréstimo mais o salário. A chave controla as escolhas espontâneas. O encontro conserva as sementes históricas do elenco e da cena.

| Campo | Valores |
| --- | --- |
| Opções | Somar 1 para atrasar o salário até o segundo seguinte ao vencimento, 2 para corrigir a fala, 4 para inverter a inserção de eventos e ofertas, 8 para a grade cronológica em vez da fila e 16 para escolhas espontâneas. |
| Modo 0 | Fechar os 16 instantes até o segundo 1.295.999, inclusive. |
| Modo 1 | Executar o mês inteiro até o segundo 2.592.000. |
| Modo 2 | Simular uma falha antes da cobrança do dia 15. A operação devolve `Rejected` e nenhum resultado. |
| Modo 3 | Refazer o primeiro trecho. Aceitar a continuação somente se as palavras desse trecho coincidirem exatamente com o prefixo recebido. |

O prefixo só acompanha o modo 3 e tem até 8.192 palavras. Os demais modos trazem comprimento zero. O limite por lote é de oito meses com 2 MiB por linha e uma fila privada para seis módulos. O controlador executa `Housing`, `Ledger`, `Routine`, `Gather`, `Create`, `Adjourn` e `Recast`. As regras escalares usam a primeira thread de cada bloco selecionado. Nas regras cooperativas, todas as threads do bloco entram nas barreiras. Cada controlador tem uma lista própria de módulos permitidos.

### Resposta privada e diário HCM1

Cada trecho começa por 22 palavras. O comprimento inclui o cabeçalho.

```text
trecho instante saldoInquilino saldoCredor principal atrasos pendências
ajuda pediu aceitou consentimento encontro dias instantes recibos comprimento
chaveBaixa chaveAlta aluguel salário salárioAtrasado espontâneo
```

- O trecho 1 inclui a resposta de `Housing` com comprimento, os recibos de abertura e os blocos dos 16 instantes. Consentimento 2 significa ainda desconhecido. Os valores 0 e 1 representam recusa e aceitação.
- O trecho 2 inclui os 18 instantes seguintes, o próximo sorteio de conferência, o grupo de `Gather` com comprimento, duas listas de sorteios da cena e a lista de pedidos completos de `Confer`, cada pedido com comprimento. Quando o encontro não ocorreu, os quatro grupos têm contagem zero. Cada sorteio da vila registra propósito, valor escolhido, palavra e tentativa.
- Cada bloco de instante tem comprimento, segundo, dois saldos, dívida, atrasos, pendências, tabela de eventos com ID e fase, sorteios, planos individuais com comprimento e recibos. Cada recibo financeiro guarda o instante e sete campos da operação. A aplicação da ajuda pode preceder a cobrança. A consulta dos recibos do mesmo instante usa a ordem dos IDs.
- Cada plano começa pelo morador e os sete tempos de `Routine`. O plano do inquilino inclui também os cinco campos financeiros e as transferências pendentes. Segue uma janela de decisão com alternativas e recusas.
- Quando há encontro, o controlador fornece dois pedidos independentes. O primeiro contém a conversa com ou sem a correção. O segundo parte da mesma abertura e recebe uma urgência sete segundos após a primeira fala. A biblioteca encaminha os pedidos para a GPU em lotes de até oito, usando o mesmo bloco do calendário. O resultado de cada pedido conserva os fatos e as notícias privadas.

[HCM1](<../../crates/engine/src/scene/month/disk.rs>) guarda oito bytes ASCII `HCM1LE\r\n`, versão 1 e o comprimento do corpo em palavras. O corpo tem opções, as duas palavras da chave, aluguel e salário, o calendário com comprimento, a contagem de encontros e a resposta completa de cada `Confer` com comprimento. O arquivo termina com FNV-1a de 64 bits sobre o corpo para detectar dano de armazenamento. O limite inclui o envelope e vale `(Mode::Month.values() + 2 × Mode::Play.values() + 32) × 4` bytes. A ordem é little-endian.

A abertura verifica estrutura e limites. Só a reexecução na GPU autoriza publicar uma revisão. Para um arquivo integral, a nova resposta deve reproduzir o calendário, os encontros e as notícias inteiros. Para o corte, a exigência vale até o vencimento inclusive. O diário contém informações privadas. O proprietário decide quais dados um consumidor pode receber.
