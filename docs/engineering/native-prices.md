# Preços aprendidos por pessoa

## Plano de teste antes da implementação

O consumidor público `check_prices` roda o mesmo experimento nas larguras
64, 128 e 256. As previsões abaixo ficam congeladas antes de escrever o motor.

1. **T1, perspectivas.** Com o mesmo pão, caixa e acesso, comparar os
   intervalos de origem de 5 a 9 e de 1 a 1 moeda. Esperar lances 7 e 1.
   Repetir a consulta e trocar a ordem das pessoas. Conferir ausência de
   informação, primeira cotação percebida e os efeitos isolados de urgência,
   viagem, limite de caixa, custo e escassez.
2. **T2, evidência.** Distinguir anúncio a 5, falta de acordo, loja fechada,
   aceite preliminar, reserva e pagamento a 4. Só o recibo de pagamento
   confirmado deve atualizar a estimativa de 700 para 625, com taxa de
   2.500 pontos-base. Conferir a ampliação e o piso da incerteza, a perda
   de confiança e a conservação da lembrança ao avançar o relógio.
3. **T3, controle.** Repetir duas vendas independentes com o mesmo mapa,
   perfis e disponibilidade. Contar recusas, amplitude dos lances e refeições.
   Com preço fixo a 5 prever duas refeições. Com preço adaptativo prever
   uma, após fechar a 4 pelo ponto médio inferior. Conferir dinheiro,
   mercadoria e fome após reservar, pagar, retirar e consumir.
4. **Limites.** Recusar tempo fechado, taxa ou preço fora de faixa,
   identidade, mandato, local ou recibo incompatível e pagamento repetido.
   Preservar o estado anterior em caso de falha.
5. **Transporte.** Testar offline os códigos, os limites e a integridade
   dos registros privados. Negar respostas truncadas ou desconhecidas.

## Uma chave por perspectiva

A [API Rust](<../../crates/engine/src/prices.rs>) guarda apenas as combinações de pessoa, produto e mercado que o coordenador abrir. O titular identifica a própria conta. O produto, por exemplo pão, continua o mesmo entre lotes. O mercado é um lugar conhecido no mapa. O coordenador mantém cada registro privado e entrega somente percepções e mandatos autorizados daquela história. Os métodos de inspeção leem a última resposta da GPU sem mudar o instante.

O [programa 9 de HCS1](<../../kernels/src/society/prices.rs>) recebe 27 palavras do corte anterior e 19 do próximo comando. Um único escritor produz as 27 palavras seguintes. O instante em segundos precisa aumentar a cada comando. O coordenador reúne os sinais de cada chave em ordem causal. O ensaio admite uma transição por segundo e chave. A recusa do comando conserva o corte anterior.

| Sinal | Efeito na expectativa privada |
| --- | --- |
| `Origin` | Inicializa com o ponto médio inferior do intervalo em centésimos. A incerteza inicial é a meia largura arredondada para cima, respeitando o piso do perfil. A confiança começa em 5.000 pontos-base. |
| `Notice` | Durante o atendimento, registra a cotação percebida e o segundo. Para quem ainda desconhece o produto, inicia a estimativa nesse valor, com incerteza de 100 centésimos ou o piso superior e confiança de 2.500. |
| `Bid` | Sem informação retorna `Unknown`. Sem estoque ou sem cruzamento retorna `NoDeal` e amplia a incerteza em 100 centésimos até 1.400. Um par compatível recebe termos provisórios em `Agreed`. |
| `Payment` | Confere o pagamento no livro. O resultado `Realized` atualiza a estimativa, reduz a incerteza à metade truncada até o piso e restaura a confiança a 10.000. |
| `Wait` | Encerra a tentativa atual e avança o relógio da lembrança. |

A abertura inclui o primeiro segundo e exclui o instante de fechamento para iniciar uma negociação. Fora da janela, uma visita ou lance produz `Closed` e mantém a última observação. A confiança perde um ponto-base por segundo decorrido até zero. O último preço realizado, seu instante, o lote, a revisão e o ID de pagamento continuam disponíveis mesmo depois de outro anúncio ou da perda de confiança.

