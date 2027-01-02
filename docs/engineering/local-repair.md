# Mercado de reparos · OFC-02

## Plano antes da implementação

A prova parte do [mercado dos lares](<household-market.md>) com 100 pessoas, ferramentas e saldos da formação. A regra de reparos é de GPU e o motor mantém os livros privados. O jogo não informa profissão, cliente, prestador, oferta vencedora ou pagamento. O coordenador recebe os movimentos contábeis e as entregas para conservar a origem das notícias posteriores. O foco do jogo não muda a operação.

1. **T1 · Uso e renda.** Reservar o primeiro dia para uma demonstração e dois exercícios reais de [OFC-01](<repair-practice.md>). Comparar no segundo dia três jornadas com dezesseis ciclos e com um ciclo. Medir uso acumulado, desgaste, pedidos, ofertas, segundos trabalhados e ganho líquido. Com alternativa melhor para os dois prestadores, exigir pedidos sem aceitação e livros intactos. Continuar por mais dias e conferir clientes de lares diferentes e consumo explicado de tempo, insumos e dinheiro.
2. **T2 · Informação e concorrência.** No mesmo corte com dois clientes, comparar um prestador, dois com a segunda oferta ainda privada e dois com ambos os anúncios entregues. Conferir o que chega ao comprador, preço, espera, repartição de clientes e ociosidade. A oferta não divulgada não pode mudar o preço conhecido nem a escolha.
3. **T3 · Leitura do histórico.** Aplicar dois mínimos de entregas ao mesmo período, exigir classificações diferentes, avançar o mesmo corte com e sem as consultas e comparar a continuação integral. Recusar identificadores trocados, janela impossível, débito sem crédito, publicação parcial e quadros malformados.

O teste de host primeiro deve detectar a ausência da API e do programa HCS1 de reparo. Os quadros gravados conferem o transporte, sem implementar os cálculos de domínio na CPU. O teste do coletor deve localizar a ausência do plano e a troca de qualquer biblioteca da operação. A prova física depende da revisão dupla do programa e da medição supervisionada no perfil Metal.

## Contrato do coordenador

O [módulo de reparos](<../../crates/engine/src/repair.rs>) usa a mesma vila de [VIV-04](<../../crates/engine/examples/check_households/map.rs>). O coordenador conserva todos os dados abaixo em armazenamento privado. Entregas e observações públicas exigem seus respectivos controles de acesso. O motor ainda não avalia a credibilidade de uma recomendação neste programa.

1. `Guild::open(market)` aceita uma formação nova. A agenda conserva a aptidão e a emissão de ferramenta da formação CAL-01 por titular. Não há lista de profissionais na entrada.
2. `guild.reserve(gpu, terms, block)` abre o dia de trabalho, produção e ofertas de alimento. `Counter::pending` fornece a mesma custódia e os mesmos bilhetes de VIV-04. O coordenador pode guardar o corte ou cloná-lo antes da resposta.
3. `counter.close(gpu, response, policy, block)` devolve a próxima `Guild`, o `Day` com as contas de alimento e o `Round` de reparos. Uma recusa invalida toda a continuação candidata. O próximo dia parte de `guild.market()`, incluindo os efeitos da oficina. O `Day` contém as operações de alimento antes do gasto da oficina. Não somar os dois saldos como se fossem contas distintas.
4. `guild.before_training()` conserva o fechamento alimentar do primeiro dia antes da aula, para conciliar o mercado daquele dia. `guild.training()` informa instrutor e exercícios. `guild.history()` registra todos os períodos. Na leitura de especialização `guild.classify(gpu, intervalo, mínimo, block)`, o primeiro dia tem índice zero e o fim é exclusivo. Cada leitura recebe de 1 a 30 dias e mínimo de 1 a 60 entregas. Somente o histórico de entregas é projetado. O rótulo não entra na requisição do próximo mercado.

A [regra de GPU](<../../kernels/src/society/repair.rs>) usa HCS1, programa 24. A entrada diária ocupa 1.212 palavras e o resultado, 441. A CPU transporta a posição canônica dos titulares e os dados originais de calendário, uso, caixa, desgaste e aptidão. O [leitor](<../../crates/engine/src/repair/wire.rs>) confere as referências, os horários, a correspondência de cada oferta, o uso conservado e o débito e crédito de cada entrega. As decisões e a classificação são exclusivas da GPU.

