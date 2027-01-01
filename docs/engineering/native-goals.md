# Objetivos, planos e tempo de viagem

## Plano de testes de FUT-07

1. **T1** · Comparar duas lojas na mesma partida. A mais barata fica a 720 segundos, com atendimento de 180. A outra fica a 300 segundos, com atendimento de 120. Estender apenas o fechamento da primeira de 600 para 900 segundos após a partida. Conferir troca, conclusão no limite, abertura tardia, desempate de rotas, repetição, inversão das tabelas e efeito da prudência.
2. **T2** · Planejar a ida para casa. Fechar a porta após a partida, conservar a fome e o tempo percorrido. Replanejar do local alcançado, conferir a reserva no atendimento seguinte e distinguir autorização, interrupção, mudança de preço e perda da reserva. Comparar o corte direto com uma pausa na agenda.
3. **T3** · Preservar a ida, retirar somente a volta e exigir espera até o prazo de necessidade. Conferir a descoberta de uma rota intransitável. Descartar método ou meios desconhecidos e acesso já negado.
4. **Limites** · Recusar identidade duplicada, corte divergente, tempo excedido, capacidade e evento alheio. Exercitar os quadros congelados offline e o consumidor físico nas larguras 64, 128 e 256.
5. **Saldo** · Falhar por perda de fundos durante a viagem. A consulta seguinte deve preservar o objetivo e excluir a compra. Na revisão posterior à espera, oferecer novo saldo e voltar a considerar a ação.

## O que a pessoa conhece

A [API Rust](<../../crates/engine/src/goals.rs>) separa a necessidade `Need`, o objetivo de conseguir uma refeição `Goal`, as alternativas, a proposta, cada passo tentado e o resultado. O coordenador guarda o material privado e fornece somente o que a pessoa conhece em `View`. O [kernel](<../../kernels/src/society/goals.rs>) vincula a [avaliação emocional](<native-appraisal.md>) ao mesmo ator e segundo. O saldo inicial representa o dinheiro que o ator acredita ter disponível. Somente o domínio de consumo pode reduzir a fome.