## Preço e autorização

Os limites seguem o [mercado local](<village-market.md>) de 1 a 14 moedas inteiras por porção. A estimativa `m` e a incerteza permanecem em centésimos. Para um pagamento confirmado de `p` moedas, a atualização usa `m + trunc((100 × p − m) × aprendizado / 10000)`. A taxa admite de zero a 10.000. O produto assinado cabe em 32 bits. Uma variação negativa trunca em direção a zero.

O controle fixo usa o preço anunciado como limite de compra. Na política adaptativa, a GPU soma à estimativa um centésimo a cada 50 pontos-base de urgência, desconta um por segundo previsto de viagem e limita o resultado a 0..1.400. A divisão inteira por 100 fornece o lance. Ambos os controles aplicam o menor teto entre saldo livre e mandato de gasto. O caixa livre desconta bloqueios anteriores. O vendedor pede o custo unitário acrescido de uma moeda pela última porção, até 14.

Para um par compatível, o controle fixo exige que o preço publicado caiba nos dois limites. A regra adaptativa usa o [ponto médio inferior](<../../kernels/src/market/clearing.rs>) de um par. A nova oferta leva a revisão seguinte. Um lançamento só pode usar o termo escolhido pelo coordenador para aquele lote. Cada tentativa representa uma negociação bilateral. A extensão mantém a prioridade e o desempate existentes no livro responsável pela disputa física. Ela não realiza um leilão simultâneo entre vários vendedores.

## Da proposta à lembrança

O coordenador entrega a oferta acordada ao [objetivo de refeição](<native-goals.md>) e abre um único [livro ativo](<native-pickup.md>) por conjunto de contas. A permissão de serviço, a reserva e a liquidação passam pelas verificações usuais desse livro, inclusive titular, estoque, saldo e prazo. A oferta acordada por si só não movimenta dinheiro ou pão. Apenas o livro efetua as transferências.

O pagamento deve ser o próximo sinal da chave depois do acordo. A GPU exige o mesmo titular e os oito campos da oferta, o vínculo com uma reserva posterior ao acordo, o resultado aplicado e a coincidência entre o segundo do pagamento e o corte do livro. Um novo sinal substitui a tentativa. O aprendizado refere-se ao fato econômico confirmado no pagamento. Eventuais estornos posteriores continuam registrados no livro. A refeição exige a concessão da agenda, a retirada e a operação de consumo.

O diário privado `HCE1` registra a chave, o perfil e os comandos originais em ordem de bytes menos significativos primeiro. Oito bytes de assinatura de formato e oito de soma de verificação protegem o enquadramento. A parte lógica admite até 79 comandos de 19 palavras mais a abertura de cinco palavras, dentro do orçamento de 1.517 palavras. Esgotar o espaço produz `Capacity`. Ao reabrir, cada comando volta à GPU. O coordenador protege a autenticidade da origem, o vínculo entre produto e lote, as contas, as permissões de acesso e o isolamento dos ramos. A soma de verificação detecta danos acidentais.

## Receita da comparação

O [consumidor](<../../crates/engine/examples/check_prices.rs>) repete a mesma abertura para as duas políticas. Cada comprador tem oito moedas e fome de 8.000 pontos com resto 17. Cada ensaio independente tem um pão, um vendedor com dez moedas e custo unitário de uma moeda. A semente da agenda é 91, a loja fica no lugar 1 e anuncia cinco moedas. Os dois intervalos de origem são 500..900 e 100..100 centésimos. A urgência adicional e a viagem valem zero.

O vetor de controle informa, na ordem, recusas sem acordo, amplitude entre os lances em moedas, porções consumidas, soma dos caixas e total de porções em todos os estados. A amplitude é a diferença absoluta entre os dois limites de compra. As somas acumulam as duas aberturas independentes de cada política. A ausência de consumo ou o bloqueio de dinheiro nunca reduz a contagem de recursos. O tamanho da amostra serve para identificar o efeito da informação. A convergência de preços ao longo de muitas rodadas permanece em aberto.