## Hipóteses, unidades e limites

O primeiro dia é reservado ao ensino. Entre moradores com ferramenta, trajeto cabível e sem jornada de produção naquele dia, o programa seleciona quem tem maior aptidão de reparo para mostrar dois gestos e as duas próximas pessoas para assistir, com desempate por ID. O método e a disponibilidade inicial dessa demonstração são hipóteses de formação. O demonstrador não recebe autorização para atender. A [aula](<../../crates/engine/src/repair/school.rs>) usa um diário de evidência próprio, em ramo local 1 com a semente da vila. O encontro começa no segundo 22.500 e dura um segundo. Cada aluno recebe aviso direto no seu registro de memória. A regra de OFC-01 exige o resgate da lembrança e uma prática correta de 20 segundos. Os dois exercícios sucessivos consomem dois insumos da oficina. A formação exige três participantes disponíveis e dois insumos. A falta de um desses requisitos impede abrir este perfil.

A partir do segundo dia, cada ferramenta acumula segundos de uso produtivo desde a emissão ou o último reparo. Conserva o desgaste de CAL-01 acrescido do uso de VIV-04, a 2.000 pontos por hora com resto e teto de 10.000. Para solicitar manutenção são necessários 1.800 segundos de uso e 1.000 pontos de desgaste. Com isso o desgaste inicial sozinho não gera uma entrega. Os dois prestadores não entram na fila de clientes. Necessidades sem atendimento continuam. O atendimento bem-sucedido restaura o objeto e reinicia a contagem. O [perfil de OFC-03](<local-quality.md>) mede a qualidade, a falha posterior e o preço do retrabalho e compara as recomendações para uma vaga diária.

O pátio usa os tempos dirigidos já confirmados pelo mapa. A janela reservada vai do segundo 21.600 ao 24.300 e exige até 900 segundos por trecho. A primeira refeição já acabou, a segunda começa no segundo 34.500. A realização do trabalho às 06h15 respeita essa janela, mesmo com espera e volta. A fome usa o déficit ao fim dos turnos e apenas a primeira refeição. A regra acrescenta 250 pontos por hora e retira até 1.200 quando a primeira refeição foi confirmada. A fome a partir de 1.000 pontos eleva a remuneração pretendida em uma moeda. O prestador pode trabalhar mesmo com fome. O serviço não o alimenta nem garante que o estoque dure até o dia seguinte.

A política determina de zero a dois postos, quantos deles podem anunciar e o rendimento alternativo por tarefa em moedas inteiras, de zero a 10.000. Quem está disponível e conhece pedidos compara a remuneração local com essa alternativa. O valor pedido é sete moedas mais o número de pedidos limitado a dois, mais o acréscimo por fome. Quando os dois podem anunciar e oferecer, a concorrência reduz a estimativa em três moedas. A proposta só é feita se superar a alternativa. A escolha de outra atividade não transfere moedas nem gera um salário fictício. Uma oferta privada pode deixar o proponente ocioso sem afetar a avaliação do comprador.

Os pedidos seguem a ordem dos IDs. Não há crédito para consertos neste recorte. Cada pessoa compara apenas os anúncios que cabem no caixa. Para a segunda chamada a espera adicional pelo mesmo prestador pesa três moedas na comparação. O primeiro posto desempata. Com dois clientes, o segundo espera 300 segundos se trocar de prestador ou 600 se ficar com o mesmo. A capacidade ofertada é de 600 segundos de trabalho ativo por prestador, com apenas uma bancada para todos e até dois atendimentos no dia. O período ocioso mede capacidade individual ofertada e não utilizada. As capacidades não são somáveis como tempo livre da bancada.