O método pode ser ir para casa, comprar, pedir ajuda ou terminar um turno para receber. A oportunidade de trabalhar representa o valor atribuído ao meio de conseguir comida. O salário futuro fica fora do saldo. O perfil local considera uma ação com uma viagem facultativa seguida de atendimento. O [planejamento anterior](<village-plans.md>) e o [custo de agenda](<../../kernels/src/goal/cost.rs>) orientam essa comparação. As referências de estudo são a [escolha de atividade do Egregoria](<https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/simulation/src/souls/human.rs#L190-L230>) e a [avaliação de ofertas do Citybound](<https://github.com/citybound/citybound/blob/817de551d2bc96c90d0b7c74af4872454f42b44c/cb_simulation/src/economy/market/mod.rs#L193-L228>).

Para cada linha enviada, [MAP-02](<native-geography.md>) calcula o caminho de custo mínimo no mapa privado, com durações positivas, direção e desempate pela sequência lexicográfica dos IDs de rota. O local atual admite o caminho vazio. A biblioteca anexa o resultado à linha. Só a recusa `Missing` por desconexão representa ausência de caminho. Referência ausente, duração excessiva e falha de transporte interrompem a operação.

A GPU descarta oportunidades quando faltam conhecimento do método, meios ou crença no acesso. Também exclui uma previsão invalidada pela própria experiência, uma rota impossível, saldo insuficiente, necessidade já atendida ou conclusão tardia. A avaliação privada registra o motivo de cada exclusão. A situação física de portas e estoques entra apenas na execução.

## Cotação de versão 1

Para cada oportunidade viável, a chegada soma o tempo da viagem ao segundo atual. O atendimento começa no maior entre a chegada e a abertura. O último segundo permitido para concluir o atendimento é o fechamento. A duração de serviço é estritamente positiva.

| Parcela em pontos | Hipótese do perfil |
| --- | --- |
| Benefício | Menor entre a fome atual e o benefício esperado |
| Compromisso | Adicional informado pela obrigação conhecida |
| Tempo | 3.600 pontos por hora, um por segundo de viagem, espera ou atendimento |
| Esforço | Custo conhecido em pontos |
| Preço | 100 pontos por unidade da moeda |
| Risco | `risco × (10000 + Reaction.goal) / 10000`, com truncamento inteiro |

Benefício, compromisso, esforço, preço e risco de entrada admitem 0 a 10.000. A prudência fica entre −1.000 e 1.000. A GPU soma benefício e compromisso, desconta os quatro custos em acumulador de 64 bits e exige utilidade representável em 32 bits com sinal. A espera vale zero e vence um empate com esse valor. Entre máximos positivos, vence o menor ID da alternativa. Consultas repetidas conservam a cotação e não consomem sorteios. O sorteio da execução pertence à [agenda](<native-agenda.md>) e permanece na resolução de cada tentativa.

## Execução e revisão

1. Entregue `Plan::event()` à agenda com os demais concorrentes do instante. O ID usa o objetivo único nos 32 bits superiores e a revisão nos inferiores. A viagem e a espera usam fase e recurso zero. O atendimento usa a fase 4 e o ID positivo da oferta como recurso exclusivo. A duração inclui a espera pela abertura. Ao pausar durante a viagem, mantenha o mesmo plano e o relógio pendente.
2. No vencimento, entregue a resolução exata a `Plan::execute`. `Evidence` traz a rede efetiva, o saldo pessoal confirmado, uma eventual interrupção e as condições observadas da oferta. Uma espera dispensa os dados de oferta. A [validação](<../../crates/engine/src/goals/execution.rs>) vincula o evento e o saldo da resposta ao pedido.
3. A GPU percorre as arestas propostas na ordem, conferindo ID, direção e duração no mapa real. A descoberta ocorre somente no vencimento do passo de viagem. Se o último trecho desapareceu, a posição fica no último ponto alcançado e o relógio conserva o tempo integral da tentativa. Uma rota alternativa disponível no mapa real exige nova proposta. Se o caminho existe e a porta está fechada, a pessoa fica à porta.
4. A cada tentativa a GPU confere concessão, interrupção, acesso, revisão, preço, lugar, horários, duração, disponibilidade e saldo. Uma reserva exigida precisa corresponder à pessoa, à oferta e ao ID do compromisso, com validade inclusiva até o fim do serviço. O coordenador versiona qualquer mudança de condições e mantém o vínculo entre a oferta e seu método. O [controle de compromissos](<../../kernels/src/plan/execution.rs>) inspira essa separação entre decidir e autorizar.
5. Uma chegada aceita emite `Outcome::Continue` com os mesmos termos e um evento novo para o atendimento. O atendimento local dispensa a travessia. O resultado `Authorized` inclui `Permit` com titular, objetivo, oferta, lugar, preço, revisão, janela, cotação, trajeto e evento confirmado. O responsável pelos recursos usa o ID da operação uma vez. A autorização preserva a fome e não transfere dinheiro ou estoque.

Em `Outcome::Replan`, use o objetivo devolvido e uma avaliação atualizada para comparar o restante. O histórico mantém a duração, o lugar alcançado, a concessão e o motivo percebido. A perda de rota invalida aquela alternativa na revisão conhecida da rede. Porta, termos, ausência de meios ou reserva inválida impedem reutilizar a mesma versão da oferta. A falta de fundos conserva o saldo descoberto. Uma atualização de saldo no fim da espera pode tornar a compra viável. Sem alternativa positiva, o relógio agenda uma revisão de necessidade em segundo estritamente futuro.

## Limites e reprodução

O [transporte](<../../crates/engine/src/goals/wire.rs>) usa HCS1, programa 7. Uma comparação recebe 16 palavras de controle, 16 por alternativa e quatro por tentativa anterior. A resposta tem seis palavras e sete por avaliação. A execução recebe 35 palavras fixas e cinco por trecho planejado ou observado. A resposta usa oito palavras. As datas da versão 1 ficam em segundos de 32 bits. O mapa de planejamento admite 16 lugares e 32 rotas. Há até 16 alternativas e 64 passos por objetivo. Uma viagem precisa de espaço também para o atendimento. Uma falha de capacidade preserva o corte anterior.

O coordenador é responsável pela autenticidade das fontes, do saldo e das concessões, pelo diário durável e pela atualização das necessidades corporais entre objetivos. A projeção conserva os pontos e o resto inicial durante as tentativas. O modelo de viagem só recebe informações no vencimento. O relógio de uma aplicação que precise de observação intermediária deve trabalhar com passos menores. Esta versão não procura sequências de serviços nem reserva recursos por conta própria.

Execute `cargo test --frozen -p hermeneutic-core --lib goals::` para os [testes de transporte](<../../crates/engine/src/goals/tests.rs>). O [consumidor físico](<../../crates/engine/examples/check_goals.rs>) inclui o relógio de semente 91, o fechamento no limite, a inversão das tabelas e a comparação com avanço dividido. O [plano de medição](<../../scripts/metal/plans/goals.py>) pede 28 despachos de geografia e 43 de sociedade por largura, uma linha por despacho. No [perfil Metal](<native-metal.md#execução-local>), parta de uma revisão técnica limpa e uma pasta nova externa à árvore. Sob supervisão, use `bash scripts/metal/qualify.sh goals DIRETORIO_NOVO SHA_BASE` e confira o registro com `python3 -B scripts/metal/record.py goals DIRETORIO_NOVO`.
