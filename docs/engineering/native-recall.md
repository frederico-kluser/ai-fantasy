# Evocação privada por morador

## Plano de testes de FUT-05

1. **T1** · Criar dois episódios a partir dos recibos confirmados de uma biografia. A dívida recebida nove dias atrás deve marcar 7.900 pontos contra 2.300 da refeição atual. Mudar apenas o assunto para inverter a preferência. Conferir o corte anterior à refeição, as quatro pistas, o limite de resposta e a ausência de recibo de outro leitor.
2. **T2** · Ler a biografia e a memória dez vezes e comparar com um controle independente. Exigir igualdade dos episódios, da agenda, das decisões, dos sorteios, dos bytes da biografia e do próximo ato. Recusar limite inválido e recebimento duplicado sem alterar a memória.
3. **T3** · Confirmar que o autor é reconhecido no recebimento. Após perder o nome, recontar por duas causas confirmadas da pessoa. Recusar o reenvio da primeira causa e uma ação alheia. A lembrança deve ganhar recência e continuar sem nome. Conferir o fato técnico e a projeção histórica original.
4. **Regressão de privacidade** · Adulterar o nome com fidelidade 4.996 e cada detalhe com fidelidade 2.999 nos quadros de transporte. Recusar a resposta inteira, inclusive se a inconsistência aparecer já no recebimento. Conferir os valores exatos de fronteira e testar as pistas da pessoa e do lugar após os relatos.

## O que a pessoa recebeu

O coordenador de confiança cria uma [memória](<../../crates/engine/src/recall.rs>) por morador e ramo de [biografia](<native-biography.md>). Na revisão que entrega um recibo, o domínio fornece uma impressão com o evento, o assunto conhecido, o compromisso reconhecido, se houver, e o impacto assinado na meta da pessoa. As categorias V1 são dívida, refeição, trabalho e promessa. O identificador de compromisso pertence ao vocabulário da pessoa. O evento técnico nunca ocupa esse campo.

O [programa 5 de HCS1](<../../kernels/src/society/recall.rs>) procura um único recibo daquele evento, destinatário e revisão. Atribui um número local ao episódio pela ordem explícita de recebimento. Apenas os campos autorizados no recibo entram na memória. A pessoa pode reconhecer o ator e saber o valor, só um deles ou nenhum. A fonte é o ator reconhecido. O canal distingue experiência direta e relato. Uma percepção nova de um acontecimento já registrado requer um novo evento. Refusar a proposta preserva a cópia anterior.

O retorno de `receive` é uma [Perception](<../../crates/engine/src/resident.rs>) para a reação no instante da entrega. O número local identifica a recepção. O módulo fornece ganho, perda ou surpresa conforme o sinal do impacto inicial, a importância pelo valor absoluto e a fidelidade pelo recibo. O coordenador guarda a memória e todos os recibos técnicos.

## Quem pode ver uma lembrança

A única fonte da perspectiva privada corrente do jogo é a resposta autorizada de `Memory::inspect` no segundo atual. O coordenador de confiança escolhe a pessoa e o corte. Ele conserva sob sua guarda a sessão de `Book::reader`, que permite auditar o que a pessoa recebeu na época. Esse registro histórico pode conservar um nome que ela já esqueceu. O coordenador pode examinar uma projeção histórica autorizada e consultar as causas técnicas com `diagnostics`. Ele nunca encaminha esses campos ao jogo para completar a lembrança atual.

O exemplo confina a consulta à sessão histórica em `audit_receipts`. A função verifica a presença dos recibos e termina sem devolver os dados. Após os relatos, a pergunta corrente com o nome e o lugar perdidos precisa produzir a mesma resposta que uma pergunta com pessoa e lugar alheios. A pista esquecida também fica de fora da pontuação.

## Seleção para a decisão

Na consulta `inspect`, a GPU percorre os episódios em ordem local, ignora os futuros ou sem fidelidade, compara o assunto e a contraparte ainda reconhecida e verifica as pistas de lugar e compromisso disponíveis. A seleção considera diretamente cada posição até a de número 68 e ordena a resposta. A versão `CueV1` inclui o limite de episódios considerados.

