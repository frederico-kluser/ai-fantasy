# ADR 0097 — Simular uma sociedade viva para jogos

**Direção aceita em 31/12/2026.** [D-51 a D-53](<../../planning/decisions.md#sociedade-viva-para-jogos>) orientam a [prova de conceito](<../../../ROADMAP.md>). A implementação e a qualificação ainda estão pendentes.

## Contexto

No [piloto do M1](<../../evaluation/2026-12-31-metal-village.md>), o morador 43 comprou uma refeição por duas moedas no dia 121. O [livro de contas](<../../../kernels/src/village/ledger.rs>) escolhe os lares pelo calendário e resolve pagamento e consumo juntos. A [rotina experimental](<../../../kernels/src/daily/routine.rs>) já pondera a fome entre alternativas. Falta demonstrar que o mesmo morador decide, tenta, encontra um obstáculo e muda de plano no mundo que o jogo acompanha.

## Decisão

Priorizar uma vila de 100 pessoas por 30 dias. Os sete marcos ligam a formação do mundo, as decisões individuais, a economia e os laços sociais, o diálogo, a continuidade histórica, a integração com jogos e a portabilidade. A [biblioteca Rust](<0090-native-gpu-engine.md>) mantém as regras, decisões e projeções na GPU. O host administra recursos, arquivos e submissões.

### Formação e vida social

Gerar um mapa pela receita ou receber um mapa do jogo. Na segunda opção, preservar identificadores, lugares, ligações, restrições e tempos de viagem. Registrar a ocupação à parte. Se o mapa impedir o cenário pedido, indicar a incompatibilidade. A prontidão depende das condições declaradas pelo cenário. Uma vila em crise pode começar com fome e estoques baixos, desde que o estado explique a escassez e respeite os balanços.

Cada pessoa compara alternativas a partir de seu corpo, dez emoções, personalidade, lembranças, compromissos e oportunidades conhecidas. Deslocar-se custa tempo. Trabalho e produção mudam a oferta. Compras disputam recursos. Um pedido de ajuda, a resposta e o que cada testemunha percebe podem mudar decisões posteriores. O motor resolve o ato de diálogo, seu tom, assunto, interpretação e efeitos. Um modelo externo poderá depois dar voz ao ato usando os dados permitidos ao observador. O ciclo inteiro deve funcionar sem esse modelo.

### História e interação

A história individual começa na formação. Toda ação e consequência fica registrada quando ocorre, com instante, participantes e causa. Mesmo em locais distantes, a simulação preserva o detalhe individual. A troca de foco apenas seleciona registros. É válido reexecutar entradas já registradas para abrir uma data. É vedado inventar acontecimentos retroativos para completar totais. A memória de uma pessoa pode falhar ou mudar sem apagar o que ocorreu.

| Operação | Responsabilidade e efeito |
| --- | --- |
| Consultar | Selecionar data, lugar e observador. Respeitar o que esse observador podia saber. A leitura preserva tempo, sorteios e decisões. |
| Avançar e pausar | O consumidor pede avanço explícito em tempo simulado. Uma pausa preserva as ações em andamento. O tempo de espera pelo jogo não altera o estado. |
| Apenas representar | O motor resolve as ações no mundo simulado. O jogo lê os eventos confirmados e pode animá-los. |
| Intervir | Registrar o comando como proposta. O motor decide se o agente pode e quer executá-la e resolve conflitos com outras ações. |
| Executar no jogo | O motor emite uma ação física pendente. O jogo executa a tentativa e informa o resultado. O motor valida a resposta, confirma os efeitos ou reconsidera o plano. |
| Continuar | Reabrir a revisão com o diário de entradas e as pendências. Uma continuação alternativa parte de uma data e local escolhidos, preserva o passado comum e mantém a origem intacta. |

Por exemplo, uma tentativa de ir para casa pode terminar com a porta bloqueada. O motor registra o bloqueio e mantém a fome. Chegar à casa ainda exige verificar o estoque antes de comer. O resultado se vincula à ação e à revisão que a originou. Uma repetição idêntica conserva o desfecho. Uma resposta conflitante ou estranha ao ramo é recusada. Salvar entre a saída e a chegada deve preservar essa garantia.

### Planejamento e qualificação

O [DAG v4](<../../engineering/society-dag.md>) substitui a fila linear e a janela de oito conferências do [ADR 0094](<0094-mac-functional-check.md>) para a prova de conceito. Frentes independentes podem avançar em paralelo. Uma falha ou evidência ausente bloqueia o trabalho dependente. O [roteiro nativo anterior](<../../planning/archive/ROADMAP-native.md>) conserva as 136 fichas e os recibos. VRM-04 a VRM-07 ainda exigem prova física e [VRM-08](<../../evaluation/2026-12-30-vrm-08-status.md>) permanece bloqueada. A mudança de roteiro não quita essas obrigações.

Conservar os testes funcionais, os controles negativos, os limites de memória e a supervisão independente. Interromper sob pressão crítica e preservar a última revisão confirmada. Os testes físicos ocorrem em série, com um dispositivo por execução. Cada prova vale para o perfil ensaiado, conforme os ADRs [0095](<0095-local-gpu.md>) e [0096](<0096-portable-qualification.md>). Sem GPU compatível, a execução para com erro.

## Consequências e alternativas

A fila única oferecia uma ordem simples de auditoria, mas adiava o teste da interação com um jogo. O DAG exige declarar quais capacidades e provas cada entrega consome. Guardar o histórico individual custa memória e armazenamento. A alternativa de reconstruir vidas ao visitar uma cidade permitiria histórias diferentes para os mesmos totais. Antes de aumentar a escala, medir os custos da história completa e interromper com diagnóstico se o mundo exceder o orçamento.

## Critérios de verificação

1. Comparar um mapa importado antes e depois da ocupação. Conferir tempos de viagem, aceitar uma crise prevista e recusar uma receita incompatível.
2. Rastrear uma necessidade até a decisão, a tentativa e os efeitos sobre outra pessoa. Variar o acesso à casa e conferir a alternativa escolhida, as contas e uma consequência posterior de um diálogo.
3. Reabrir o dia 15 e avançar ao dia 30. Com as mesmas entradas, exigir o mesmo histórico individual e estado final da execução direta, inclusive onde ninguém observou. Consultar outro local e comparar novamente.
4. Salvar uma ação pendente, reabrir, repetir a resposta física e conferir um único efeito. Mudar o resultado em outro ramo e localizar a primeira diferença, preservando a história original.
5. Vincular cada afirmação de capacidade ou desempenho à revisão, à carga e ao perfil efetivamente medidos.
