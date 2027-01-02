# DAG v4 · Dependências e qualificação da sociedade

O [índice ativo](<../../ROADMAP.md#dag>) é a fonte de estado e dependências. O [ADR 0097](<../architecture/adr/0097-living-society.md>) estabelece a fronteira com o jogo. O [arquivo nativo](<../planning/archive/ROADMAP-native.md#dag>) mantém o protocolo anterior de provas e a linha de memória. O [guia](<../planning/prompts/README.md>) explica a preparação do ambiente.

[Aceite do MVP](#mvp-01) · [Primeiros sete marcos](#fichas-compactas) · [Universos configuráveis](#universos-configuráveis) · [Vida contínua](#vida-contínua-na-vila) · [Expansão local](#expansão-local) · [Proposta para jogos](#configuração-pelo-jogo)

## Como trabalhar em paralelo

1. Na revisão integrada e limpa, execute `cargo xtask roadmap next`. Reserve um ID disponível numa branch `tipo/id-descrição` em minúsculas. Confira os PRs abertos para não duplicar trabalho. Cada tarefa usa sua própria worktree e seu próprio PR.
2. Comece pelas três verificações da ficha do ID. Registre o teste vermelho. Na branch, marque a linha `Em curso`. Separe os módulos de mapa, fala e jogo. Combine as exportações compartilhadas ao sincronizar com `origin/main` por merge.
3. Entregue uma única transição por PR. Em caso de impedimento marque `Bloqueada` e registre a causa e a retomada junto à ficha. Só os descendentes esperam. Uma tarefa concluída exige provas. Alterações de escopo pendente devem passar por revisão de planejamento separada.
4. Antes do squash atualize por merge, repita os testes e confira a base. A ordem das linhas é apenas a ordem de exibição. Um PR verde ainda aberto não satisfaz dependências. A revisão integrada e seus checks liberam a próxima frente.
5. Mantenha uma carga física supervisionada por vez. A [auditoria de VRM-08](<../evaluation/2026-12-31-vrm-08-gpu.md>) confirmou o pré-requisito externo do DAG. As tarefas do acervo conservam seus protocolos originais e sua própria ordem de aceite.

### Provas por tarefa

`cargo xtask roadmap audit` lê o HEAD limpo sem autorizar desenvolvimento. Em CI, `roadmap pr` compara com a base. Ambos verificam o DAG e o histórico de recibos. `Pendente` fica disponível quando todas as dependências estão concluídas. A revisão deve conferir que as alterações de produto correspondem à tarefa e que a evidência reproduz os resultados descritos.

Ao concluir, use `Concluída` e o vínculo `[Prova](<docs/evaluation/poc/ID.md>)`, substituindo ID. Abra o relatório com `# ID`, declare `Perfil host` ou `Perfil gpu` em linha própria e inclua três itens `- T1 · resultado observado` até T3, nessa ordem das verificações da ficha. Registre revisão testada, comandos, controles, limitações e como repetir. O verificador confere estrutura e vínculo. A revisão e os testes conferem o conteúdo das provas.

Somente MAP-01, FAL-01 e JOG-01 aceitam prova de host. Limitam-se a contratos, validação estrutural e leitura de dados já filtrados. Toda decisão, geração, transição e projeção de domínio exige GPU. Para essas entregas anexar as [provas físicas v3](<multiplatform-qualification.md>) e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>) aplicáveis, incluindo tentativas, revisão, módulos, negativos, supervisão e limites. Uma falha mantém a última revisão íntegra. Uma prova de host não certifica uma GPU.

### Recuperação de informações

Após sincronizar a árvore, `python3 scripts/check-coala-retrieval.py` confere o plano, o arquivo e um símbolo Rust. Use `--kind doc --tags vigente` para restringir a consulta ao DAG v4, aos ADRs 0097 e 0101 e a este guia. Use `--tags acervo` para comparar os roteiros. O catálogo sem filtros continua disponível. Cada worktree tem uma base local própria.

## Aceite da sociedade local

### MVP-01

**Provar o mês pelo pacote entregue.** Usar uma única versão das regras, um consumidor externo ao gerador e um perfil de GPU com todas as operações utilizadas qualificadas. A [prioridade do MVP](<../../ROADMAP.md#mvp-da-sociedade-local>) exige histórico integral e todos os sistemas implementados ativos, inclusive longe do jogador. A comparação entre plataformas fica em [POR-02](#por-02). Ver o [protocolo de ensaio de 30 dias](<society-month.md>).

1. **T1** · Autonomia. Abrir pelo servidor local uma vila configurada de 100 moradores. Avançar 30 dias sem comandar negócios ou abastecer os lares por fora. Examinar trabalho, produção, renda, ofertas, decisões de compra e consumo. No mesmo mundo, demonstrar prestação do serviço em pelo menos dois dias, com clientes de lares diferentes. Registrar também necessidades não atendidas. Exigir saldo explicado e diferença contábil zero em cada fechamento. As necessidades e escolhas devem continuar depois da primeira entrega.
2. **T2** · Causa social. Nessa vila, rastrear a qualidade de uma entrega até a informação de uma testemunha, um relato e a decisão posterior de outro morador. Comparar com um morador sem acesso. Abrir um controle anterior ao relato, retirar apenas a oportunidade de transmissão e conferir a primeira diferença, a origem do conhecimento e a escolha afetada. Excluir cópia de memória privada e fonte alternativa para a mesma notícia.
3. **T3** · Partida e continuação. Repetir a execução com mudanças de foco e sem intervenção. Conferir os mesmos acontecimentos. No dia 15, salvar e abrir dois ramos. No ramo de intervenção, o jogo devolve um bloqueio na primeira tentativa delegável a partir do corte. No controle, confirma a chegada. Rastrear a viagem afetada e a primeira mudança de plano. Reabrir cada ramo em outro processo do mesmo perfil, repetir a resposta física e comparar até o dia 30 com o avanço direto respectivo, incluindo pendências e próximos sorteios. Nenhum efeito pode ser aplicado duas vezes.

**Quando aceitar.** Antes da coleta, fixar a versão, os mapas, as entradas, o número de vilas, o orçamento e a regra de aprovação do conjunto. Separar as vilas de ajuste, as de validação de [CAL-02](#cal-02) e as de confirmação de MVP-01. Pelo menos uma vila de confirmação precisa demonstrar T1, T2 e T3 juntos e o conjunto precisa cumprir a regra de aprovação prévia. Registrar todas as tentativas, inclusive ausências de demanda, relato ou passagem elegível. Se nenhum caso reunir os três efeitos, a prova segue pendente. Um resultado positivo demonstra possibilidade no perfil medido. Estimar frequência ou generalizar para outras sociedades requer outro ensaio.

**O que impede o aceite.** Rejeitar qualquer criação inexplicada de bens, informação privada indevida, diferença em repetições idênticas, perda de pendência, falha de segurança ou ajuste durante a partida. Aplicar os [controles de medição](#medição-e-critérios-de-saída). Usar [JOG-03](<../evaluation/poc/JOG-03.md>) e [FUT-16](<../evaluation/poc/FUT-16.md>) como controles dirigidos. Prescrever personagens, data e valor da compra no ensaio de autonomia invalidaria T1.

**Base dos ensaios.** O [protocolo ODD](https://www.jasss.org/23/2/7.html) orienta a descrição do objetivo, dos agentes, da escala e da sequência de eventos. A [revisão de métodos de validação](https://www.jasss.org/27/1/11.html) orienta a escolha de evidência para cada pergunta. O [guia de experimentos do NetLogo](https://ccl.northwestern.edu/netlogo/6.4.0/docs/behaviorspace.html) ilustra repetição por semente e variação de parâmetros. A separação de amostras segue os [controles do projeto](<historical-validation.md>). As dimensões da vila e os critérios acima são escolhas deste plano.

## Fichas compactas

Cada ficha define uma entrega e três critérios verificáveis. Os casos antigos são referências para reutilização. Os IDs desta fila são independentes dos números das fichas anteriores.

### MAP-01

Validar na API Rust a entrada de um mapa imutável com locais, construções, rotas, duração e cenário. Reutilizar o escopo de [GEO-01](<../planning/prompts/GEO-01.md>) e [POP-06](<../planning/prompts/POP-06.md>).

1. Ler IDs e tempos inteiros de um mapa fornecido sem alterar a origem.
2. Recusar IDs duplicados, referências inexistentes e duração inválida com erro tipado.
3. Preservar a população pedida e uma crise explícita. Não julgar a viabilidade no host.

### FAL-01

Oferecer ao consumidor uma descrição tipada da fala já resolvida e da percepção autorizada. Reusar o [catálogo](<../../crates/engine/src/scene/catalog.rs>) e a [perspectiva de cena](<../../crates/engine/src/scene/perspective.rs>).

1. Representar autor, alvo, ato, tom, assunto, intensidade, volume e instante sem LLM.
2. Distinguir escuta direta, fragmento e ausência sem preencher lacunas com a intenção privada.
3. Recusar valores de formato inválido. Conservar sinais aparentes separados de emoção e memória privadas.

### JOG-01

Definir o contrato Rust de tentativa física, identificadores e retorno independente de uma engine gráfica. Reusar [API-06](<../planning/prompts/API-06.md>).

1. Transportar ramo, revisão, ID, ator, destino, partida e duração prevista de uma caminhada.
2. Distinguir chegada de bloqueio e correlacionar a resposta sem aplicar efeitos no host.
3. Recusar resposta de outro ramo, revisão ou ação e intervalos inválidos.

### RIT-01

Ligar [agenda e disputas](<../planning/prompts/DET-05.md>) na GPU. Conferir ordem estável com entradas permutadas, pausa no meio de uma viagem e igualdade de estado e próximos sorteios ao retomar.

### MAP-02

Produzir o mesmo formato por semente e por importação. Comparar geração repetida, preservar o mapa de origem e impedir teletransporte entre pontos desconectados.

### MAP-03

Ocupar sem editar o original. Conferir a lotação das casas, aceitar uma escassez solicitada e explicar uma restrição impossível sem mudar a população silenciosamente.

### NPC-01

Compor [emoções](<village-emotions.md>), corpo, traços e memória. Testar fome após jejum, recuperação das dez emoções sem apagar traços e lembrança restrita a quem recebeu a informação.

### NPC-02

Escolher pela perspectiva individual. Conferir escolha de refeição motivada pela fome, custo temporal de ir para casa e nova escolha após descobrir a porta trancada.

### MER-01

Vincular produção e jornada. Medir insumos por unidade produzida, salário por trabalho concluído e preservação das contas em falta de insumos.

### MER-02

Resolver venda, crédito e consumo. Disputar uma porção com vencedor único, verificar o débito e o crédito correspondentes e descontar fome somente após consumir.

### FAL-02

Integrar diálogo à agenda. Conferir turnos concorrentes, um sussurro com interpretações diferentes e interrupção que devolve os participantes à rotina.

### FAL-03

Cruzar memória e comércio. Distinguir promessa de pagamento, medir a confiança de quem viu o descumprimento e preservar a decisão do controle sem acesso à notícia.

### LIN-01

Persistir dados e sorteios. Conferir corte com pendência, recusar arquivo adulterado e recuperar a versão anterior após falha de escrita. Resolver [DT-05](<../planning/technical-debt.md>) antes de depender da retomada de cenas.

### LIN-02

Abrir uma vila de 100 moradores no dia 15. Comparar a continuação até o dia 30 com o avanço direto, recuperar uma conversa distante já ocorrida e provar que o ramo e o observador não alteram a origem.

### JOG-02

Integrar controle de tempo e tentativas físicas. Pausar numa condição solicitada, reaplicar uma resposta sem duplicar consumo e rejeitar resultado conflitante após reabertura.

### JOG-03

Usar somente a biblioteca em um consumidor de teste local. Comparar execução autônoma e observada, intervir na porta e localizar a primeira diferença, consultar os atos e as consequências da negociação.

### POR-01

**Resultado.** A [primeira coleta](<../evaluation/poc/POR-01-rtx.md>) identificou atrasos. A [prova física](<../evaluation/poc/POR-01.md>) repetiu a comparação nos dois perfis e concluiu as quatro séries instrumentadas da RTX. A [receita](<native-clock-profiles.md>) separa preparação, autorização, lançamento e resposta.

Executar em uma placa de cada vez. Comparar os vetores comuns do relógio no M1 e na RTX, recusar dispositivo incompatível sem fallback e medir recursos por perfil. Repetir ao ampliar a cobertura.

### POR-02

**Após MVP-01 e POR-01.** A comparação do relógio cobre apenas essa operação. Qualificar cada caminho usado pelo mundo no perfil de destino antes da transferência.

1. **T1** · Reabrir em CUDA uma partida salva em Metal, com ação pendente. Conferir o mesmo futuro da continuação no perfil original.
2. **T2** · Repetir de CUDA para Metal. Comparar fatos, saldos, memórias, pendências e próximos sorteios. Rejeitar perfil incompatível antes de alterar o arquivo.
3. **T3** · Medir tempo total, latência das consultas e picos de memória em pelo menos duas populações com o mesmo conjunto de interações. Identificar revisão, dispositivo e limites observados. Outros destinos terão provas específicas.

## Universos configuráveis

O [plano de entregas](<../../ROADMAP.md#ordem-das-entregas>) prioriza o mundo do criador, as escolhas individuais e a continuidade da partida. O [ADR 0101](<../architecture/adr/0101-authored-worlds.md>) separa as ferramentas internas do pacote entregue. As fichas abaixo especificam provas pendentes. Aplicam-se os [critérios por tarefa](#provas-por-tarefa), incluindo os de GPU.

| Responsabilidade | Escrita permitida no mundo |
| --- | --- |
| Autor e gerador interno | O autor fixa entradas e intervalos. A geração determina a ocupação e a calibração escolhe candidatos dentro desses intervalos antes da entrega. |
| Jogo e apresentação | O consumidor pede ações, declara o foco e devolve resultados físicos por tentativa. Consultas e rótulos de profissão apenas leem projeções autorizadas. |
| Simulação | A GPU resolve decisões, calendário, deslocamentos, acontecimentos e efeitos econômicos e sociais. Cada consequência tem uma origem identificável. |
| Persistência | Arquivar o estado já resolvido, verificar a recuperação e resumir apenas o histórico dispensável segundo a escolha do jogador. |

### UNI-01

**Receber uma vila parcialmente definida.** O [contrato de importação](<authored-village.md>) descreve as entradas e os testes. Estender [MAP-03](#map-03) sem substituir o cenário do autor. [UNI-04](#uni-04) amplia a prova para territórios e comércio entre sociedades.

1. **T1** · Importar uma vila com coordenadas X e Y, unidades, casas, mercado, oficina e espaços permitidos. Comparar IDs, ligações e tempos com a origem. Manter a ocupação gerada separada do mapa.
2. **T2** · Preservar moradores fornecidos, vínculos, cargos, bens e saldo inicial. Completar somente as vagas e lotes autorizados até a população solicitada. Reconciliar pessoas, recursos, postos e moradias.
3. **T3** · Recusar ID duplicado, lotação impossível, conflito de posse e capacidade desconhecida, identificando a restrição. Distinguir essas falhas da escassez deliberada.

### UNI-02

**Resolver viagens locais.** Estender [FUT-07](#fut-07) e [FUT-08](#fut-08) a um serviço que o jogo pode ou não representar. Ver o [plano da viagem](<local-services.md>).

1. **T1** · Ir da casa ao mercado e à oficina considerando direção, distância, tempo e acesso. Recusar o retorno quando faltar caminho de volta.
2. **T2** · Bloquear uma passagem durante o percurso e comparar desvio, espera ou desistência com a viagem livre. Atualizar compromissos e custódia de bens sem duplicar a entrega.
3. **T3** · Repetir o mesmo serviço com e sem prédio visível. Mostrar saída e retorno por pontos válidos. Conferir tempo ausente, espera, despesa, encontros e resultado idênticos na ausência de intervenção.

### UNI-03

**Abrir uma sessão local pelo jogo.** Reunir capacidades, tempo, consultas e ações numa interface independente da apresentação. Distinguir a área visível de quem realmente percebe um fato. Ver o [contrato e o plano de testes](<local-session.md>).

1. **T1** · Consultar operações e locais disponíveis, informar a posição do jogador, escolher a área ativa, avançar e pausar por condição. Receber em ordem partida, destino, duração, chegada e causas acessíveis ao observador.
2. **T2** · Retomar do último evento recebido após uma desconexão. Reenviar um bloqueio já confirmado e depois uma resposta incompatível. Conferir um único efeito no ramo correto, conforme [FUT-13](#fut-13).
3. **T3** · Pedir um serviço invisível que existe na simulação e outro que a versão desconhece. Confirmar o primeiro e diagnosticar o segundo. O jogo não pode desligar sistemas, alterar fórmulas ou acessar lembranças privadas pela escolha de foco.

### EXE-01

**Retomar, ramificar e exportar o mundo integral.** Manter todos os registros pelo período do MVP no [arquivo do mundo](<world-archive.md>). A política adaptativa será testada em [EXE-03](#exe-03).

1. **T1** · Salvar com uma compra paga e uma viagem em aberto. Carregar o mundo completo em outro processo compatível e verificar ações, memórias privadas e recebimentos pendentes.
2. **T2** · Criar um ramo antes da chegada. Conferir o passado comum, os efeitos em cada futuro e o isolamento do arquivo original. Correlacionar uma resposta com a chave, o ramo e a revisão corretos.
3. **T3** · Comparar avanço direto e reaberto com histórico completo. Recusar estado incompleto ou regras incompatíveis sem danificar a última revisão válida.

### CAL-01

**Configurar a sociedade de referência sem IA.** O [perfil de parâmetros](<village-parameters.md>) descreve os limites, as fórmulas e os ensaios da vila. Traduzir escolhas do autor por fórmulas explícitas. Começar com parâmetros suficientes para demonstrar a rotina e um serviço. O acabamento da ferramenta de autoria fica para depois.

1. **T1** · Testar a mesma configuração por opções assistidas e por valores explícitos. Expor unidades, faixas autorizadas, campos fixos e efeitos esperados de recursos e produtividade. Rejeitar contradições.
2. **T2** · Declarar como surge uma necessidade, como compete pelo tempo e que ação a satisfaz. Exemplos de teste incluem fome e uma ferramenta desgastada. Procurar um prestador, pagar ou falhar na retirada não deve, por si só, satisfazer a necessidade.
3. **T3** · Formar a vila com lares, propriedades, habilidades, vagas e recursos iniciais. Repetir com a mesma semente e conferir a ocupação. Preservar uma crise solicitada. Não definir de antemão quem contratará quem.

### OFC-01

**Aprender e praticar um serviço.** Reutilizar o [aprendizado individual](<native-rules.md#aprendizado-individual>) em uma atividade como reparar uma ferramenta. Separar conhecimento e destreza. Ver a [prática de reparo](<repair-practice.md>).

1. **T1** · Verificar os requisitos da ação antes e depois do aprendizado. Distinguir conhecer o procedimento de poder executá-lo com tempo, ferramentas e insumos disponíveis.
2. **T2** · Variar o tempo de prática. Contabilizar o material gasto, o tempo indisponível para outra atividade e o progresso observado.
3. **T3** · Comparar prática contínua, pausa curta e pausa longa. Medir perda gradual de precisão e recuperação com novo treino sem apagar automaticamente o conhecimento teórico.

### OFC-02

**Observar especialização pela demanda local.** As oportunidades conhecidas e a remuneração esperada orientam quem oferece o serviço. O rótulo de profissão é derivado do histórico. Ver o [plano do mercado de reparos](<local-repair.md>).

1. **T1** · Variar a necessidade de reparos e comparar oferta, horas dedicadas, renda líquida e escolhas alternativas. Rastrear a necessidade até o uso do objeto. Manter o caso em que ninguém aceita o trabalho.
2. **T2** · Manter a demanda e aumentar a concorrência. Observar preço, espera, divisão de clientes e ociosidade. Uma oferta desconhecida só muda a avaliação quando o morador toma conhecimento dela.
3. **T3** · Classificar quem exerce o ofício em um período a partir das entregas. Mudar a classificação na leitura e confirmar que não desbloqueia ações nem altera decisões. [OFC-04](#ofc-04) compara profissões combinadas.

### OFC-03

**Acompanhar a qualidade da entrega.** Separar competência, preço e reputação. Guardar o que foi produzido, o que cada cliente observou e o que ele esperava antes do serviço. Ver a [qualidade dos reparos](<local-quality.md>).

1. **T1** · Oferecer um iniciante mais barato e um veterano com resultados conhecidos. Variar orçamento, espera e confiança separadamente. Explicar a escolha ou a recusa pelas informações disponíveis.
2. **T2** · Fixar preço e reputação e variar apenas a destreza ou o material em cada controle. Registrar qualidade, uso até a falha, custo do retrabalho e duração do conserto. Uma falha tardia deve apontar para a entrega correspondente.
3. **T3** · Avaliar nova contratação antes e depois de conhecer o resultado. Conferir a confiança de quem observou, de quem ouviu uma versão e de quem nada soube. Uma informação corrigida precisa manter a origem identificável.

### CAL-02

**Calibrar uma vila configurada antes da partida.** Só ajustar parâmetros autorizados no gerador. Usar [VIV-07](#viv-07) para distinguir erro de integração de desequilíbrio. Ver o [protocolo de calibração da vila](<village-calibration.md>).

1. **T1** · Fixar objetivos, orçamento de tentativas, horizonte, população exposta, unidades, denominadores e tolerâncias antes da coleta. Separar vilas inteiras por semente entre ajuste, validação e confirmação. Registrar parâmetros, alterações, resultados e recusas de cada tentativa.
2. **T2** · Congelar um candidato e avançar nas vilas de validação sem intervenção corretiva. Medir produção, atendimento de necessidades, renda e participação no serviço. Conferir balanços e causalidade em rotina e crise. Distinguir a escassez pretendida de uma perda de estoque sem explicação.
3. **T3** · Esgotar o orçamento com objetivos incompatíveis. Explicar o conflito sem alterar campos fixos ou entregar um mundo inválido. Se a validação motivar novo ajuste, registrar outra versão e separar uma nova reserva. Manter intacta a confirmação de MVP-01.

### EXE-02

**Abrir o mundo calibrado como executável local mínimo.** Usar [UNI-03](#uni-03) como interface de partida e [EXE-01](#exe-01) para continuidade. Qualificar o pacote inteiro no perfil escolhido. A distribuição comercial e os demais destinos ficam para depois do MVP. Ver o [protocolo de pacote local](<local-package.md>).

1. **T1** · Em uma instalação compatível, abrir o pacote sem ferramentas de autoria. Consultar capacidades e avançar pelo servidor local. Comparar eventos e estado com a execução interna calibrada.
2. **T2** · Aceitar um bloqueio físico autorizado e aplicar suas consequências uma vez. Recusar troca de fórmula ou parâmetro calibrado. Conferir ausência de geração, edição e recalibração na interface e nos componentes distribuídos.
3. **T3** · Transferir o pacote inteiro para outra instalação do mesmo perfil e continuar uma ação pendente. Verificar que consultas permitidas ao jogo não oferecem exportação de personagens, receitas ou módulos reutilizáveis isoladamente.

## Expansões após o MVP

As fichas deste bloco dependem do aceite de [MVP-01](#mvp-01). Também ficam para depois [POR-02](#por-02), [VIV-06](#viv-06) e [VIV-08](#viv-08). A qualificação local, a proteção das perspectivas privadas e a recuperação de dados continuam obrigatórias desde a primeira vila.

### CAL-03

**Comparar o modo livre com a referência configurada.** Retirar vínculos efetivos, como a atribuição inicial de um posto. Apagar o rótulo de profissão é um controle de leitura e não muda o mundo.

1. **T1** · Parear vilas por mapa, população, recursos, habilidades disponíveis e choques externos com sorteios correspondentes. Registrar cada condição inicial alterada. Comparar atendimento, produção, especialização, desigualdade, cooperação e conflitos com a mesma janela e denominadores.
2. **T2** · Limitar as tentativas antes da coleta. Reservar novos pares independentes para a confirmação. Separar organizações alternativas coerentes, crises deliberadas e falhas de conservação. Incluir tentativas malsucedidas.
3. **T3** · Comparar variação entre sementes e esforço de ajuste. Recomendar manter o modo livre, ensaiar uma formação híbrida ou encerrar o experimento. Preservar a opção configurada.

### UNI-04

**Ligar sociedades, políticas e rotas comerciais.** Usar a mesma representação de vila, com território e identidade próprios.

1. **T1** · Fixar duas sociedades, propriedades, acesso a conhecimento e uma liderança indicada. Variar a distribuição de riqueza, a fiscalização e a circulação separadamente. Demonstrar o efeito de uma restrição sobre uma escolha.
2. **T2** · Autorizar uma mudança de imposto e recusar outra sem autoridade. Conferir titularidade, vigência, contrapartida no caixa público e os limites das regras imutáveis.
3. **T3** · Distinguir estrada de rota comercial. Fixar carga, capacidade, titular, frequência e custo. Interromper a rota durante a viagem e rastrear mercadoria, caixa, atraso e estoque no destino.

### HER-01

**Transmitir capacidades pela genealogia.** A ferramenta de autoria poderá configurar força, velocidade, longevidade, metabolismo e recuperação de acordo com o universo. Cada atributo extraordinário exige uma regra que traduza seu efeito nas ações.

1. **T1** · Usar uma genealogia inicial conhecida e nascimentos de teste até cobrir três gerações. Verificar cronologia, ausência de ciclos e ascendência desconhecida. Distinguir parentesco biológico de cuidado. Reabrir antes de um nascimento e conferir os sorteios.
2. **T2** · Fixar regras de transmissão, tamanho de amostra e tolerâncias antes do ensaio. Comparar famílias com e sem a predisposição, inclusive casos de reaparecimento após uma geração quando a regra permitir.
3. **T3** · Com o mesmo potencial, variar ambiente e treino. Conferir efeitos da força e velocidade excepcionais em esforço e tempo de viagem sem mudar os demais moradores. Recusar valores que excedam a representação segura.

### HER-02

**Ligar saúde e procura por cuidados.** Distinguir condições hereditárias, predisposições e adoecimento durante a vida. Os exemplos são situações narrativas do simulador.

1. **T1** · Comparar pessoas com antecedentes familiares semelhantes e trajetórias diferentes. Um caso de predisposição familiar a certos cânceres deve admitir tanto adoecimento quanto ausência de doença.
2. **T2** · Representar tuberculose como exemplo de doença adquirida. Distinguir no histórico um contato de um parentesco. Impedir que a simples filiação atribua esse diagnóstico ao nascer.
3. **T3** · Acompanhar a mudança de rotina, capacidade de trabalhar, necessidade de atendimento e recuperação com e sem serviço disponível. Distinguir a necessidade, a tentativa de contratar e o desfecho.

### OFC-04

**Comparar especialização e combinação de ofícios.** Estender o caso local a medicina, carpintaria e mecânica. Recuperar o histórico de atividades por pessoa e período.

1. **T1** · Variar o acesso à leitura, ensino, observação e prática, mantendo as habilidades iniciais. Contabilizar pré-requisitos, aptidão, custo de aprender e renda sacrificada. Comparar retorno à prática com um iniciante.
2. **T2** · Comparar uma cidade com procura suficiente para sustentar um médico e uma vila com poucos clientes. Medir atuação exclusiva e combinação de medicina e carpintaria por horas, entregas, renda líquida e necessidades atendidas, sem programar as escolhas.
3. **T3** · Comparar durabilidade de móveis, necessidade de repetir um conserto e eficácia dos atendimentos. Rastrear qualidade, resultado tardio, custos, correções e novas contratações.

### EXE-03

**Aplicar um limite opcional de disco.** Manter o histórico integral por padrão. Com a escolha do jogador, compactar e depois resumir primeiro os registros mais antigos.

1. **T1** · Gravar um estado recuperável completo. Reabrir em outro processo sem ler o trecho descartado. Preservar dívida e confiança de uma conversa esquecida. Comparar com [EXE-01](#exe-01) o estado causal, ações pendentes, próximos sorteios e eventos futuros.
2. **T2** · Preservar as referências vivas, incluindo livros, tradição oral, parentesco e direitos quando existentes. Repetir a prova na integração de cada novo sistema persistente. Recusar a redução de um registro ainda necessário.
3. **T3** · Informar os cortes recuperáveis. Abrir um ramo disponível e recusar a data irrecuperável. Se o mínimo indispensável não couber, parar na última revisão íntegra, informar o custo e preservar a recuperação.

### FOC-01

**Medir quanto custa simular longe do jogador.** Usar a [vizinhança de FUT-03](#fut-03) e a [fila que percorre a população](<native-futures.md>) como controles distintos.

1. **T1** · Comparar seleção por região e ponto de serviço com uma busca completa em testes pequenos. Verificar os mesmos candidatos válidos, ordem, ouvintes e tempos de fila. Variar população e densidade separadamente.
2. **T2** · Avançar por eventos entre partida e chegada de um viajante distante. Mudar o foco no meio da viagem. Conferir posição, ocupação, encontros, lembranças e próximos sorteios contra a execução detalhada. Preservar a trajetória individual de cada pessoa.
3. **T3** · Comparar foco fixo, móvel e observação ausente com as mesmas entradas. Publicar tempo de preparação, custo por intervalo simulado, latência de consulta, memória e candidatos examinados em áreas dispersas e lotadas. Só declarar ganho com o mesmo resultado causal.

## Vida contínua na vila

O [DAG](<../../ROADMAP.md#dag>) define dependências e estado. O conjunto VIV aprofunda os casos FUT no mesmo mundo. Os ensaios usam o histórico integral desde a formação, inclusive fora de cena. Após o MVP, [EXE-03](#exe-03) verifica a equivalência com a retenção adaptativa. Cada entrega exige o [protocolo por perfil](<multiplatform-qualification.md>), os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>) e o registro de todas as tentativas. Usar uma GPU por vez. Em caso de pressão crítica, interromper e preservar a última revisão confirmada.

### VIV-01

**Levar a retirada interrompida até o dia 30.** A [prova de Ana](<../evaluation/poc/FUT-16.md>) mede o bloqueio em separado. Reunir agenda, tentativas físicas e livro de compras na mesma continuação. Ver o [plano da retirada](<native-interrupted-pickup.md>).

1. **T1** · Salvar antes da chegada no dia 15 e variar apenas a porta. Confirmar a primeira diferença na retirada, o caixa, a custódia, a fome e a próxima ação em cada ramo.
2. **T2** · Reabrir a tentativa em outro processo. Repetir o resultado, depois enviar uma resposta conflitante e uma de outro ramo. Exigir um único efeito válido.
3. **T3** · Continuar ambos até o dia 30. Em cada ramo, comparar avanço direto e retomado, inclusive as escolhas de quem estava fora da cena. Relatar se os efeitos persistem ou convergem.

### VIV-02

**Separar biografia durável e memória seletiva.** Ampliar o histórico de [FUT-02](#fut-02) e a continuidade da [memória privada](#fut-05) sem dar ao morador acesso à trilha técnica.

1. **T1** · Registrar mais de 64 fatos e mais de 64 experiências de uma mesma pessoa. Conferir por data, local, causa e papel os itens de cada lado da fronteira, sem perdas ou duplicatas ao paginar.
2. **T2** · Perder o nome de uma fonte na memória e recuperar o fato pelo diagnóstico autorizado. Ler repetidamente e confirmar que o nome permanece esquecido e o próximo sorteio não muda.
3. **T3** · Salvar, bifurcar e retomar em outro processo. Conferir os fatos anteriores ao corte, o isolamento dos futuros e a recuperação da raiz válida após uma recusa por capacidade.

### VIV-03

**Gerar jornadas para a população.** Integrar vínculos, disponibilidade, necessidades e deslocamento. O [plano das jornadas](<resident-shifts.md>) apresenta os horários, as contas e as continuações verificadas. A [rotina atual](<../evaluation/poc/FUT-04.md>) termina na busca de emprego.

1. **T1** · Em uma vila de 100 moradores, oferecer postos com horários e insumos declarados. Registrar candidatos, escolhas, presenças, produção e remuneração. Pagar somente jornadas cumpridas.
2. **T2** · Encerrar um vínculo entre turnos e variar apenas a disponibilidade de uma vaga compatível. Demonstrar recontratação quando aceita e busca frustrada quando inviável, preservando salários adquiridos e dívidas.
3. **T3** · Permutar as tabelas mantendo as mesmas identidades. Verificar a mesma agenda, inclusive trajetos e encontros que mudaram após a troca de turno. Identificar a primeira causa de cada diferença entre cenários.

### VIV-04

**Integrar o mercado ao cotidiano.** As necessidades e as ofertas locais devem originar as transações. O [mercado diário](<household-market.md>) descreve o perfil, a escassez e os limites. Manter o [pedido fixo](<../../crates/engine/examples/check_futures/social/market.rs>) como controle independente.

1. **T1** · Acompanhar vários lares por 30 dias sem indicar antecipadamente comprador, vendedor ou valor de cada pedido. Demonstrar compras em dias distintos entre lares diferentes. Rastrear de onde vieram o produto, a renda e o preço oferecido, inclusive quando alguém não consegue comprar.
2. **T2** · Comparar preços fixos e aprendidos sob as mesmas condições iniciais. Medir dispersão de lances, recusas, refeições, estoques e inadimplência por período e por lar, sem presumir convergência.
3. **T3** · Reconciliar moeda, reservas, custódia, produção, consumo e perdas a cada fechamento. Fazer corresponder cada dívida a um direito de igual valor. Repetir com disputa, pagamento parcial e interrupção.

### VIV-05

**Fazer notícias circularem por encontros.** No [pátio da oficina](<local-bulletins.md>), combinar a [escuta](#fut-03), os [turnos](#fut-10) e as [correções](#fut-12) com a rotina da vila.

1. **T1** · Partir de um fato comercial e variar uma oportunidade de encontro. Conferir como presença, intenção, tempo e alcance determinam os destinatários. Conservar também os ensaios em que ninguém contou a história.
2. **T2** · Fazer uma correção alcançar só parte dos ouvintes. Comparar versões, confiança e novas ofertas antes e depois. O retorno do mesmo relato à origem não cria uma segunda testemunha.
3. **T3** · Repetir com o jogador ausente e com consultas intercaladas. Comparar mensagens, lembranças e próximas decisões, incluindo quem não teve acesso ao fato.

### VIV-06

**Após o MVP, explicar histórias descobertas pelo jogo.** Estender [FUT-14](#fut-14) a mais de um contrato e a relações entre lares.

1. **T1** · Localizar uma recusa que cita uma experiência anterior entre várias negociações. Retirar essa referência num controle e rejeitar a explicação baseada apenas na ordem cronológica.
2. **T2** · Distinguir hostilidade mútua de acusação unilateral e amizade assimétrica de informação ausente. Só avaliar relações afetivas quando o perfil registrar os vínculos necessários.
3. **T3** · Repetir a busca por data, observador e ramo. Comparar texto, contagens, ordem e páginas para excluir vazamento de vínculos privados e confirmar que a consulta preserva o futuro.

### VIV-07

**Detectar e reproduzir distorções.** Separar uma conta incorreta de uma trajetória rara. A [validação histórica](<historical-validation.md>) orienta as hipóteses de plausibilidade. Ver o [protocolo de diagnóstico](<village-diagnosis.md>).

1. **T1** · Registrar antes da coleta sementes, regras, população exposta e indicadores por período. Comparar fome, emprego, riqueza, estoques e dívidas. Tratar divergência contábil como erro e tendência inesperada como hipótese a investigar.
2. **T2** · Introduzir uma única inconsistência em uma cópia de teste. Localizar o primeiro intervalo divergente, retomar do último corte íntegro e identificar evento, participantes, regra e valores anteriores e posteriores. Confirmar que o controle íntegro passa.
3. **T3** · Para cada defeito confirmado, preservar a reprodução mínima, escrever o teste de regressão, corrigir e repetir o caso original e os controles afetados. Validar em sementes independentes, mantendo o registro da falha inicial.

### VIV-08

**Campanha anual integrada após o MVP.** Aplicar os controles de VIV-07 por 365 dias. Separar as medidas deste perfil do [piloto de refeições agendadas](<../evaluation/2026-12-31-metal-village.md>).

1. **T1** · Comparar rotina e crise com 100, 200 e 300 moradores iniciais, conforme [VDA-04](<../planning/prompts/VDA-04.md>). Registrar as janelas de choque, todas as tentativas e eventuais recusas por capacidade.
2. **T2** · Comparar os fechamentos mensais do avanço direto, observado e reaberto em processo novo. Conferir também o estado do dia 365, as obrigações em aberto e a primeira escolha seguinte.
3. **T3** · Comparar os indicadores do começo e do fim do ano, investigar desvios e publicar custo de consulta, avanço, retenção do histórico e picos de memória por perfil. Preservar crises e extinções que as regras produzirem.

A revisão para 50 anos retoma os [reinícios](<../planning/prompts/VDA-05.md>), a [confirmação independente](<../planning/prompts/VDA-06.md>), as [vilas gêmeas](<../planning/prompts/VDA-07.md>) e o [parecer por hipótese](<../planning/prompts/VDA-08.md>). A autorização dessa campanha permanece separada do ensaio anual.

## Expansão local

As 16 fichas FUT têm [provas no M1](<../../ROADMAP.md#dag>). O escopo de cada resultado está no relatório da ficha. Os contratos e exemplos abaixo documentam o desenho dos ensaios. A [integração da vila](#vida-contínua-na-vila) trata dos limites que persistem. Para a comparação entre perfis, ver [POR-01](#por-01) e [ADR 0099](<../architecture/adr/0099-local-society-expansion.md>).

[Contratos](#contratos-compartilhados) · [Fichas FUT](#fichas-de-implementação) · [Uso pelo jogo](#uso-pelo-jogo) · [Medição](#medição-e-critérios-de-saída) · [Fontes](#fontes-e-limites)

## Contratos compartilhados

### Autoridade e persistência

Seguir o [ADR 0090](<../architecture/adr/0090-native-gpu-engine.md>) e o [ADR 0097](<../architecture/adr/0097-living-society.md>). A CPU valida formatos, admite recursos, submete trabalho, transporta cópias e cuida de arquivos. Kernels Rust em uma GPU resolvem escolhas, conflitos, índices, filtros, projeções e publicação lógica. Na ausência de dispositivo compatível, devolver erro explícito. A rede e a LLM ficam fora da simulação.

Os nomes abaixo descrevem **dados lógicos**. A implementação deve mapear os campos já existentes antes de criar tipos ou alterar o formato dos arquivos.

| Registro | Campos lógicos mínimos | Regra de uso |
| --- | --- | --- |
| Fato | ramo de origem, revisão, sequência, instante, fase, tipo, lugar, causas | Imutável. Causas apontam para fatos anteriores na ordem confirmada. |
| Participação | fato, papel, pessoa ou organização, intervalo | Permite consultar biografias. Participar não basta para conhecer os detalhes. |
| Percepção | destinatário, instante de recepção, canal, campos autorizados, fidelidade, referência privada | Cria um episódio apenas quando o destinatário teve acesso. |
| Plano | pessoa, objetivo, revisão, passos, condição, prazo, custo previsto, reservas | Um passo vencido é revalidado contra o estado permitido naquele instante. |
| Operação | titular, recurso, quantidade, origem, destino, vínculo, identidade da operação | Os dois lados de uma transferência são publicados juntos. |
| Juízo | observador, pessoa avaliada, proposição local, versão, peso anterior, evidências reconhecidas | O observador pode mudar de ideia sem modificar o fato original. |
| Continuação | raiz, regras, mapa, agenda, cursores, restos, índices derivados identificados, pendências, respostas aceitas | Um processo novo consegue reconstruir o mesmo próximo passo. |

Armazenar colunas em páginas com tamanhos fixos, IDs estáveis e faixas `(início, quantidade)` para listas de causas, papéis e percepções. Separar tabelas de IDs de mapa, elenco local e pessoas persistentes. Registrar o mapeamento de elenco junto à cena. Validar tamanhos, versões, limites, referências e aritmética antes da publicação. Índices derivados podem ser reconstruídos de fatos e recibos confirmados na GPU.

### Como um instante avança

1. Selecionar o próximo vencimento ou limite solicitado. Avançar necessidades e recuperação emocional pelo intervalo percorrido, preservando restos inteiros. Uma pausa parada no mesmo instante não gera experiência.
2. Ler a revisão confirmada e propor transições. Ordenar pela regra de [RIT-01](<native-timeline.md>), fechar o conjunto de concorrentes e reservar saídas por contagem e soma de prefixos.
3. Resolver cada grupo com um dono de escrita. Validar conjuntamente lugar, acesso, autorização, recurso e compromisso. Uma etapa física pendente continua pendente até o resultado validado.
4. Emitir fatos, participações e percepções. Aplicar as avaliações privadas antes da próxima decisão que depende delas. As novas causas no mesmo segundo usam uma fase posterior ainda aberta. Se a regra requer nova tentativa, agendar o próximo prazo positivo. Rejeitar ciclos sem progresso.
5. Conferir invariantes e publicar uma única revisão. Se a capacidade ou a validação falhar, preservar a raiz anterior. A gravação durável tem confirmação própria. Consultas usam uma raiz confirmada e não consomem sorteios.

Usar segundos inteiros, quantidades e moedas na menor unidade definida pela receita. Intensidades usam pontos-base de 0 a 10.000 e vínculos dirigidos podem ter sinal. Nas fórmulas ilustrativas, `bp(a,b)` significa produto em largura verificada dividido por 10.000, com truncamento em direção a zero. Definir ordem, arredondamento, limites e restos por versão. Somar contribuições em acumulador largo antes de limitar a escala. Pesos e valores dos exemplos são hipóteses de ensaio, sem pretensão de medir psicologia humana.

## Fichas de implementação

### FUT-01

[Prova e limites de FUT-01](<../evaluation/poc/FUT-01.md>)

**Agenda por lotes e revalidação.** Dois clientes chegam à última porção no mesmo segundo. A ordem em que a GPU encontra os clientes deve ser irrelevante. Uma compra só pode vencer se continuar válida quando for executada.

O [relógio atual](<../../kernels/src/history/timeline.rs>) admite até 16 eventos por linha e resolve exclusão pontual. O [planejador da ETH Zürich](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/npc-engine-core/src/active_task.rs#L107-L116) ordena tarefas pelo término e [reconfere sua validade na expansão da busca](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/npc-engine-core/src/mcts.rs#L363-L387). Aproveitar esse princípio com a ordem do nosso relógio.

1. Agrupar prazos em páginas ordenadas. Uma redução encontra o menor prazo e a próxima fase. Contar e compactar na GPU todas as propostas do grupo, inclusive as que cruzam uma fronteira de página.
2. Manter a chave `(prazo, fase, recurso, prioridade decrescente, ator, ID)`. Recurso zero admite decisões independentes. Para recurso exclusivo, validar a elegibilidade de domínio antes de arbitrar a unidade. Uma reserva por intervalo pertence ao domínio que controla o bem.
3. Conservar a semântica de um bloco de sorteio do relógio por decisão, incluindo as derrotas. Calcular a posição pelo índice na sequência canônica. Uma mudança de ordem exige comparar o primeiro recibo divergente. O número de threads não participa do sorteio.
4. Se um grupo inteiro não couber, processar por uma redução entre páginas com resultado único ou recusar a candidata. Começar pela recusa explícita até demonstrar a equivalência da redução.

**Provas.** T1 comparar a agenda original e a nova até 16 entradas, com avanço direto e dividido. T2 colocar concorrentes nas posições 16 e 17, inverter as páginas e obter um vencedor. T3 invalidar uma tentativa antes do prazo e verificar nova decisão, sem duplicar cobrança nem criar um laço no mesmo segundo.

### FUT-02

[Prova e limites de FUT-02](<../evaluation/poc/FUT-02.md>)

**História por pessoa, local e papel.** Uma contratação aparece na história da padaria, da trabalhadora e do empregador. Um vizinho que passou na rua pode saber que Ana entrou no prédio e desconhecer seu salário.

O Neighborly registra [papéis](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/life_event.py#L38-L115) e [históricos pessoal e global](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/life_event.py#L320-L376). O Talk of the Town registra [onde a pessoa estava](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/whereabouts.py#L18-L36). Combinar essas estruturas com o [histórico nativo](<../../kernels/src/history/mod.rs>) e o [contrato de episódios](<village-episodes.md>).

1. Gravar um fato canônico. Gerar referências ordenadas por pessoa e papel, lugar e tempo, par dirigido de participantes e causa. Guardar permanências como intervalos `[entrada, saída)`. Uma passagem no limite pertence a um único intervalo.
2. Consultar por intervalo e ramo. Selecionar na GPU o prefixo ancestral até o corte e os fatos locais posteriores. Filtrar primeiro pela perspectiva e pelo instante em que cada campo ficou conhecido. Paginar apenas o resultado autorizado, com cursor vinculado a ramo, revisão, filtro e perspectiva.
3. Separar a consulta técnica autorizada, que segue a causalidade real, da pergunta a alguém na vila, que consulta seus episódios. Não entregar IDs ocultos, contagens globais ou lacunas de paginação que denunciem uma testemunha.
4. Salvar o diário, a agenda, os recibos e as referências necessárias para reconstruir índices em outro processo. Respeitar a pendência [DT-05](<../planning/technical-debt.md>) indicada em LIN-01 antes de alegar retomada de cena a frio.

**Provas.** T1 uma contratação com três papéis aparece uma vez por consulta pertinente. T2 uma notícia recebida no dia 8 fica ausente da perspectiva do dia 7. T3 abrir dois ramos no dia 5, consultar páginas em ordens diferentes e conferir isolamento do futuro e identidade das continuações sem intervenção.

### FUT-03

[Prova e limites de FUT-03](<../evaluation/poc/FUT-03.md>)

**Vizinhança e escuta na GPU.** Na feira, o balcão cheio aumenta o número de ouvintes possíveis. Uma conversa atrás da parede continua restrita. O custo cotidiano deve acompanhar os encontros locais, inclusive nas áreas distantes.

O FLAME GPU 2 mostra [mensagens espaciais entre agentes](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/examples/cpp/boids_spatial3D/src/main.cu#L120-L177) e [configuração do raio de consulta](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/examples/cpp/boids_spatial3D/src/main.cu#L346-L359). O Veloren distribui [relatos a personagens próximos](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/rtsim/src/rule/report.rs#L19-L46). Adaptar a busca inicial de candidatos aos [canais de escuta locais](<../../kernels/src/space/hearing.rs>).

1. Gerar pares ordenados `(local, recinto ou célula, pessoa)` a cada mudança de presença. Contar ocupantes e construir intervalos contíguos com soma de prefixos. O [mapa importado](<../../crates/engine/src/world_map.rs>) oferece lugares e rotas. Usar recintos, posições e barreiras apenas quando houver geometria declarada. Uma rota comercial não implica comunicação acústica.
2. Para uma fala, enumerar as faixas potencialmente audíveis, deduplicar candidatos e aplicar distância, barreira, volume, atenção e canal. A busca inicial precisa abranger todos os possíveis ouvintes. A avaliação final decide entre direto, fragmento e ausência.
3. Distinguir destinatários da fala dos demais ouvintes. Uma sala lotada pode superar a máscara local de oito atores de `Speech`. Manter a mesa de participantes da cena e processar testemunhas em páginas separadas, com um único fato e sem repetir o turno.
4. Medir candidatos examinados e ouvintes confirmados. Em distribuição esparsa, comparar a soma das vizinhanças com `N × (N − 1)`. Em uma praça cheia, o pior caso ainda pode ser quadrático. Processar todos os pares necessários ou recusar com diagnóstico de capacidade.

**Provas.** T1 comparar o índice com uma enumeração exaustiva na GPU em mapas pequenos, incluindo bordas de células. T2 variar uma porta e um sussurro com nove testemunhas potenciais, preservando a fala única. T3 repetir sem jogador presente, sob outra paginação, e comparar cada percepção.

### FUT-04

[Prova e limites de FUT-04](<../evaluation/poc/FUT-04.md>)

**Lares, empregos e rotinas mutáveis.** Ana mora com dois familiares e recebe no fim do turno. Perder o emprego afeta a renda, os lugares que frequenta e as pessoas que encontra. A demissão só chega ao conhecimento de terceiros por um canal válido.

Estudar os [eventos de vida do Neighborly](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/events/defaults.py) e as [rotinas do Talk of the Town](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/routine.py#L26-L80). Partir da [formação de lares](<../../kernels/src/home/foundation.rs>) e do [controle de moradia](<../../kernels/src/home/housing.rs>).

1. Registrar vínculos com início, fim, lugar e função. O estado de ocupação referencia o mapa imutável. Na geração, as mesmas colunas representam os locais criados pelo motor. Emprego, parentesco, residência e direito de movimentar uma conta são relações separadas.
2. Para cada jornada, emitir uma oportunidade de trabalho com duração, insumos, remuneração e janela de chegada. O morador compara a oportunidade com suas outras necessidades. Registrar presença e produção para permitir ao livro de contas liquidar apenas o trabalho concluído.
3. Ao encerrar o vínculo, invalidar turnos futuros dependentes. Preservar salários já adquiridos, dívidas e visitas passadas. Gerar novas oportunidades de busca de trabalho ou convivência, sem garantir resultado.
4. Uma receita com moradia para 100 e alimento acessível para 60 pode ser válida em crise. Declarar na receita a unidade e o horizonte da oferta. Relatar o déficit de 40 porções se cada pessoa precisar de uma naquele intervalo. Distinguir esse diagnóstico de vagas de moradia insuficientes quando a receita exige alojar todos.

**Provas.** T1 comparar o mapa fornecido antes e depois de formar os lares. T2 encerrar um emprego entre dois turnos e pagar somente o já realizado. T3 comparar duas continuações com a mesma semente e localizar o primeiro encontro que deixou de ocorrer por mudança de percurso.

### FUT-05

[Prova e limites de FUT-05](<../evaluation/poc/FUT-05.md>)

**Memória privada e evocação.** Uma dívida antiga pode pesar mais ao pedir crédito do que o café da manhã de hoje. O jogador deve conseguir ler a biografia dez vezes sem fazer Ana pensar dez vezes na dívida.

O Generative Agents [combina recência, importância e relevância e atualiza o último acesso](https://github.com/joonspk-research/generative_agents/blob/fe05a71d3e4ed7d10bf68aa4eda6dd995ec070f4/reverie/backend_server/persona/cognitive_modules/retrieve.py#L224-L267). Aqui a atualização fica reservada à experiência da pessoa. Usar [memória privada](<../../kernels/src/mind/memory.rs>) e [revisão de evidências](<../../kernels/src/mind/review.rs>) como base.

1. No recebimento, vincular episódio, instante, autor reconhecido, assunto, impacto, fidelidade e detalhes permitidos. Indexar por morador, contraparte reconhecida e assunto. Um detalhe já perdido fica indisponível mesmo que o arquivo técnico o conserve.
2. No início de uma decisão, reunir candidatos elegíveis até o corte. Calcular relevância pela interseção de pessoa, compromisso, assunto e lugar que a pessoa conhece. Normalizar para a mesma escala. Começar por categorias tipadas, dispensando vetores de texto e chamadas a modelos.
3. Experimentar `nota = bp(2000, recência) + bp(3000, importância) + bp(5000, relevância)`. Na ordem dessas parcelas, a dívida com `(1000,9000,10000)` soma 7.900. A refeição com `(10000,1000,0)` soma 2.300. Desempatar por instante de recepção e ID local. A quantidade máxima de lembranças usadas na escolha é parâmetro de comportamento versionado.
4. A inspeção do jogo executa uma projeção imutável. Uma evocação que reforça a lembrança exige uma causa simulada, como recontar o acontecimento. Registrar o reforço uma vez por episódio e causa. Uma redução de detalhes nunca apaga o fato.

**Provas.** T1 reproduzir a classificação numérica e inverter a preferência ao mudar o assunto. T2 consultar repetidamente, comparar agenda, lembranças, sorteios e próximo ato com o controle. T3 repetir o relato após o esquecimento do nome e verificar que a evocação não recupera a identidade oculta.

### FUT-06

[Prova e limites de FUT-06](<../evaluation/poc/FUT-06.md>)

**Emoções e personalidade em contexto.** Três pessoas ouvem a mesma recusa de crédito. Ana atribui a culpa a si mesma, o irmão julga que o comerciante foi injusto e a caixa teme perder o emprego se descumprir as regras. As reações dependem da avaliação privada e podem afetar a próxima conversa.

O [FAtiMA deriva emoções por avaliação do resultado e da responsabilidade](https://github.com/GAIPS/FAtiMA-Toolkit/blob/56b7cbd992f953cfe21a7b12cb1a0e6cdf6ccf9f/Assets/EmotionalAppraisal/OCCModel/OCCAffectDerivationComponent.cs#L13-L70). Mapear a ideia para [as dez emoções existentes](<../architecture/simulation-model.md#52-emoções>), a [recuperação no tempo](<../../kernels/src/disposition/affect.rs>) e a [formação de traços](<../../kernels/src/disposition/formation.rs>).

| Avaliação privada possível | Canal existente | Efeito candidato |
| --- | --- | --- |
| Meta atendida ou perda relevante | alegria ou tristeza | agradecer, buscar apoio |
| Ameaça futura ou surpresa de expectativa | medo ou surpresa | evitar risco, pedir explicação |
| Prejuízo atribuído a terceiro ou repulsa | raiva ou nojo | contestar, afastar-se |
| Exposição percebida ou dano que atribui a si | vergonha ou culpa | falar baixo, tentar reparar |
| Ameaça a vínculo ou repetição desinteressante | ciúme ou tédio | disputar atenção, sair da conversa |

1. Construir uma avaliação por pessoa e percepção com impacto na meta, responsabilidade atribuída, exposição percebida, novidade e confiança na interpretação. O autor real de uma mentira não entra como dado privilegiado.
2. Usar uma matriz assinada por avaliação e canal emocional. Como teste, uma perda de 6.000 com fidelidade 8.000 gera sinal de 4.800. Com fator de atribuição externa de 7.500, a contribuição de raiva é 3.600 antes da soma e dos limites. Guardar a explicação em diagnóstico privado.
3. Aplicar uma vez por recebimento. Somar o mesmo instante, integrar a recuperação pelo tempo civil e preservar o nível de base. Gratidão ou remorso podem surgir como combinação de interpretação, emoção e ato. Não é preciso ampliar o catálogo de dez canais para esse teste.
4. Modular o peso dos próximos objetivos e tons dentro de faixas versionadas. Diferenciar reação momentânea, tendência e traço estável. Atualizar tendências apenas com experiências elegíveis em dias distintos, conforme a [regra de formação](<village-traits.md>). Um observador recebe apenas sinais que conseguiu perceber.

**Provas.** T1 usar o mesmo ato com atribuições diferentes e verificar os canais previstos. T2 comparar recuperação direta e dividida por salvamento. T3 impedir que o reenvio de uma percepção forme um traço ou exponha ao observador o valor interno de culpa.

### FUT-07

[Prova e limites de FUT-07](<../evaluation/poc/FUT-07.md>)

**Objetivos, planos e tempo de viagem.** A pessoa quer comer. Pode ir para casa, comprar comida, pedir ajuda ou terminar um turno para receber. O caminho mais barato em moedas pode terminar depois do fechamento.

O Egregoria [compara vontades de casa, trabalho e alimentação](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/simulation/src/souls/human.rs#L190-L230). O Citybound [inclui viagem e horário na avaliação da oferta](https://github.com/citybound/citybound/blob/817de551d2bc96c90d0b7c74af4872454f42b44c/cb_simulation/src/economy/market/mod.rs#L193-L228). Reaproveitar [custos de agenda](<../../kernels/src/goal/cost.rs>) e [planos com compromissos](<../../kernels/src/plan/execution.rs>).

1. Separar necessidade, objetivo, alternativas conhecidas, ação tentada e consequência. Gerar candidatos apenas quando a pessoa conhece o método e os meios. Diferenciar acesso que ela acredita ter da passagem que a GPU verifica na execução.
2. Procurar rotas dirigidas de custo positivo. Para custos iguais, usar uma ordem total de caminhos, por exemplo a sequência lexicográfica de IDs de rota. Guardar só o primeiro passo e o custo restante se a rota puder ser reconstruída na mesma revisão. Invalidar previsões quando a pessoa descobrir um bloqueio.
3. Calcular `chegada = agora + viagem` e `fim = máximo(chegada, abertura) + atendimento`. Na hipótese de janela com conclusão permitida até o fechamento, uma loja a 12 minutos com 3 de atendimento é inviável se fechar em 10. A loja a 5 minutos com 2 de atendimento ainda serve.
4. Converter tempo, esforço, preço e risco para utilidade pela tabela do perfil. Comparar `benefício esperado + compromisso − custo total − risco`. Preservar as regras de escolha e os sorteios registrados do motor. Usar a mesma cotação para a mesma proposta. Uma consulta não sorteia uma nova preferência.
5. Ao vencer o passo, conferir pré-condições, reservas e interrupções. Na falha, registrar o motivo percebido, manter a necessidade e replanejar só o restante. Se nenhum meio for viável, aguardar uma mudança relevante ou o próximo prazo de necessidade.

**Provas.** T1 variar apenas o fechamento e observar a troca de loja. T2 bloquear a casa depois da partida, cobrar o tempo percorrido e preservar a fome. T3 remover a rota de volta e comprovar que conhecer a ida não cria o retorno.

**Experimento opcional.** Se uma decisão local falhar repetidamente em casos como trabalhar antes de comprar, comparar busca limitada de sequências com a seleção simples. Fixar profundidade e número de expansões por receita, estimar apenas com as crenças disponíveis e medir benefício por custo. Adotar busca mais cara somente com ganho observável.

### FUT-08

[Prova e limites de FUT-08](<../evaluation/poc/FUT-08.md>)

**Compra, retirada e consumo separados.** O [ciclo do pão no Egregoria](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/simulation/src/souls/desire/buyfood.rs#L58-L97) aguarda a transação e a chegada ao prédio para registrar alimentação. A extensão proposta distingue ainda o direito de retirada da posse física. Partir dos [lotes de inventário](<../../kernels/src/inventory/lots.rs>) e do [livro de mercado](<../../kernels/src/market/ledger.rs>).

| Transição | Caixa e mercadoria | Corpo e plano |
| --- | --- | --- |
| Oferta → reservada | Separar quantidade livre e reservar o meio de pagamento com validade | Ainda há fome |
| Reservada → paga | Debitar o comprador e creditar o vendedor uma vez. Vincular a unidade ao direito de retirada | Agendar deslocamento ou retirada local |
| Paga → retirada | Baixar a custódia do vendedor e acrescentar ao inventário do comprador | Permitir consumir, guardar ou transportar |
| Retirada → consumida | Debitar uma unidade do inventário e registrar destino de consumo | Reduzir fome pelo efeito da porção |
| Reservada → vencida | Liberar reserva não paga e bloqueio financeiro | Reavaliar alternativas |
| Paga → bloqueada | Manter a custódia e o direito já pago | Replanejar sem pagar de novo |

Exemplo com um pão a duas moedas. O comprador tem cinco e o vendedor dez. Após pagar, os caixas são três e doze. O estabelecimento tem zero unidades livres e uma em custódia. Se a porta fechar, os caixas continuam três e doze. Na retirada, a unidade sai da custódia e entra no inventário. Após comer, sai do inventário e aparece no total consumido. Em todos os passos há quinze moedas e uma unidade rastreável, contando o consumo.

Resolver no mesmo lote os conflitos pelo último item e pelo último saldo. Validar titular, versão da oferta, prazo e ID de operação antes de publicar qualquer lado. A política inicial proposta mantém a compra paga disponível para nova tentativa. Cancelamento exige uma operação compensatória autorizada que libere o lote e devolva as moedas conjuntamente. Se faltar saldo para o estorno, manter o direito pendente e informar o motivo. Uma compra a crédito usa a regra da PoC até a integração de FUT-11.

**Provas.** T1 disputar uma unidade com dois compradores e verificar todos os saldos. T2 salvar depois de pagar, bloquear o caminho, reabrir e retirar uma vez. T3 colocar cancelamento e retirada no mesmo instante, exigir um resultado terminal e conferir conservação inclusive quando a operação perde a disputa.

### FUT-09

[Prova e limites de FUT-09](<../evaluation/poc/FUT-09.md>)

**Preços aprendidos por cada pessoa.** Um viajante aceita pagar mais que uma moradora acostumada à feira. Depois de algumas compras, sua expectativa pode se aproximar da local. Uma família com pouco alimento pode aumentar o limite de uma oferta mesmo sem acreditar que o pão vale mais.

O [BazaarBot altera a faixa de preços conforme o resultado da negociação e os estoques](https://github.com/larsiusprime/bazaarBot/blob/f93df8b1fb1c78794a393a2f6b07af8c2fe6e44b/bazaarbot/Agent.hx#L97-L160). Conectar expectativas privadas ao [mercado de grãos](<village-market.md>) antes da [formação do preço de fechamento](<../../kernels/src/market/clearing.rs>).

1. Alocar registros esparsos por `(pessoa, produto, mercado conhecido)` com estimativa, incerteza, última observação e recibo. Partir de um intervalo no perfil de origem ou de uma primeira cotação percebida. Ausência de informação fica explícita.
2. Em uma compra observada de preço `p`, experimentar `m' = m + bp(p − m, aprendizado)` em centésimos de moeda internos à estimativa. Com `m = 700`, `p = 400` e aprendizado 2.500, a estimativa passa a 625. Arredondar apenas ao formar uma oferta na unidade aceita pelo mercado.
3. Uma negociação confirmada estreita a faixa até o mínimo configurado. Uma tentativa sem acordo amplia a incerteza. Se a loja estava fechada, registrar indisponibilidade sem inventar uma cotação. Decair a confiança com o tempo sem apagar o último preço lembrado.
4. Calcular o limite do comprador por estimativa, urgência, tempo de viagem e caixa autorizado. Para o vendedor, incorporar estoque e custo conhecido. Preservar mandato da conta, prioridade, desempate, reservas e liquidação. Um preço anunciado pode orientar a oferta, mas o livro só reconhece preço realizado após transação.

**Provas.** T1 dois agentes com conhecimentos diferentes apresentam lances diferentes para o mesmo pão. T2 anunciar, fechar sem acordo e negociar de fato produzem três leituras distinguíveis. T3 comparar preço fixo e adaptativo sob a mesma receita, medindo recusas, dispersão de ofertas, refeições realizadas e conservação. A convergência é hipótese a medir.

### FUT-10

[Prova e limites de FUT-10](<../evaluation/poc/FUT-10.md>)

**Conversas com vontades independentes.** Querer pedir fiado não obriga o comerciante a escutar, responder ou conceder crédito. Enquanto Ana procura palavras, outro cliente pode interromper, o atendente pode sair e uma testemunha pode ouvir só o tom.

O Ensemble separa [a vontade de iniciar uma ação](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/ensemble/ActionLibrary.js#L219-L240) da [disposição de quem responde](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/ensemble/Volition.js#L108-L140). Na nossa base, combinar o [catálogo de atos](<../../crates/engine/src/scene/catalog.rs>), a [separação entre intenção e recepção](<village-exchanges.md>) e a [projeção de testemunhas](<../../kernels/src/play/witness.rs>).

1. Cada pessoa gera propostas de turno com interlocutor, assunto, urgência, intenção e alternativas, inclusive silêncio e saída. Resolver disputas de atenção no instante antes de emitir qualquer fala. Guardar por que uma proposta foi preterida em diagnóstico privado.
2. Emitir ato, tom, tópico, intensidade e volume. Distinguir quem fala, destinatário individual ou grupo, pessoa mencionada e ouvintes incidentais. Mapear `(cena, posição local)` para pessoa estável e `(cena, fato local)` para fato mundial. Converter o tick da cena ao relógio em segundos com origem e passo versionados.
3. Calcular os recibos por presença, escuta e interpretação. Só o destinatário que percebeu termos suficientes pode responder àqueles termos. Um fragmento não revela valor, intenção ou dívida omitida. Quem ouviu pode depois iniciar outro turno por vontade própria.
4. O destinatário calcula sua disposição com base em recursos próprios, obrigação, confiança dirigida, lembranças acessíveis e custo social. Uma resposta pode ser `ACCEPT`, `REFUSE`, `ASK`, `OFFER`, `STAY_SILENT` ou `LEAVE`. Uma contraproposta gera nova versão dos termos.
5. Agendar duração, interrupções e retorno à rotina. Uma recusa é um fato social. A emissão de `ACCEPT` ainda exige a validação econômica de FUT-11 para criar uma obrigação financeira. Persistir o próximo turno quando a cena estiver aberta no corte.

**Provas.** T1 em “Maria, você viu João?”, Maria é a destinatária e João o assunto, mesmo se ele estiver presente. T2 variar só a distância de um terceiro, comparando direto, fragmento e ausência. T3 interromper entre pedido e resposta, reabrir e obter a mesma sequência de atos sem texto gerado.

### FUT-11

[Prova e limites de FUT-11](<../evaluation/poc/FUT-11.md>)

**Promessas, crédito e reparação.** Ana promete pagar na sexta-feira e não consegue. O padeiro pode decidir dar mais prazo, perdoar a mágoa e manter a cobrança. Uma vizinha que soube da demissão pode defender Ana sem ter autoridade para alterar a dívida.

O Aithena implementa [obrigações e execução](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L319-L405), [justificativas](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L411-L457) e [diferença entre opinião nova e a já aplicada](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L703-L734). Aproveitar nossos [limites privados de crédito](<../../kernels/src/credit/offer.rs>), [regras financeiras](<village-credit.md>) e [relações dirigidas](<village-relationships.md>).

| Registro independente | O que pode alterá-lo | O que permanece separado |
| --- | --- | --- |
| Termos e aceites | Proposta, contraproposta, aceite dos titulares ou recusa | Dinheiro e estoque |
| Direito e dívida financeira | Entrega financiada ou desembolso, pagamento, renegociação válida | Afeto, fofoca e perdão pessoal |
| Promessa e prazo | Compromisso ouvido, cumprimento verificado, vencimento ou justificativa | Conhecimento de quem não presenciou |
| Avaliação social | Evidências recebidas, correção, reparação percebida, escolha de perdoar | Razão financeiro e história original |

1. Identificar termos por credor, devedor, conta autorizada, bem, quantidade, valor, prazo e versão. Exigir aceites compatíveis. No caso piloto de venda a prazo, registrar entrega e criar direito e obrigação de mesmo valor juntos. Não criar moedas. Um pagamento de duas moedas numa dívida de cinco deixa três em ambos os lados.
2. Definir a fase do último pagamento válido no vencimento antes de avaliar atraso. Guardar o histórico da mora mesmo após quitação. Se houver renegociação, exigir os dois aceites sobre a versão ainda aberta. Reenvio idêntico devolve o recibo original.
3. Vincular a avaliação a `(observador, avaliado, proposição percebida)`. Guardar a contribuição sem saturação prematura. Se o peso provisório passa de −1.200 para −300, a diferença é +900. Uma entrega repetida aplica zero. Derivar a exibição limitada a partir do acumulador ou recalcular as parcelas ativas.
4. Manter essa opinião revisável separada da confiança já consolidada, da ofensa, da dívida moral e do perdão. A [regra existente de retratação](<../../kernels/src/relation/belief.rs>) conserva a ferida. Atraso justificado pode mudar a próxima oferta sem conceder perdão automático. Coeficientes novos exigem comparação com o perfil anterior para evitar punir duas vezes.

**Provas.** T1 promessa sem entrega não movimenta caixa nem cria dívida financeira. T2 pagamento parcial, quitação tardia e reenvio conservam caixa, direito, dívida e mora histórica. T3 mostrar justificativa apenas ao credor e verificar a revisão privada, o controle desinformado e a independência entre perdão e baixa financeira.

### FUT-12

[Prova e limites de FUT-12](<../evaluation/poc/FUT-12.md>)

**Rumores, fontes e correções.** Pedro ouviu que Ana não pagou. Ao repetir a história, ele omite a demissão. Carla entende que houve má-fé. Bruno conhece o motivo e a corrige no dia seguinte. Quem deixou a feira antes da correção conserva a versão anterior.

O Medieval Life Sim registra [emissor, ouvinte, assunto e credibilidade](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/src/social/GossipSystem.js#L29-L105) e [busca destinatários próximos](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/src/social/GossipSystem.js#L132-L155). O Aithena [atenua a confiança entre retransmissões](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L482-L550). Reutilizar o [contrato de crenças](<village-claims.md>) e o [registro de retransmissão](<../../kernels/src/chronicle/report.rs>).

1. Registrar a fala de relato como novo ato, com seu próprio instante, autor e recibo por pessoa. No arquivo técnico, guardar a raiz de transmissão, o recibo anterior e a ocorrência mencionada quando conhecida. Na cópia privada, guardar apenas a fonte identificável, a versão alegada e o detalhe ouvido.
2. Um ator só transmite o que podia recuperar ou uma afirmação deliberada resolvida pelo motor. Erro, omissão e mentira podem ter aparência idêntica. A classificação real e a origem oculta do boato são dados técnicos. Ouvir uma afirmação comprova que ela foi feita.
3. Aplicar o [peso de evidência existente](<../../kernels/src/mind/review.rs>). Para relato, `bp(fidelidade, 6500 + confiança / 4)`. Com fidelidade 8.000 e confiança 6.000, o peso é 6.400. Usar a fidelidade recebida para representar perda entre repasses, evitando descontar duas vezes a mesma incerteza.
4. Contar uma contribuição por origem reconhecida e agrupar ecos anônimos da mesma versão. Conservar dúvida em empate. Uma correção identifica o recibo local que substitui. Um relato retirado perde seu apoio, preservadas testemunhas independentes. Propagar a correção somente pelos novos atos que realmente acontecerem.
5. Atualizar a avaliação de FUT-11 uma vez por mudança observável. Registrar quando a mudança altera a decisão de comprar, oferecer crédito, evitar encontro ou procurar explicações. Limitar retransmissões pela atenção, duração e oportunidade de conversa da pessoa. Não disseminar instantaneamente para toda a rede.

**Provas.** T1 circular o mesmo relato por A → B → C → A sem fabricar uma confirmação independente. T2 uma segunda testemunha direta conserva sua contribuição após a retratação da primeira. T3 no mesmo dia, consultar uma pessoa antes e depois da correção e outra que não a ouviu. Conferir crença, oferta seguinte e saldo inalterado.

### FUT-13

[Prova e limites de FUT-13](<../evaluation/poc/FUT-13.md>)

**Controle físico durante a gameplay.** O mundo pode avançar por meses e parar quando Ana começa uma caminhada. Ao entrar na vila, o jogo pode animar a tentativa ou assumir uma etapa física. Abrir a câmera nunca altera quem tem autoridade sobre uma ação.

O Veloren distingue [movimento de personagens carregados e simulados](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/rtsim/src/rule/simulate_npcs.rs#L135-L166). Aqui a separação se aplica ao executor físico de cada tentativa. Mesmo longe do jogador, decisões, conversas e efeitos continuam sendo resolvidos individualmente.

1. Manter os modos de observação e de execução delegada separados por comando explícito. Na observação, o motor decide e conclui a caminhada. Na delegação, emitir [`PendingWalk`](<../../crates/engine/src/game.rs>) com `ActionKey { branch, revision, id }`, ator, destino, partida e duração esperada. A revisão é a de emissão da ação.
2. Ao pedir uma pausa condicional, parar na primeira fronteira confirmada que satisfaz o filtro permitido. Informar instante, revisão, motivo, pendências e novo cursor. Para delegação, parar na fronteira que exigiria o resultado. O tempo real de resposta do jogo não avança a vila.
3. Correlacionar `WalkReply` com a pendência. A GPU verifica tempo simulado, acesso e conflitos. Se a chegada vier atrasada, resolver prazos intermediários até o instante reportado. Uma reserva vencida pode invalidar a retirada. Recusar retorno que exigiria mudar uma revisão já publicada.
4. Registrar o recibo por chave e conteúdo. Repetição idêntica devolve o mesmo resultado. Conflito, revisão de emissão incorreta ou outro ramo resultam em recusa sem efeito. Ao bifurcar com uma pendência, reemitir a chave no ramo filho com vínculo à tentativa original. Reabrir o mesmo ramo conserva a chave.
5. Um bloqueio atualiza o conhecimento local e mantém fome e bens pagos. Trancar uma porta é uma proposta de alteração de acesso com validade e autorização, aplicada sobre o mapa. Consultar outra região ou fechar a interface não encerra uma pendência.

**Provas.** T1 comparar simulação autônoma e observada com a mesma entrada. T2 delegar, salvar, reabrir, devolver bloqueio duas vezes e exigir um único replanejamento. T3 cruzar respostas entre ramos e rejeitar ambas as chaves estranhas, preservando o original.

### FUT-14

[Prova e limites de FUT-14](<../evaluation/poc/FUT-14.md>)

**Descoberta de histórias e conflitos.** O jogo pergunta por que uma família evita uma padaria. A resposta pode ser uma dívida, um conflito comprovado ou uma suspeita ainda sem explicação. Cada resultado precisa apontar para a sequência que o sustenta.

O [reconhecedor de histórias do Talk of the Town](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/drama.py#L20-L131) procura padrões como rivalidades, amores não correspondidos e triângulos. Usar os índices de FUT-02 para encontrar situações já realizadas. O jogo escolhe se transforma uma situação em missão.

| Consulta candidata | Padrão mínimo | Cuidado de interpretação |
| --- | --- | --- |
| Dívida em aberto | emissão confirmada, vencimento e saldo residual positivo | Uma promessa isolada não gera saldo |
| Promessa descumprida | termos aceitos, prazo encerrado, obrigação ainda aberta sem cumprimento | Exibir justificativa só quando conhecida |
| Recusa ligada a conflito | dano percebido, mudança de juízo, decisão posterior citando aquela evidência | Sequência temporal sozinha não prova motivo |
| Rivalidade familiar ou comercial | vínculo familiar ou concorrência e atos hostis dirigidos nos dois sentidos em uma janela | Uma única acusação pode ser unilateral |
| Amizade assimétrica | relação dirigida em um sentido e avaliação oposta ou fraca no outro | Desconhecimento do lado oposto é inconclusivo |
| Relação reservada ou triângulo | vínculos afetivos dirigidos e evidências permitidas de três participantes | Exige um perfil com esses vínculos. Não inferir romance a partir de copresença |
| Rumor contestado | versões incompatíveis e respectivas cadeias de notícia | Distinguir o que foi ouvido do que foi provado |

1. Compilar cada padrão para predicados tipados sobre intervalo, papéis, vínculos e eventos. Aplicar autorização e corte temporal antes de fazer junções ou ranquear. Começar por dívida e recusa. Só habilitar outros padrões quando os fatos necessários existirem no perfil.
2. Selecionar os candidatos pelo índice mais restrito. Fazer junções temporais por IDs e intervalos, percorrer as causas permitidas e eliminar duplicatas pela sequência canônica de evidências. Para relações de três pessoas, cruzar vizinhanças dirigidas em vez de enumerar toda a população ao cubo.
3. Devolver tipo, intervalo, atores reconhecidos, evidências, lacunas permitidas e situação no corte. Se houver recibo de decisão, distinguir causa usada de contexto correlato. Um padrão sem suporte suficiente produz resultado inconclusivo ou vazio, conforme a autorização.
4. O consumidor pode ordenar as oportunidades por urgência, proximidade e interesse declarado na consulta. Não criar passado, missão, testemunha, conflito nem sorteio ao ler. Se o jogador agir, registrar um comando novo, sujeito às regras do mundo.

**Provas.** T1 achar um conflito com evidências e rejeitar uma coincidência sem causa. T2 não revelar um vínculo privado por texto, contagem ou ordenação. T3 consultar uma dívida antes e depois de quitada e manter intactos os dois recortes históricos.

### FUT-15

[Prova e limites de FUT-15](<../evaluation/poc/FUT-15.md>)

**Encenação externa dos diálogos.** A conversa aconteceu mesmo se o jogo nunca solicitar o texto. Ana pode falar de maneira formal em um jogo e coloquial em outro sem alterar sua dívida, o tom resolvido ou quem tomou conhecimento dela.

O Rundale tem testes para [isolar uma resposta inválida](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/limerick/crates/limerick-engine/tests/dialogue_candidate_quarantine.rs#L40-L108) e [distinguir destinatário de pessoa mencionada](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/limerick/crates/limerick-engine/tests/dialogue_recipient_routing.rs#L75-L145). Adaptar esses testes ao [contrato de fala do Hermeneutic Core](<../../crates/engine/src/scene/dialogue.rs>). A entrega do motor é um pacote de dados testado com um consumidor falso. O renderizador e a chamada real ao modelo pertencem ao jogo.

1. A GPU filtra o material por autorização. O apresentador habilitado pode receber `Speech` com autor, alvos, ato, tom, tópico, intensidade, volume e objeto autorizado. Para uma testemunha, usar somente `Observation::hearing()` e os sinais permitidos. Não unir essas duas respostas para preencher lacunas.
2. Vincular a encenação a ramo, revisão, fato, versão da perspectiva, idioma e estilo. Uma testemunha sem acesso ao valor recebe uma representação parcial, como um murmúrio. Ausência de percepção não produz uma fala disponível naquela perspectiva.
3. O consumidor valida envelope, identidade, destinatário, campos e referências antes de exibir. Manter valores de contrato, nomes e datas em campos controlados. Se a fidelidade literal for requisito, usar frases parametrizadas com espaços reservados. Validação estrutural de prosa livre não garante fidelidade semântica.
4. Saída vazia, inválida, tardia ou contraditória usa uma frase pronta ou representação parcial permitida. A resposta externa fica em registro de apresentação separado. O ato, o turno, o pagamento, as emoções e o diário da simulação já estavam resolvidos.
5. Se o jogo aceitar texto do jogador, convertê-lo em uma proposta tipada validada. Registrar a entrada aceita para repetição. A GPU decide viabilidade, vontade e resultado. Um pedido de empréstimo digitado não autoriza a transferência.

**Provas.** T1 comparar estado e próximo ato sem modelo, com duas formulações diferentes e com falha simulada. T2 recusar troca de sujeito, valor e chave de contexto. T3 isolar o texto completo e o fragmento em caches diferentes e impedir que uma resposta tardia atravesse ramo ou observador.

### FUT-16

[Prova e limites de FUT-16](<../evaluation/poc/FUT-16.md>)

**Duas histórias verificáveis no dia 15.** Executar uma vila de 100 pessoas por 30 dias. Abrir o mercado no dia 15 e comparar a vida de Ana com dois futuros possíveis. A primeira prova controla os estímulos. A segunda mede com que frequência os efeitos aparecem por decisões autônomas.

| Corte | Condição de ensaio | Evidência esperada |
| --- | --- | --- |
| Formação | Mesma receita, mapa, pessoas, recursos e regras nos dois caminhos | Geografia preservada, ocupação e restrições explicáveis |
| Dia 3 | Ana obtém uma refeição a crédito, com vencimento ao fim do dia 5 | Proposta, aceite, entrega e lançamentos vinculados |
| Dia 5, antes do turno | Salvar a revisão antes de uma decisão do empregador | Mesmo prefixo, mesmos saldos e pendências |
| Ramo A | O vínculo termina antes do turno | Sem salário daquele turno. Se faltar caixa no prazo, registrar atraso |
| Ramo B | Uma intervenção aceita preserva o vínculo | Trabalho realizado pode gerar salário e viabilizar pagamento. O motor ainda decide se Ana paga |
| Dias 6 a 8 | Uma testemunha relata o ocorrido. Outra tem acesso a informação adicional | Relato, interpretação, correção e diferença entre ouvintes, inclusive longe do jogador |
| Dia 15 | Consultar as duas vilas no mesmo mercado e pedir uma nova negociação | Comparar condições, lembranças consideradas, decisão, tom e ouvintes. Localizar a primeira diferença |
| Dia 30 | Avançar de novo em processo separado desde o dia 15 | Igualdade com o avanço direto de cada respectivo ramo, inclusive fora do mercado |

Para o caso controlado, escolher preços, estoques, prazos, rotas e oportunidades de encontro capazes de expor as regras. Registrar os comandos permitidos. Não inserir retroativamente uma demissão, um boato ou uma recusa no diário. Separar o efeito da intervenção do efeito de observar. Se Ana tomar a mesma decisão em ambos os ramos, verificar os pesos e as causas antes de concluir que houve defeito.

**Provas.** T1 repetir o caso controlado comparando fatos, créditos, oferta, fome, sentimentos, pendências e próximos sorteios de cada continuação. T2 no mesmo ramo, intervir numa porta depois de uma compra e explicar cada diferença a partir desse comando. T3 rodar um conjunto de sementes definido antes do ensaio autônomo e publicar também os mundos sem demissão, boato ou recusa.

## Configuração pelo jogo

**Contrato por etapas.** A primeira vila usa UNI-01 a 03. [UNI-04](#uni-04) acrescenta várias sociedades, políticas e fretes depois do MVP. Antes da entrega, o gerador recebe o mundo descrito pelo criador e preenche lacunas autorizadas. Durante a partida, o jogo informa o que representa e consulta o que a versão suporta. Todos os sistemas continuam ativos. A API unificada e o empacotamento ainda exigem implementação.

| Área | Base que existe | Contrato planejado |
| --- | --- | --- |
| Mundo e civilizações | [WorldMap](<../../crates/engine/src/world_map.rs>) recebe IDs, lotação e ligações dirigidas. O cenário declara população e crise. | Importar coordenadas, unidades, localidades e territórios por ID. Dizer o que é fixo, o que o motor pode gerar e quais limites de construção e circulação se aplicam. |
| Recursos e política | As [cotas do piloto](<../../crates/engine/src/village/mod.rs>) variam caixa, dispersão, negócios e recursos. | Traduzir riqueza em distribuição de recursos. Expressar políticas por regras observáveis, como tributo, permissão de circulação e fiscalização. Relatar parâmetros ainda sem suporte antes de gerar o mundo. |
| Pessoas existentes | O [morador](<../../crates/engine/src/resident.rs>) tem identidade e traços. [FUT-04](#fut-04) representa vínculos. | Associar o ID do jogo a uma pessoa persistente, residência, habilidades, funções iniciais e autoridade. Preservar personagens fornecidos, preencher apenas vagas permitidas e apontar conflitos de função ou capacidade. |
| Rotas e comércio | Um [itinerário](<../../crates/engine/src/world_map/travel.rs>) informa origem, destino, trechos, partida e chegada. O perfil de rotas usa até 16 locais e 32 ligações. | Distinguir caminho transitável de rota comercial. Informar cargas aceitas, capacidade, frequência, titulares e custo. Testar o efeito de uma interdição sobre tempo, entrega e estoque. |
| Locais e serviços | A [delegação](<../../crates/engine/src/delegation.rs>) permite resolver uma caminhada no motor ou aguardar o jogo. | Consultar quais ações a versão suporta e associar serviços a casas, mercados e órgãos públicos do jogo. Separar existência do serviço, representação visual e responsabilidade pela tentativa física. |
| Retorno ao consumidor | [FUT-13](#fut-13) protege a identidade da tentativa. [FUT-15](#fut-15) filtra o que cada observador vê. | Oferecer eventos ordenados por cursor com pessoa, partida, rota, destino, prazo, bloqueio e desfecho permitido. Retomar do último evento confirmado sem duplicar efeitos. |

**Exemplo para validar a proposta.** Um jogo fornece a casa, a feira e a prefeitura. Se o serviço solicitado existir e tiver representação, o jogo pode mostrar o trajeto. Se existir só na simulação, o jogo mostra a saída e o retorno por um ponto permitido. O motor contabiliza deslocamento, espera, ação e efeitos durante a ausência. Se ninguém puder prestar o serviço naquele momento, o morador pode esperar ou procurar outra solução. Um serviço desconhecido precisa de diagnóstico antes de iniciar. Um banco é apenas um exemplo hipotético.

O [pacote de execução](#exe-02) contém o mundo inteiro. Reproduzir uma viagem a partir do arquivo e acompanhar a mesma viagem ao vivo deve preservar IDs, horários e perspectivas até o corte.

## Uso pelo jogo

A API abaixo é **pseudocódigo de integração**. Hoje existem, entre outros, [`WorldMap::import`](<../../crates/engine/src/world_map.rs>), [`LocalGpu::advance_clock`](<../../crates/engine/src/clock.rs>), [`PendingWalk::correlate`](<../../crates/engine/src/game.rs>) e [`Speech::try_from`](<../../crates/engine/src/scene/dialogue.rs>). Os nomes agregados a seguir são propostas para o consumidor futuro.

```text
origem = abrir_pacote(mundo_calibrado)
origem.avançar_até(dia_5_antes_do_turno)
corte = origem.salvar()
alternativa = abrir_ramo(corte)
alternativa.propor(manutenção_do_emprego)
origem.avançar_até(dia_30)
alternativa.avançar_até(dia_30)

para cada mundo em [origem, alternativa]
    vista = mundo.consultar(dia_15, mercado, observador)
    atos = vista.conversas(dia_14, dia_15)
    motivos = vista.evidências_da_recusa_se_houver()
    cena = mundo.abrir_ramo(dia_15)
    cena.avançar_até(próxima_caminhada_delegável)
    pendência = cena.delegar_caminhada()
    arquivo = cena.salvar()
    sessão = reabrir_mesmo_ramo(arquivo)
    recibo = sessão.informar_resultado(pendência.chave, bloqueio)
    conferir(sessão.informar_resultado(pendência.chave, bloqueio) == recibo)
    sessão.avançar_até(dia_30)
    comparar_com_avanço_direto_do_mesmo_ramo(sessão)
```

Este exemplo dirigido exercita o controle de FUT-16 e a extensão de VIV-01. A prova de autonomia em MVP-01 deixa a escolha dos negócios com os moradores. O exemplo pressupõe propostas autorizadas e uma caminhada elegível para o teste de bloqueio. O consumidor real trata recusa, condição não alcançada, fim do intervalo e capacidade insuficiente. No pedido de histórico, `dia_14` e `dia_15` delimitam a janela de ontem. A consulta representa o que o observador podia saber no corte solicitado. Um comando para perguntar a alguém inicia uma nova interação.

| O jogo deseja | Operação proposta | Resposta mínima |
| --- | --- | --- |
| Encontrar a pessoa e entender seu passado | `history_of` e `events_between` | Participações e fatos autorizados no intervalo, com paginação |
| Investigar uma relação | `relationship_history` e `what_person_knows` | Histórico dirigido e versões acessíveis à perspectiva autorizada |
| Ler uma lembrança | `inspect_memory` | Cópia filtrada sem reforço da memória |
| Perguntar sobre a dívida | `propose_act` | Aceite ou recusa da tentativa, eventual evocação interna e atos posteriores |
| Exibir o que ocorreu | `actions_since` e `dialogue_since` | Movimentos confirmados e conteúdo autorizado desde um cursor |
| Achar oportunidades de história | `find_patterns` | Evidências de dívida, rivalidade, conflito familiar ou rumor contestado |
| Comparar futuros | `compare_branches` | Prefixo comum, primeira diferença observável e efeitos posteriores permitidos |

Guardar o escopo de autorização na sessão. O jogo não ganha acesso a memórias privadas por trocar o ID de um parâmetro. Para consultas comuns, o filtro de pessoa seleciona o assunto dentro da perspectiva permitida. A inspeção de causas internas pertence a uma sessão de diagnóstico autorizada.

## Medição e critérios de saída

**Comparação funcional.** Congelar mapa, perfil, entradas e semente. Comparar execução direta, observada, dividida, reaberta em novo processo e repetida com lotes permutados. Para a mesma história, comparar fatos ordenados, recibos privados, estado, cursores, restos de cálculo, agenda futura e primeiro sorteio seguinte. Para histórias distintas, localizar a primeira intervenção e seguir os vínculos causais. Identificadores próprios do ramo devem ser considerados ao comparar prefixos.

| Dimensão | Como medir | Como interpretar |
| --- | --- | --- |
| Autonomia | Contar tentativas de refeição com necessidade, alternativa considerada, duração e resultado rastreáveis | Uma compra disparada só pelo calendário não comprova escolha |
| Coerência social | Contar decisões afetadas por uma informação recebida e comparar com agentes sem recepção | Qualquer acesso a dado privado não recebido exige investigação |
| Economia | Reconciliar moeda, estoque livre, reserva, custódia, posse, produção, consumo, perdas, direitos e dívidas | Exigir diferença zero em cada balanço, incluindo recusa e reenvio |
| Emoções | Medir mudanças por canal, tempo de recuperação e influência nas escolhas sob uma única condição alterada | Separar resposta individual de estereótipos impostos pelo cenário |
| História | Comparar conversas fora do foco, cobertura de causas e efeitos de consultar repetidamente | Mesmo futuro para entradas iguais, zero acontecimentos criados pela leitura |
| Interatividade | Medir mediana e p95 de consulta, pausa, retomada e resposta física de ponta a ponta | Publicar tamanho da amostra, fila, transporte, cópia e custo do primeiro uso separadamente |
| Escala | Medir segundos simulados por segundo real, eventos por segundo, bytes por evento, pico de VRAM e crescimento do arquivo | Relatar população, densidade, atividade e período junto aos números |

1. No MVP, medir a vila de 100 pessoas por 30 dias. Depois do MVP, repetir em outra população admitida, por exemplo 300, conservando a duração. Comparar uma população dispersa e a mesma concentrada numa feira. Em outro ensaio, manter população e variar duração para isolar o custo da história. Os tamanhos são sugestões de teste.
2. Para cada perfil, estimar memória por soma de `quantidade × bytes por linha` de cada coluna, incluindo índices, buffers temporários, revisões simultâneas, reserva e saídas. Conferir a estimativa contra o pico observado. Sob pressão crítica, interromper a carga e conservar a última raiz válida.
3. Usar uma GPU de cada vez. Na qualificação de POR-02 após o MVP, testar Metal → CUDA e CUDA → Metal em processos separados e repetir o resultado no perfil original. Conferir os dados lógicos canônicos, identificar separadamente os binários e seguir a [qualificação física v3](<multiplatform-qualification.md>). Outros fabricantes precisam de adaptador, artefato e prova próprios.
4. Publicar hipóteses, sementes, cenário, versão de regras, hardware, tentativas com falhas, contagens e primeiro desvio. Nunca usar redução silenciosa da história individual, omissão de ouvintes ou mudança de personalidade como recurso de desempenho.
5. Medir em separado o valor de cada extensão. Para preços aprendidos, comparar com preço fixo e conferir se as diferenças de informação mudam lances e consumo. Se o custo crescer e a experiência continuar igual, manter a regra mais simples.

## Fontes e limites

As fichas citam trechos de código fixados por revisão. A tabela liga cada referência à licença declarada no repositório examinado. A pesquisa foi feita por leitura de código e testes disponíveis publicamente. Não houve execução comparativa dos projetos externos.

| Projeto | Referência técnica | Licença consultada | Fichas |
| --- | --- | --- | --- |
| NPC Engine da ETH Zürich | Planejamento temporal e revalidação | [MIT](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/LICENSE-MIT) ou [Apache-2.0](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/LICENSE-APACHE) | FUT-01, FUT-07 |
| Neighborly | Eventos biográficos e papéis | [MIT](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/LICENSE) | FUT-02, FUT-04 |
| Talk of the Town | Paradeiro, rotinas e padrões sociais | [MIT](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/LICENSE) | FUT-02, FUT-04, FUT-14 |
| FLAME GPU 2 | Mensagens espaciais em GPU | [AGPL-3.0](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/LICENSE.md) | FUT-03 |
| Veloren | Testemunhas e execução no mundo ativo | [GPL-3.0](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/LICENSE) | FUT-03, FUT-13 |
| Generative Agents | Seleção de memórias | [Apache-2.0](https://github.com/joonspk-research/generative_agents/blob/fe05a71d3e4ed7d10bf68aa4eda6dd995ec070f4/LICENSE) | FUT-05 |
| FAtiMA Toolkit | Avaliação emocional | [Apache-2.0](https://github.com/GAIPS/FAtiMA-Toolkit/blob/56b7cbd992f953cfe21a7b12cb1a0e6cdf6ccf9f/License.txt) | FUT-06 |
| Egregoria | Vontades, compra e deslocamento | [GPL-3.0](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/LICENSE) | FUT-07, FUT-08 |
| Citybound | Custo de viagem e abertura | [AGPL-3.0](https://github.com/citybound/citybound/blob/817de551d2bc96c90d0b7c74af4872454f42b44c/LICENSE.txt) | FUT-07 |
| BazaarBot | Estimativas individuais de preço | [MIT](https://github.com/larsiusprime/bazaarBot/blob/f93df8b1fb1c78794a393a2f6b07af8c2fe6e44b/LICENSE.txt) | FUT-09 |
| Ensemble | Intenção e aceitação social | [BSD de quatro cláusulas específica da Universidade da Califórnia](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/LICENSE.md) | FUT-10 |
| Aithena | Obrigações, evidência e opinião | [MIT](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/LICENSE) | FUT-11, FUT-12 |
| Medieval Life Sim | Cadeias de rumores e proximidade | [MIT](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/LICENSE) | FUT-12 |
| Rundale | Testes de destinatário e resposta inválida | [GPL-3.0](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/LICENSE) | FUT-15 |

A proposta é implementar as regras do AI Fantasy em Rust a partir dos comportamentos descritos e dos nossos testes. Não há incorporação de código, ativos ou dependências desses projetos. Qualquer reaproveitamento direto futuro pede revisão da licença do material específico e dos requisitos do repositório.