Cada conserto dura 300 segundos e passa por `Practice::execute`, com retorno de aprendizagem de 8.000 pontos, baixa de um insumo e nova revisão. A [ligação ao mercado](<../../crates/engine/src/households/service.rs>) confirma os saldos e a ferramenta via `Market::with_service`. A oficina fornece o material de seu estoque. Não há despesa monetária do prestador, logo sua renda líquida equivale ao crédito. A revisão do dia inclui os valores privados de uso antes da escolha, o caixa disponível, as propostas, a decisão de anúncio, o preço, a espera, a precisão potencial e os saldos depois de cada pagamento. Cada entrega se identifica pelo ramo do coordenador, dia, índice a partir de um e oficina. O índice é local ao dia.

## Reprodução prevista

A prova dirigida usa [check_repair](<../../crates/engine/examples/check_repair.rs>) e o [plano Metal](<../../scripts/metal/plans/repair.py>). Acesse uma revisão técnica limpa no perfil supervisionado e execute `bash scripts/metal/qualify.sh repair DIRETORIO_NOVO BASE` com destino externo. Não há substituto de CPU. A meta é conferir 114 despachos por largura e 357 linhas no conjunto de 64, 128 e 256. O limite por modo permanece em 450 segundos e por comando em 100 ms. A prova compara execução normal, instrumentada e com balanço. Ela inclui o manifesto de ferramenta, fontes, LLVM, símbolos e bibliotecas e os quatro quadros negativos de limite ou formato. Os valores seguintes são as condições prévias de aprovação.

| Comparação | Resultado exigido |
| --- | --- |
| Produção curta e regular no segundo dia | Um e dois pedidos, 300 e 600 segundos de serviço, 6 e 14 moedas líquidas |
| Alternativa de 20 moedas | Dois pedidos, nenhuma aceitação, sem baixa de material de serviço |
| Um anúncio e segunda oferta privada | Mesmas entregas e preços conhecidos, 600 segundos ociosos da segunda pessoa |
| Dois anúncios | Preço de 10 para 7, segunda espera de 600 para 300 segundos, um cliente por prestador |
| Mínimo de uma e de duas entregas nos dois primeiros dias | Dois e zero classificados, mesma continuação integral |
| Quatro dias no caminho de referência | Zero, duas, uma e duas entregas, com compradores de dois lares e saldo fechado em cada dia |

O [recibo de OFC-02](<../evaluation/poc/OFC-02.md>) apresenta os controles do M1. A comparação de quatro dias não certifica a validação de 30 dias ou o aceite do MVP.

## Verificação de desenvolvimento

Na base `fad27468`, os primeiros testes detectaram a ausência da API, do programa e do plano. Os controles do coletor reproduziram a falta de verificação de dez símbolos e o erro de diagnóstico quando faltava a chave de entrada. Três regressões do leitor aceitaram inicialmente um horário inicial deslocado em um segundo, a segunda entrega sem o intervalo de preparação da mesma pessoa e uma recusa apesar de o preço superar a alternativa. Os 24 testes dirigidos de reparo passaram após as correções.

No Linux, a verificação supervisionada aprovou 1.995 testes do workspace, sem falhas ou casos ignorados, além de formatação, Clippy e grafo. A memória disponível mínima amostrada foi 14.305 MiB. A rotina de limpeza retirou 1.518 arquivos de compilação, totalizando 2.908.841.221 bytes. A cobertura local seguinte incluiu os arquivos novos na comparação com a base.

| Escopo | Linhas executadas | Ramos executados |
| --- | --- | --- |
| Host | 34.948 de 39.586 | 4.291 de 5.558 |
| Biblioteca principal | 23.299 de 25.794 | 2.683 de 3.444 |
| Linhas novas | 773 de 979 | — |

Passaram ainda 72 testes do coletor e 21 de integridade da ponte. No M1, as duas compilações independentes do programa 24 produziram LLVM, AIR e biblioteca idênticos, com 112 pontos de interrupção terminal, 180 leituras e 85 escritas voláteis. As [identidades de compilação](<../../kernels/metal/build.py>) permitem conferir o artefato. Essa etapa verificou a compilação sem executar a simulação.

A repetição final do Clippy com avisos como erros, incluindo todos os alvos da biblioteca, concluiu em 8,84 segundos. A memória disponível mínima foi 14.402 MiB. A limpeza retirou os 528 arquivos temporários dessa passagem, totalizando 55.959.388 bytes.