| Parcela | Cálculo em pontos-base |
| --- | --- |
| Recência | Parte inteira de 864.000.000 dividida por 86.400 mais a idade em segundos desde a recepção ou o último relato confirmado |
| Importância | Valor absoluto do impacto, até 10.000 |
| Relevância | Parte inteira de 10.000 vezes a razão entre pistas coincidentes e pistas fornecidas. O assunto é obrigatório. Pessoa, compromisso e lugar são opcionais. |
| Nota | Soma das parcelas multiplicadas respectivamente por 2.000, 3.000 e 5.000, cada produto dividido por 10.000 com truncamento |

A maior nota vem primeiro. Empates favorecem o recebimento mais recente e depois o menor número local. O ensaio de decisão soma as notas das perdas e dos ganhos separadamente. Predomínio de perda propõe `Refuse`, de ganho propõe `Accept` e empate propõe `Ask`. Esse resultado orienta uma negociação. A publicação de uma fala, o contrato e o saldo seguem os respectivos domínios. A classificação não consome sorteios.

## Perda de detalhes e reforço

A [curva de episódios](<village-episodes.md>) parte sempre do recebimento. A meia-vida em segundos é `(1 + div(3649 × importância, 10000)) × 86400`. A fidelidade atual é a parte inteira do produto entre o pico e a meia-vida dividido pela soma da meia-vida e da idade do recibo. Abaixo de 5.000 o autor perde o nome. Abaixo de 3.000 desaparecem compromisso, valor e lugar. Em zero o episódio sai da consulta. O assunto geral e o impacto persistem enquanto houver lembrança.

A inspeção usa o corte solicitado. Uma consulta histórica mostra os dados disponíveis naquele instante. A decisão corrente usa o instante corrente. Apenas `recount` registra um reforço. O domínio vincula a proposta de relato a uma ação simulada já concedida à pessoa no último corte do relógio, posterior ao recebimento. A GPU verifica o ator, o prazo e a concessão, depois recusa a repetição do mesmo par de episódio e causa. O reforço altera a recência. A idade da precisão continua aumentando, inclusive após um relato.

Na recepção e na leitura, o decodificador recusa o quadro inteiro se houver nome abaixo de 5.000, detalhes abaixo de 3.000 ou fidelidade fora de 1 a 10.000. A GPU calcula a precisão e projeta os campos. A validação de formato impede publicar uma resposta incompatível com a precisão declarada.

## Capacidade e continuação

O [transporte](<../../crates/engine/src/recall/wire.rs>) separa três operações de uma linha cada. O registro transporta a seção HCB1 completa e os IDs já registrados. O limite de 68 episódios por morador admite até 1.508 palavras de entrada, inclusive a tentativa de excesso. O histórico admite 64 reforços por morador. A pergunta ocupa até 1.020 palavras e o relato até 1.116, incluindo as 16 decisões simultâneas do relógio. O espaço de resposta é independente. Cada consulta usa de uma a oito lembranças como limite e devolve até 113 palavras, incluindo o ato. O resultado pode ser vazio.

A memória fica vinculada ao número do ramo e à revisão aplicada. Use IDs inéditos de ramo. Para reconstruir o estado, o coordenador conserva as impressões e as propostas de relato na ordem em que foram aceitas, junto dos comandos do ramo. Ao reproduzir a biografia, reaplique essas entradas nos mesmos cortes. O HCB1 isolado conserva fatos e recibos. A interpretação privada exige também as entradas do domínio. Para manter e retomar as duas partes em conjunto, consulte [PersonalHistory e o arquivo HCL1](<native-biography.md#continuação-privada-de-viv-02>). A consulta dessa API restringe o morador ao instante corrente do seu ramo.

## Reprodução

Os [testes de transporte](<../../crates/engine/src/recall/tests.rs>) usam quadros fixos. Execute `cargo test --frozen -p hermeneutic-core --lib recall::`.

O [consumidor físico](<../../crates/engine/examples/check_recall.rs>) usa a semente 91 e duas visitas com recibos. A interpretação de dívida ou refeição vem da receita. O ensaio não lança um empréstimo nem altera o inventário. O [plano](<../../scripts/metal/plans/recall.py>) prevê 59 despachos por largura em 64, 128 e 256 threads. São nove chamadas ao relógio e 50 aos programas de biografia e memória. Na revisão limpa, sob supervisão do [perfil Metal](<native-metal.md#execução-local>), execute `bash scripts/metal/qualify.sh recall DIRETORIO_NOVO SHA_BASE` com destino externo à árvore e confira a coleta com `python3 -B scripts/metal/record.py recall DIRETORIO_NOVO`.
