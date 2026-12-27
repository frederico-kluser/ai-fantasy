# ROADMAP — Hermeneutic Core em Rust e GPU

**O produto é uma biblioteca Rust nativa que gera um Mundo Base na GPU.** Quem a usa escolhe uma semente, cria uma história, consulta o que aconteceu e continua a simulação a partir de uma revisão salva. O criador do próximo produto escolhe como apresentar esses dados.

**Replanejamento de 22/12/2026** · [Decisão arquitetural](<docs/architecture/adr/0090-native-gpu-engine.md>) · [Critérios bloqueantes](<docs/engineering/gpu-qualification.md>) · [Fila de tarefas](#dag) · [O que aproveitar do protótipo](#transição)

| Pergunta | Resposta para esta entrega |
| --- | --- |
| Onde recomeçar? | [Pausa de 23/12 e falha de retomada](#ponto-de-retomada-em-23122026). A próxima ficha formal é [VRM-01](<docs/planning/prompts/VRM-01.md>). Restam [128 de 136 fichas](#quanto-falta-por-marco). |
| Qual é o tamanho do plano? | 17 etapas, 136 tarefas em série, 408 cenários obrigatórios e 408 critérios de aceite. Cada linha abre sua ficha completa. |
| Quando poderei experimentar? | Os [exemplos históricos](<docs/engineering/native-migration.md>) já rodam na máquina de referência. [API-08](<docs/planning/prompts/API-08.md>) entrega o primeiro ciclo completo com um consumidor mínimo em Rust. [BAS-08](<docs/planning/prompts/BAS-08.md>) prova que uma base pronta continua por mais cinco anos. |
| O que encerra o trabalho? | [LIB-08](<docs/planning/prompts/LIB-08.md>) exige o pacote nativo verificado, os testes da placa, a recuperação comprovada e todos os critérios anteriores aprovados. |
| Qual máquina vale para o aceite? | Linux x86-64, NVIDIA GeForce RTX 4070 Laptop GPU, 8.188 MiB de VRAM reportada e capacidade de computação 8.9. Uma única carga supervisionada. |
| O que fica para depois? | A aplicação do usuário. Site, React, interface gráfica, renderização, narração, áudio, modelos de linguagem, servidor, integrações de jogos e loja ficam fora desta entrega. |

## Conversão do protótipo após RIG-08

A frente de [migração das simulações históricas](<docs/engineering/native-migration.md>) preserva o comportamento anterior em uma biblioteca Rust experimental. Há três cenários executáveis na GPU.

| Cenário | O que já se pode verificar | Limite atual |
| --- | --- | --- |
| [Ano de uma vila](<docs/engineering/native-migration.md#usar-a-biblioteca-e-o-observador-local>) | Gerar os fundadores, avançar o calendário, consultar turnos, contatos e contas, reabrir e continuar um recorte. | 100 a 300 fundadores até o dia 365. [Medição](<docs/evaluation/2026-12-23-port-village.md>) com até 64 vilas por lote e verificação separada de 32 continuações. |
| [Mês de dois lares](<docs/engineering/native-migration.md#primeiro-mês-no-contrato-histórico>) | Distinguir uma dívida vencida de um salário atrasado, reproduzir o dia 15 e comparar uma fala com a sua correção. | Fundação e agenda do experimento de 30 dias. |
| [Cenas e campanhas](<docs/engineering/native-migration.md#sessões-observação-e-ramos>) | Gerar um elenco, acompanhar decisões, consultar perspectivas privadas e reabrir o grupo depois de um intervalo. | Até oito cenas independentes e 64 entradas por cena no lote. |

Os [contratos das regras](<docs/engineering/native-rules.md>) e os [vetores](<eval/native/>) registram as comparações. A fila formal permanece em oito fichas integradas. As tarefas seguintes continuam exigindo as próprias provas, inclusive ao unir os cenários. O objetivo de um mundo contínuo por 50 anos permanece aberto.

### Ponto de retomada em 23/12/2026

**Desenvolvimento pausado por solicitação do mantenedor.** O estado mais recente e a lista do que falta estão na [parada de 27/12](#parada-em-27122026). A base integrada é `8dbe8f5`. A conversão está na branch `feat/port-legacy-engine-to-gpu`, com o motor ensaiado em `464940e`. Comece pelos [resultados e pelo diagnóstico pendente](<docs/evaluation/2026-12-23-port-verification.md>). A prioridade da retomada é resolver a falha ao continuar uma cena a frio. `VRM-01` continua como primeira ficha da fila, sem execução iniciada.

| Frente | Resultado preservado | O que o resultado permite afirmar |
| --- | --- | --- |
| Inventário | [447 funções públicas em 192 arquivos](<docs/engineering/native-exports.csv>) do protótipo, com origem, contrato e referências. | 298 ligadas a regras, 83 a composições, 49 a formato, 15 a suporte e 2 ao cliente. A equivalência integral ainda exige trajetórias e casos de erro. |
| Rust e GPU | 50 modos, [122 operações](<docs/evaluation/2026-12-23-port-operations.csv>), 48 famílias de regras e uma imagem de vila. Duas construções limpas reproduziram os 49 módulos PTX e seus manifestos. | 698 testes do workspace na revisão do motor. Cobertura do núcleo no host de 94,5% das linhas e 84,9% dos ramos. Mais um teste independente cobre os pares de controle. |
| Execução na RTX 4070 Laptop | [251 verificações de infraestrutura](<docs/evaluation/2026-12-23-port-verification.md#na-placa>), incluindo 100 ciclos repetidos e 15 falhas de sincronização induzidas. | 180 aceites e 71 recusas previstas. A execução manteve os limites de supervisão. |
| Regras herdadas | [16.391 casos e 345.055 chamadas](<docs/evaluation/2026-12-23-port-families.csv>), 109.304 pares alterados e 69.317 recusas estáveis. Comparação adicional de 122 pedidos sem campos com 122 vizinhos válidos. | Conferência de valores por módulo na GPU. As chamadas incompletas retornaram `Invalid` sem dados parciais. A integração de todas as regras em uma história contínua segue aberta. |
| Histórico e continuidade | 18.250 dias de calendário, 4.096 junções de históricos, 16.777.216 limiares de exposição e 16 receitas de vila. Reabertura de 64 cortes e avanço de 32. | A continuação anual coincidiu com a execução direta. A recusa de um arquivo alterado foi verificada. Os 18.250 dias são um teste de calendário. |
| Cenas e mês | [Sessões residentes](<docs/architecture/adr/0091-resident-scene.md>), [cache privado](<docs/architecture/adr/0092-private-jit-cache.md>) e [mês de dois lares](<docs/architecture/adr/0093-household-month.md>) com gravação e reabertura. | Há ensaios anteriores de campanhas, observação privada e retomada. A verificação atual de cena parou em `resume` depois de `write` e `read`. |
| Desempenho | [60 medições anteriores](<docs/evaluation/2026-12-23-port-village.csv>) no mesmo Linux. Para 64 vilas, mediana de 5.354 ms no TypeScript e 570 ms no Rust com GPU. Pico de RSS de 594 e 188 MiB, respectivamente. | Ganho de 9,39× em lote. Uma vila isolada levou 248 e 521 ms, respectivamente. Há custo de inicialização, transferência, leitura e gravação. O resultado vale para esse piloto. |

### Pendências antes de prosseguir

1. **Reproduzir e resolver o bloqueio de cena.** Na abertura do corte de cinco entradas, o supervisor devolveu `Late` e o cliente recebeu `Transport(Worker)`. Preservar o arquivo e usar a [série por etapa e os critérios de revalidação](<docs/evaluation/2026-12-23-port-verification.md#falha-em-aberto-na-retomada-da-cena>). Identificar o módulo e a causa com evidência. Manter os limites de segurança e a recusa de respostas tardias.
2. **Repetir a continuidade.** Exigir `write → read → resume → fork → observe → campaign → reunion` em processos distintos e depois conferir o mês salvo, a execução a frio, o cache privado e a ausência de vazamentos. Reabrir e continuar precisa produzir os mesmos bytes da execução direta. Um ramo alterado precisa manter o passado intacto.
3. **Fechar a equivalência do legado.** Revisar o índice por função, testar as composições ainda sem prova integrada e corrigir a [primeira divergência](<docs/evaluation/2026-12-27-legacy-comparison.md>). Ela foi encontrada em 27/12/2026. A GPU recusa vilas em que falta moeda para o empréstimo de abertura ou para a quitação dele. Preservar TypeScript como referência e manter os casos de [DIL-03, CUL-01 e TEC-01](<docs/engineering/native-migration.md#referências-das-ramificações-preservadas>). O [PR #158](https://github.com/frederico-kluser/ai-fantasy/pull/158) e sua branch permanecem separados.
4. **Repetir as medições e integrar.** Comparar os mesmos lotes e arquivos nos dois motores. Separar tempo de GPU, tempo total, RAM do grupo e VRAM. Revalidar os controles afetados e concluir a revisão da branch com os checks exigidos. Os resultados locais desta pausa ainda não conferem aceite formal a nenhuma outra ficha.

**Segurança na retomada.** Manter uma carga supervisionada por vez e [os limites de RAM e VRAM](#capacidade-e-interrupção). Uma tentativa foi interrompida preventivamente com 14.332 MiB de RAM disponíveis em queda rápida. A memória continuou caindo com a carga parada. O grupo só foi refeito após estabilização. Não executar cargas sob pressão ou com telemetria vencida.

### Parada em 27/12/2026

O trabalho parou a pedido do mantenedor. A fila continua em 8 de 136 fichas integradas. Nada desta etapa rodou na RTX 4070 Laptop.

**Decisão do mantenedor.** Hoje só uma prova na RTX libera a ficha seguinte. O [PR #174](https://github.com/frederico-kluser/ai-fantasy/pull/174) propõe que uma conferência funcional no Mac mini também libere, com no máximo oito fichas à espera da placa. Sem essa decisão, `VRM-02` e as seguintes dependem da sessão abaixo.

**Sessão na RTX, em Linux.** Três PRs e as pendências 1 e 2 esperam a mesma sessão.

| Frente | Estado | O que falta rodar na placa |
| --- | --- | --- |
| [`VRM-01`, PR #173](https://github.com/frederico-kluser/ai-fantasy/pull/173) | Código e provas no host prontos. `native` e `build` falham no CI até existir o recibo. | 42 medições e 4 recusas de memória. Depois, o commit do recibo. |
| [Empréstimo de abertura, PR #176](https://github.com/frederico-kluser/ai-fantasy/pull/176) | Correção pronta e CI verde. | Carga, contrato, despacho, `check_village` e `check_quotas`. |
| [Agenda, contadores, publicações e crédito, PR #178](https://github.com/frederico-kluser/ai-fantasy/pull/178) | Correção pronta e CI verde. | Carga, `check_history` e `check_rules` de `history`, `archive` e `credit`, com campos alterados e ausentes. |
| Pendências 1 e 2 | O rastreio por etapa da carga a frio já está na `main`. | Cena a frio, continuidade completa e mês salvo. |

O pacote da sessão fica fora do git, em `.work/rtx-session/` no computador do mantenedor. Ele ainda não inclui os três módulos do PR #178.

**Comparação do legado.** A busca por diferenças com entradas novas parou no meio. Os números vêm das funções do kernel compiladas para CPU e servem só de diagnóstico. Falta revisar cada caso e separar defeito do kernel de defeito do gerador de entradas. Nenhuma correção desta tabela está em PR.

| Regras | Linhas novas | Diferenças | Primeira leitura |
| --- | ---: | ---: | --- |
| `Service`, `Payroll` e `Contracted` | 22.464 | 811 | O kernel aceita trabalhador com conta de outro lar, cuidado inválido e registro de saúde vazio. Um rascunho de correção resolve duas sementes e deixa 34 diferenças na terceira. |
| `Produce` | 13.088 | 98 | O kernel aceita retomadas inválidas. |
| `Foundation`, `Housing` e `Visits` | 31.270 | 112 | Todas em `Housing`. O kernel aceita vendas sem título, despejo ou mudança autorizados. |
| `Activity` | 7.121 | 57 | 54 respostas têm valores diferentes. Causa desconhecida. |
| `Project` e `Episodes` | 13.896 | 90 | O kernel aceita notícias com uma palavra alterada. |
| `Ledger` | 4.097 | 35 | O kernel aceita vencimento com mês ou dia zero. |
| `Calendar`, `Registry`, `Lifespan` e `Census` | 37.914 | 22 | Todas em `Lifespan`. O kernel aceita uma vida com eventos inválidos. |
| `Mortality` | 16.492 | 21 | O kernel recusa um número de fato livre que esteja abaixo do contador. Há um rascunho de correção. |
| `Exchange` e `Interpret` | 579 | 57 | O kernel recusa encontros com nove atentos e alguns atos. Pode ser um limite de domínio. |
| `Skills` | 173.744 | 5 | O kernel recusa um apelido que volta depois que a cópia antiga some. |
| `Leisure` | 2.146 | 5 | Três casos já reproduzidos: ordem dos motivos em lugar cheio, reunião repetida e convite oculto. Há um rascunho de correção. |
| `Reflect` | 8.002 | 54 | Só o motivo da recusa difere. |

Não mostraram diferença `Inventory` (183.324 linhas), `Claims` e `Evidence` (35.923), `Relationship` (31.465), `Settle` (20.662), `Threshold` e `Thresholds` (2.880), cenas (1.500) e campanhas (1.841).

Ainda não receberam entradas novas `Draw`, `Counter`, `LedgerOfDraws`, `Branch`, `Contacts`, `Routine`, `Queue`, `Kinship`, `Births`, `Emotions`, `Justice`, `Formation`, `Values`, `Benefits`, `Material`, `Auction`, `Quote`, `Disburse`, `Consent`, `Streams`, `Clock`, `Text`, `Interpolation` e `Gather`.

**Ordem para retomar.**

1. Decidir o PR #174 ou fazer a sessão na RTX. Antes dela, acrescentar os módulos do PR #178 ao pacote.
2. Revisar a tabela acima, começando por folha, lazer e óbitos, que já têm rascunho. Cada correção leva linhas novas em `eval/native/`, o PTX oficial e a conferência no simulador.
3. Comparar as regras que ainda não receberam entradas novas.
4. Versionar uma amostra das entradas sorteadas de orçamento, plano, promessas e técnicas. Os geradores e os rascunhos estão fora do git, em `.work/legado-2026-12-27/`.

### Quanto falta por marco

A [fila formal](#dag) tem **8 de 136 fichas integradas (5,9%) e 128 restantes (94,1%)**, distribuídas por 16 etapas. São 384 cenários e 384 critérios vinculados às fichas restantes. Cada ficha vale uma unidade nesta contagem. O esforço e o tempo de desenvolvimento variam entre fichas.

| Próxima entrega | Etapas ainda necessárias | Fichas no trecho | Total pendente até o marco |
| --- | --- | ---: | ---: |
| Primeiro ciclo público pela biblioteca | VRM, DET, GEO, POP, SAV e API | 48 | 48 |
| Vila integrada por 50 anos | BIO, COG, TRC, ORG e VDA | 40 | 88 |
| Mundo Base no ano 50 e continuação até o ano 55 | LOC, ESC e BAS | 24 | 112 |
| Desempenho qualificado e distribuição da biblioteca | VEL e LIB | 16 | 128 |

## A experiência que o motor precisa permitir

Escolha um território com um rio, duas vilas e uma oficina. Gere cinquenta anos. No ano 32 uma família vende o moinho. O irmão conserva o trabalho por contrato e só conhece uma cláusula no ano seguinte. Ao abrir a base, consulte a propriedade, a dívida, a água usada, o emprego e o que o irmão podia saber em cada data. Uma aplicação externa poderá transformar esses registros em uma tela ou em uma história.

Continue até o ano 55. Em outro processo, abra a mesma base, consulte as lembranças do irmão e avance até a mesma data. Os dois percursos precisam chegar aos mesmos fatos, saldos, direitos, agenda e próximo sorteio. Crie um ramo e apresente uma oferta diferente. Somente o ramo poderá mudar, a partir da primeira consequência válida da nova entrada.

### O que compõe um Mundo Base

| Parte | O que fica disponível |
| --- | --- |
| Receita | Semente, dimensões, população inicial, catálogo de regras, perfis por escala e horizonte de formação. |
| Território | Células, relevo, bacias, estações, biomas, reservas, assentamentos e caminhos com custo e capacidade. |
| Sociedade | Habitantes, famílias, necessidades, memória, intenções, relações, cultura, instituições, conhecimento, bens e obrigações. |
| Passado observável | Fatos, causas, versões conhecidas, eventos em trânsito, lacunas, direitos por data e projeções autorizadas por perspectiva. |
| Futuro executável | Relógio, resto de cada cálculo, agenda, sorteios endereçados, contratos pendentes e dados suficientes para continuar sem gerar novamente a história. |
| Pacote | Manifesto versionado, páginas verificáveis, índices, checkpoints e diário. Uma base é imutável. Cada sessão grava as próprias diferenças. |

### Contrato público proposto

Os nomes representam operações da biblioteca que ainda será construída. O exemplo de integração será apenas um consumidor de teste. Nenhuma API exige HTTP, navegador ou conta.

| Operação | Entrada | Resultado observável | Falha que precisa ser testada |
| --- | --- | --- | --- |
| Avaliar capacidade | Receita e limites | Pico previsto por memória, reserva e perfil admitido | Recusa antes de reservar se qualquer teto for excedido. |
| Gerar | Receita aprovada e destino livre | Progresso e manifesto íntegro na data pedida | Cancelar no meio mantém a revisão durável anterior. |
| Abrir e observar | Raiz, ramo, data, perspectiva, filtro e cursor | Página de dados com revisão, unidades, causas e próximo cursor | Uma consulta antiga não recebe o conhecimento de amanhã. |
| Seguir mudanças | Cursor confirmado e limite de bytes | Efeitos publicados em ordem, com sinalização de lacunas | Leitor lento perde a posição na fila com aviso e pode reler o diário. |
| Avançar, pausar e retomar | Revisão esperada, identificador do pedido e destino | Último instante confirmado, trabalho pendente e motivo de parada | Repetição do pedido jamais duplica um fato. |
| Propor | Ator, ato permitido, validade e chave de repetição | Recibo de execução, espera ou recusa decidido na GPU | Nem o consumidor dono do mundo pode escrever diretamente um saldo. |
| Salvar, ramificar e continuar | Corte íntegro e área de escrita própria | Novo manifesto independente, com o mesmo passado | Erro de escrita, versão ou dispositivo preserva a base e os ramos irmãos. |

## Decisões

1. **Todo o código de produto em Rust.** Biblioteca, ferramentas nativas e kernels escritos em Rust. A primeira rota técnica é Rust para PTX em `sm_89`, com a API de driver da NVIDIA. O primeiro ensaio físico decide se a cadeia reproduzível satisfaz o contrato. [ADR 0090](<docs/architecture/adr/0090-native-gpu-engine.md>).
2. **100% da simulação na GPU.** Geração, seleção de eventos, sorteios, resolução de conflitos, escrita de estado, validação das transições, balanços, reconstrução e projeção de dados executam no dispositivo. A CPU valida o formato de entrada, gerencia recursos, submete trabalho, move bytes, supervisiona e faz I/O. Uma GPU indisponível impede criar ou avançar. Não há simulação alternativa na CPU.
3. **Resultado reproduzível.** Tempo lógico inteiro, sorteio por endereço, ordem total explícita e uma revisão publicada por vez. A ocupação da GPU, o relógio da máquina e o ritmo do observador não podem decidir o futuro. A exigência de 100% se refere à localização das regras. Utilização da placa, ganho e latência são medidos separadamente.
4. **Memória como condição de progresso.** Contar antes de reservar, separar revisão publicada e candidata, limitar páginas residentes e cópias em voo. Sem memória suficiente, preservar o último estado íntegro e explicar o limite. Parar é preferível a ocultar um morador, uma dívida ou uma escolha.
5. **A mesma história em várias escalas.** A localidade em foco acompanha indivíduos. Outras escalas podem usar agregados computados na GPU dentro do domínio comprovado. Fatos com efeito externo exigem continuidade conjunta. Reconstruções preservam fatos conhecidos e fixam as escolhas aceitas. Cada aproximação tem custo, erro e condições de uso declarados.
6. **História independente da apresentação.** Um encontro gera intenção, ação, gesto, omissão e consequências observáveis. A biblioteca entrega registros estruturados. Texto, imagem, áudio ou qualquer aplicação futura pertencem ao consumidor.

## Marcos

| Fim da etapa | O que já deve ser possível | O que ainda precisa ser demonstrado |
| --- | --- | --- |
| [03 · DET](#det) | Executar kernels Rust com controle de memória e repetir uma disputa em 18 combinações. | Fundar um território e uma sociedade. |
| [05 · POP](#pop) | Formar uma vila e resolver o primeiro mês na GPU. | Continuação em processo novo. |
| [07 · API](#api) | Criar, observar, salvar, reabrir e continuar usando só uma biblioteca Rust. | Integrar vida, relações, economia e poder no horizonte longo. |
| [12 · VDA](#vda) | Comprovar 50 anos com 100 e 300 habitantes iniciais, inclusive interrupções e retomadas. | Região, planeta e retorno ao indivíduo com fatos preservados. |
| [14 · ESC](#esc) | Cruzar escalas com um conjunto residente limitado. | Formação acelerada e compartilhamento de bases prontas. |
| [15 · BAS](#bas) | Distribuir uma cópia de teste, reabrir no ano 50 e seguir até o 55. | Ganho sustentado, instalação e limite de uso certificado. |
| [17 · LIB](#lib) | Entregar pacote e contrato independentes de cliente com desempenho demonstrado. | O consumidor define o próximo produto. |

## Contrato de execução

**Uma falha barra o desenvolvimento seguinte.** A fila é global. Um cenário sem execução, falha de ferramenta, prova ausente, limite ultrapassado ou resultado inconclusivo fecha a passagem. Enquanto a linha estiver bloqueada, só se trabalha no diagnóstico, correção e revalidação da primeira pendência. Não se inicia outra etapa para contornar uma falha.

1. Consulte a primeira linha sem aceite válido na versão integrada. Abra sua ficha e confira o [guia](<docs/planning/prompts/README.md>). Registre a lista de testes, as entradas, os valores esperados e a métrica antes de escrever código.
2. Trabalhe em uma branch por tarefa. Escreva o teste que falha para o comportamento central e para cada invariante nova. Faça os três ensaios da ficha e os controles cumulativos do [protocolo](<docs/engineering/gpu-qualification.md#controles-cumulativos>). Nenhum deles pode ir para o backlog.
3. Marque separadamente os três critérios na ficha. Ligue a linha à evidência versionada e ao PR. O [modelo de recibo](<docs/engineering/gpu-qualification.md#recibo-de-aceite>) identifica exatamente o que foi testado.
4. O aceite vale após integração na `main`, com todos os checks obrigatórios verdes. A próxima tarefa só se torna disponível quando todo o prefixo estiver comprovado. A revisão manual começa em RIG-01. [RIG-03](<docs/planning/prompts/RIG-03.md>) torna essa conferência executável e revisita as duas primeiras fichas.
5. Regressão descoberta depois reabre a primeira tarefa responsável e suspende as dependentes. Registre causa, menor reprodução, responsável e condição de retorno. Guarde o resultado ruim, corrija e repita os controles afetados na ordem original. Uma mudança de meta requer decisão registrada e medição nova.

| Estado | Significado |
| --- | --- |
| Disponível | Primeira ficha com todos os pré-requisitos válidos. O plano por si só não autoriza iniciar código. |
| Em andamento | Há uma branch ativa e uma lista de testes registrada. |
| Bloqueada | Existe pendência identificável. A coluna de evidência aponta o impedimento. |
| Aguarda | A ficha anterior ou alguma prova anterior ainda está pendente. |
| Concluída | Todos os critérios, controles e evidências passaram e a integração está confirmada. |

### Capacidade e interrupção

Os valores abaixo são limites de projeto a verificar na máquina indicada. O [protocolo de qualificação](<docs/engineering/gpu-qualification.md>) define contagem, amostragem, falhas, tempos de criação e latências.

| Recurso | Regra de operação |
| --- | --- |
| RAM disponível no Linux | Com 10 GiB ou menos, suspender novos lotes e recuar. Com 5 GiB ou menos, pressão crítica ou telemetria perdida, interromper imediatamente o executor. |
| VRAM | Teto de 5.120 MiB para o processo, respeitando também reserva mínima de 2.048 MiB livres para o restante da máquina. Vale o limite mais restritivo. |
| RAM do trabalho | Até 4.096 MiB de RSS do grupo monitorado, incluindo até 256 MiB de memória fixada para transferências. |
| Risco de travamento | Uma carga de cada vez, supervisor independente, lotes curtos. Ensaiar falta de memória por injeção de falhas e tetos artificiais. Nunca saturar a máquina para simular erro. |
| Dispositivo perdido | Fechar a admissão, descartar a candidata, sinalizar a última revisão durável. Reabrir somente após nova verificação. Nenhum reinício automático da placa. |

## DAG

A dependência imediata está em **Requer**. A ordem é transitiva, com uma única entrada e uma única saída. As fichas contêm o funcionamento, os testes, os critérios bloqueantes, a prova e a retomada. A tabela abaixo é a única fonte de estado da fila.

| Fundação técnica | Mundo e continuação | Sociedade | Escala e entrega |
| --- | --- | --- | --- |
| [01 · Rust e dispositivo](#rig) | [04 · Território](#geo) | [08 · Vida](#bio) | [13 · Região e retorno](#loc) |
| [02 · Memória](#vrm) | [05 · Povoamento](#pop) | [09 · Cognição](#cog) | [14 · Países e planeta](#esc) |
| [03 · Determinismo](#det) | [06 · Persistência](#sav) | [10 · Economia](#trc) | [15 · Mundo Base](#bas) |
| | [07 · Biblioteca](#api) | [11 · Instituições](#org) | [16 · Desempenho](#vel) |
| | | [12 · Vila integrada](#vda) | [17 · Distribuição](#lib) |

### RIG

**01 · Provar Rust na placa de referência.** Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

**Saída da etapa.** Fixar a revisão de ferramentas e do driver, fechar o contrato de entrada e executar um kernel escrito em Rust na RTX 4070 Laptop.

**Prova exigida.** Inventário, versões, código PTX gerado e recibo da placa.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [RIG-01](<docs/planning/prompts/RIG-01.md>) | Fixar o contrato do motor e os casos herdados | — | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-01-gpu.md>) · [#160](https://github.com/frederico-kluser/ai-fantasy/pull/160) |
| [RIG-02](<docs/planning/prompts/RIG-02.md>) | Isolar o workspace nativo | RIG-01 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-02-gpu.md>) · [#162](https://github.com/frederico-kluser/ai-fantasy/pull/162) |
| [RIG-03](<docs/planning/prompts/RIG-03.md>) | Impedir avanço com evidência incompleta | RIG-02 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-03-gpu.md>) · [#163](https://github.com/frederico-kluser/ai-fantasy/pull/163) |
| [RIG-04](<docs/planning/prompts/RIG-04.md>) | Proteger a máquina antes do primeiro despacho | RIG-03 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-04-gpu.md>) · [#164](https://github.com/frederico-kluser/ai-fantasy/pull/164) |
| [RIG-05](<docs/planning/prompts/RIG-05.md>) | Selecionar a GPU correta e recusar incompatibilidade | RIG-04 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-05-gpu.md>) · [#165](https://github.com/frederico-kluser/ai-fantasy/pull/165) |
| [RIG-06](<docs/planning/prompts/RIG-06.md>) | Compilar kernels Rust para a arquitetura medida | RIG-05 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-06-gpu.md>) · [#166](https://github.com/frederico-kluser/ai-fantasy/pull/166) |
| [RIG-07](<docs/planning/prompts/RIG-07.md>) | Conferir o contrato binário entre host e GPU | RIG-06 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-07-gpu.md>) · [#169](https://github.com/frederico-kluser/ai-fantasy/pull/169) |
| [RIG-08](<docs/planning/prompts/RIG-08.md>) | Provar o ciclo de vida do primeiro despacho | RIG-07 | Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-08-gpu.md>) · [#170](https://github.com/frederico-kluser/ai-fantasy/pull/170) |

### VRM

**02 · Garantir memória limitada e recuperação.** Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

**Saída da etapa.** Rejeitar um mundo grande demais antes da primeira escrita e sobreviver a uma falha em cada ponto de alocação.

**Prova exigida.** Planilha de bytes, curva de ocupação e matriz de falhas injetadas.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VRM-01](<docs/planning/prompts/VRM-01.md>) | Calcular o custo completo de um lote | RIG-08 | Disponível | — |
| [VRM-02](<docs/planning/prompts/VRM-02.md>) | Reutilizar arenas sem alocação no passo | VRM-01 | Aguarda | — |
| [VRM-03](<docs/planning/prompts/VRM-03.md>) | Impedir acesso a posições recicladas | VRM-02 | Aguarda | — |
| [VRM-04](<docs/planning/prompts/VRM-04.md>) | Conter transferências e leitores lentos | VRM-03 | Aguarda | — |
| [VRM-05](<docs/planning/prompts/VRM-05.md>) | Publicar uma revisão inteira por vez | VRM-04 | Aguarda | — |
| [VRM-06](<docs/planning/prompts/VRM-06.md>) | Recusar estouros de filas e falta de memória | VRM-05 | Aguarda | — |
| [VRM-07](<docs/planning/prompts/VRM-07.md>) | Interromper carga com trabalho pendente | VRM-06 | Aguarda | — |
| [VRM-08](<docs/planning/prompts/VRM-08.md>) | Auditar memória e sincronização do dispositivo | VRM-07 | Aguarda | — |

### DET

**03 · Resolver o tempo e os eventos com resultado reproduzível.** Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

**Saída da etapa.** Executar a mesma disputa na GPU com ordens e tamanhos de bloco distintos e localizar a primeira diferença induzida.

**Prova exigida.** Vetores canônicos, sequência de sorteios e rastro das fases de cada instante.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [DET-01](<docs/planning/prompts/DET-01.md>) | Fixar unidades, arredondamento e tempo civil | VRM-08 | Aguarda | — |
| [DET-02](<docs/planning/prompts/DET-02.md>) | Separar identidade de posição física | DET-01 | Aguarda | — |
| [DET-03](<docs/planning/prompts/DET-03.md>) | Endereçar sorteios pelo significado do evento | DET-02 | Aguarda | — |
| [DET-04](<docs/planning/prompts/DET-04.md>) | Ordenar propostas e reduzir sem corrida | DET-03 | Aguarda | — |
| [DET-05](<docs/planning/prompts/DET-05.md>) | Avançar por eventos até o instante solicitado | DET-04 | Aguarda | — |
| [DET-06](<docs/planning/prompts/DET-06.md>) | Resolver concorrência por bens, lugares e tempo | DET-05 | Aguarda | — |
| [DET-07](<docs/planning/prompts/DET-07.md>) | Selar fatos e estado futuro no dispositivo | DET-06 | Aguarda | — |
| [DET-08](<docs/planning/prompts/DET-08.md>) | Comparar reexecuções e localizar o primeiro desvio | DET-07 | Aguarda | — |

### GEO

**04 · Gerar o território do Mundo Base na GPU.** Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

**Saída da etapa.** Entregar um território com água, clima, recursos, regiões e fundações conectadas por rotas válidas, sem renderização.

**Prova exigida.** Mapas de células em formato de dados, balanços físicos e relatório de conectividade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [GEO-01](<docs/planning/prompts/GEO-01.md>) | Versionar a receita de fundação | DET-08 | Aguarda | — |
| [GEO-02](<docs/planning/prompts/GEO-02.md>) | Dividir a grade em blocos com fronteiras exatas | GEO-01 | Aguarda | — |
| [GEO-03](<docs/planning/prompts/GEO-03.md>) | Produzir relevo contínuo entre blocos | GEO-02 | Aguarda | — |
| [GEO-04](<docs/planning/prompts/GEO-04.md>) | Construir drenagem e reservas de água | GEO-03 | Aguarda | — |
| [GEO-05](<docs/planning/prompts/GEO-05.md>) | Evoluir estações e choques ambientais | GEO-04 | Aguarda | — |
| [GEO-06](<docs/planning/prompts/GEO-06.md>) | Relacionar biomas, reservas e regeneração | GEO-05 | Aguarda | — |
| [GEO-07](<docs/planning/prompts/GEO-07.md>) | Selecionar sítios e ligar rotas transitáveis | GEO-06 | Aguarda | — |
| [GEO-08](<docs/planning/prompts/GEO-08.md>) | Validar a geração completa do território | GEO-07 | Aguarda | — |

### POP

**05 · Fundar uma vila que funciona sozinha.** Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

**Saída da etapa.** Fundar 100, 200 e 300 habitantes e rodar o primeiro mês com duas famílias de controle, sem intervenção humana.

**Prova exigida.** Recenseamento inicial, recibos do primeiro mês e mapa de obrigações pendentes.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [POP-01](<docs/planning/prompts/POP-01.md>) | Distribuir os fundadores sem arredondar pessoas | GEO-08 | Aguarda | — |
| [POP-02](<docs/planning/prompts/POP-02.md>) | Criar famílias e vínculos de cuidado possíveis | POP-01 | Aguarda | — |
| [POP-03](<docs/planning/prompts/POP-03.md>) | Distribuir moradias, locais e direitos de acesso | POP-02 | Aguarda | — |
| [POP-04](<docs/planning/prompts/POP-04.md>) | Abrir livros de bens e saldos iniciais | POP-03 | Aguarda | — |
| [POP-05](<docs/planning/prompts/POP-05.md>) | Indexar contatos e obrigações por relevância | POP-04 | Aguarda | — |
| [POP-06](<docs/planning/prompts/POP-06.md>) | Resolver trajetos, presença e encontros | POP-05 | Aguarda | — |
| [POP-07](<docs/planning/prompts/POP-07.md>) | Organizar jornadas, refeições e repouso | POP-06 | Aguarda | — |
| [POP-08](<docs/planning/prompts/POP-08.md>) | Fechar o primeiro mês e as duas casas de controle | POP-07 | Aguarda | — |

### SAV

**06 · Salvar e continuar sem perder o futuro.** Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

**Saída da etapa.** Recuperar o mês de controle em processo novo, sobreviver a interrupções de escrita e abrir dois ramos isolados.

**Prova exigida.** Arquivo portátil, matriz de pontos de corte e comparação com avanço contínuo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [SAV-01](<docs/planning/prompts/SAV-01.md>) | Definir o formato portátil da campanha | POP-08 | Aguarda | — |
| [SAV-02](<docs/planning/prompts/SAV-02.md>) | Gravar comandos e consequências confirmadas | SAV-01 | Aguarda | — |
| [SAV-03](<docs/planning/prompts/SAV-03.md>) | Publicar checkpoints resistentes a interrupções | SAV-02 | Aguarda | — |
| [SAV-04](<docs/planning/prompts/SAV-04.md>) | Restaurar o estado executável em outra sessão | SAV-03 | Aguarda | — |
| [SAV-05](<docs/planning/prompts/SAV-05.md>) | Criar alternativas sem copiar o mundo inteiro | SAV-04 | Aguarda | — |
| [SAV-06](<docs/planning/prompts/SAV-06.md>) | Conter o crescimento do arquivo histórico | SAV-05 | Aguarda | — |
| [SAV-07](<docs/planning/prompts/SAV-07.md>) | Ler versões compatíveis e isolar migrações | SAV-06 | Aguarda | — |
| [SAV-08](<docs/planning/prompts/SAV-08.md>) | Recuperar a campanha após perda do contexto | SAV-07 | Aguarda | — |

### API

**07 · Observar e dirigir o avanço pela biblioteca.** Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

**Saída da etapa.** Uma aplicação Rust mínima, sem rede ou janela, cria, observa, pausa, salva, reabre e continua a mesma campanha.

**Prova exigida.** Contrato de chamadas, sequência de recibos e execução do consumidor externo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [API-01](<docs/planning/prompts/API-01.md>) | Expor o ciclo de vida da campanha | SAV-08 | Aguarda | — |
| [API-02](<docs/planning/prompts/API-02.md>) | Avançar até uma data, pausar e continuar | API-01 | Aguarda | — |
| [API-03](<docs/planning/prompts/API-03.md>) | Consultar uma revisão imutável | API-02 | Aguarda | — |
| [API-04](<docs/planning/prompts/API-04.md>) | Acompanhar fatos confirmados por cursor | API-03 | Aguarda | — |
| [API-05](<docs/planning/prompts/API-05.md>) | Rastrear a origem de uma mudança | API-04 | Aguarda | — |
| [API-06](<docs/planning/prompts/API-06.md>) | Permitir pedidos de um futuro consumidor | API-05 | Aguarda | — |
| [API-07](<docs/planning/prompts/API-07.md>) | Demonstrar que observar não altera a história | API-06 | Aguarda | — |
| [API-08](<docs/planning/prompts/API-08.md>) | Entregar o primeiro percurso completo sem interface | API-07 | Aguarda | — |

### BIO

**08 · Simular ciclos de vida e população.** Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

**Saída da etapa.** Reconciliar dez anos de vida individual, cuidados e migração com um balanço por localidade e uma linha do tempo por pessoa.

**Prova exigida.** Coortes, intervalos de exposição, registros de cuidado e balanço de entradas e saídas.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [BIO-01](<docs/planning/prompts/BIO-01.md>) | Atualizar idade, autonomia e capacidades | API-08 | Aguarda | — |
| [BIO-02](<docs/planning/prompts/BIO-02.md>) | Integrar alimentação, água, sono e higiene | BIO-01 | Aguarda | — |
| [BIO-03](<docs/planning/prompts/BIO-03.md>) | Registrar incapacidade, lesão e retorno à atividade | BIO-02 | Aguarda | — |
| [BIO-04](<docs/planning/prompts/BIO-04.md>) | Disputar tempo de cuidado no domicílio | BIO-03 | Aguarda | — |
| [BIO-05](<docs/planning/prompts/BIO-05.md>) | Registrar nascimento e continuidade familiar | BIO-04 | Aguarda | — |
| [BIO-06](<docs/planning/prompts/BIO-06.md>) | Encerrar uma vida preservando obrigações | BIO-05 | Aguarda | — |
| [BIO-07](<docs/planning/prompts/BIO-07.md>) | Mover residentes entre localidades sem dupla contagem | BIO-06 | Aguarda | — |
| [BIO-08](<docs/planning/prompts/BIO-08.md>) | Fechar a primeira década demográfica | BIO-07 | Aguarda | — |

### COG

**09 · Dar escolhas e perspectivas próprias aos moradores.** Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

**Saída da etapa.** Reproduzir uma divergência de comportamento causada pela história de vida e manter iguais os pares sem acesso à diferença.

**Prova exigida.** Linha de evidência por participante, escolhas explicáveis e pares cegos.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [COG-01](<docs/planning/prompts/COG-01.md>) | Filtrar percepção por lugar, época e atenção | BIO-08 | Aguarda | — |
| [COG-02](<docs/planning/prompts/COG-02.md>) | Manter memória, rumor, correção e esquecimento | COG-01 | Aguarda | — |
| [COG-03](<docs/planning/prompts/COG-03.md>) | Distinguir emoção, estresse, hábito e traço | COG-02 | Aguarda | — |
| [COG-04](<docs/planning/prompts/COG-04.md>) | Priorizar necessidades, lazer e princípios | COG-03 | Aguarda | — |
| [COG-05](<docs/planning/prompts/COG-05.md>) | Planejar e refletir com conhecimento incompleto | COG-04 | Aguarda | — |
| [COG-06](<docs/planning/prompts/COG-06.md>) | Simular encontros e conversas por atos estruturados | COG-05 | Aguarda | — |
| [COG-07](<docs/planning/prompts/COG-07.md>) | Sustentar confiança, conflito, reparação e ensino | COG-06 | Aguarda | — |
| [COG-08](<docs/planning/prompts/COG-08.md>) | Provar consequências da história de vida | COG-07 | Aguarda | — |

### TRC

**10 · Fechar a economia e a transmissão de patrimônio.** Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

**Saída da etapa.** Auditar uma década de produção, contratos, atrasos, propriedade e herança sem criação implícita de valor material.

**Prova exigida.** Partidas por unidade, titularidade por intervalo e reconciliação das duas famílias.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [TRC-01](<docs/planning/prompts/TRC-01.md>) | Conservar lotes e peças únicas em trânsito | COG-08 | Aguarda | — |
| [TRC-02](<docs/planning/prompts/TRC-02.md>) | Converter insumos e tempo em produção | TRC-01 | Aguarda | — |
| [TRC-03](<docs/planning/prompts/TRC-03.md>) | Contratar, medir jornada e remunerar | TRC-02 | Aguarda | — |
| [TRC-04](<docs/planning/prompts/TRC-04.md>) | Formar preços e liquidar ofertas concorrentes | TRC-03 | Aguarda | — |
| [TRC-05](<docs/planning/prompts/TRC-05.md>) | Conciliar orçamento, crédito e mora por contrato | TRC-04 | Aguarda | — |
| [TRC-06](<docs/planning/prompts/TRC-06.md>) | Transferir patrimônio mantendo direitos independentes | TRC-05 | Aguarda | — |
| [TRC-07](<docs/planning/prompts/TRC-07.md>) | Liquidar espólios entre gerações | TRC-06 | Aguarda | — |
| [TRC-08](<docs/planning/prompts/TRC-08.md>) | Auditar dez anos de economia doméstica | TRC-07 | Aguarda | — |

### ORG

**11 · Simular cultura, organização e inovação.** Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

**Saída da etapa.** Explicar a adoção ou recusa de uma técnica e separar seu efeito de uma venda, de uma notícia e da coerção.

**Prova exigida.** Vínculos temporais, decisões de adoção e incidência econômica por grupo.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [ORG-01](<docs/planning/prompts/ORG-01.md>) | Aprender e contestar costumes | TRC-08 | Aguarda | — |
| [ORG-02](<docs/planning/prompts/ORG-02.md>) | Formar e dissolver relações domésticas | ORG-01 | Aguarda | — |
| [ORG-03](<docs/planning/prompts/ORG-03.md>) | Conferir autoridade e delegação por ato | ORG-02 | Aguarda | — |
| [ORG-04](<docs/planning/prompts/ORG-04.md>) | Resolver vacância, sucessão e perda de poder | ORG-03 | Aguarda | — |
| [ORG-05](<docs/planning/prompts/ORG-05.md>) | Financiar e manter bens coletivos | ORG-04 | Aguarda | — |
| [ORG-06](<docs/planning/prompts/ORG-06.md>) | Inventar, praticar e transmitir técnicas | ORG-05 | Aguarda | — |
| [ORG-07](<docs/planning/prompts/ORG-07.md>) | Separar inovação, propriedade e conhecimento | ORG-06 | Aguarda | — |
| [ORG-08](<docs/planning/prompts/ORG-08.md>) | Verificar a mudança institucional por trajetórias | ORG-07 | Aguarda | — |

### VDA

**12 · Qualificar a vila por cinquenta anos.** Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

**Saída da etapa.** Aprovar a vila completa nos dois extremos de fundação, com os limites congelados, antes de ampliar a escala.

**Prova exigida.** Plano de amostra, campanha de cinquenta anos e parecer de validade com limites.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VDA-01](<docs/planning/prompts/VDA-01.md>) | Integrar ciclos materiais, pessoais e coletivos | ORG-08 | Aguarda | — |
| [VDA-02](<docs/planning/prompts/VDA-02.md>) | Ligar contagens coletivas a fatos individuais | VDA-01 | Aguarda | — |
| [VDA-03](<docs/planning/prompts/VDA-03.md>) | Separar pilotos e reservas de confirmação | VDA-02 | Aguarda | — |
| [VDA-04](<docs/planning/prompts/VDA-04.md>) | Medir um ano completo de vila na RTX | VDA-03 | Aguarda | — |
| [VDA-05](<docs/planning/prompts/VDA-05.md>) | Comparar cinquenta anos diretos e retomados | VDA-04 | Aguarda | — |
| [VDA-06](<docs/planning/prompts/VDA-06.md>) | Executar a confirmação fechada de cinquenta anos | VDA-05 | Aguarda | — |
| [VDA-07](<docs/planning/prompts/VDA-07.md>) | Comparar as vilas gêmeas ao longo de décadas | VDA-06 | Aguarda | — |
| [VDA-08](<docs/planning/prompts/VDA-08.md>) | Decidir a passagem da vila à região | VDA-07 | Aguarda | — |

### LOC

**13 · Simular regiões e retornar a uma localidade.** Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

**Saída da etapa.** Comparar detalhe integral e transição reduzida na GPU incluindo certificação, custo de retorno, suporte e reabertura de uma história aceita.

**Prova exigida.** Restrições conjuntas, distribuição de passados, custos e comparação cega.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [LOC-01](<docs/planning/prompts/LOC-01.md>) | Portar os controles finitos de histórias possíveis | VDA-08 | Aguarda | — |
| [LOC-02](<docs/planning/prompts/LOC-02.md>) | Separar trajetórias detalhadas e perfis regionais | LOC-01 | Aguarda | — |
| [LOC-03](<docs/planning/prompts/LOC-03.md>) | Propor transições regionais com suporte declarado | LOC-02 | Aguarda | — |
| [LOC-04](<docs/planning/prompts/LOC-04.md>) | Vincular localidades numa única decisão de fronteira | LOC-03 | Aguarda | — |
| [LOC-05](<docs/planning/prompts/LOC-05.md>) | Atribuir eventos individuais no retorno | LOC-04 | Aguarda | — |
| [LOC-06](<docs/planning/prompts/LOC-06.md>) | Reconstruir obrigações, cotidiano e vida mental | LOC-05 | Aguarda | — |
| [LOC-07](<docs/planning/prompts/LOC-07.md>) | Consolidar o retorno sem reescrever o passado | LOC-06 | Aguarda | — |
| [LOC-08](<docs/planning/prompts/LOC-08.md>) | Medir ganho e fidelidade na troca de escala | LOC-07 | Aguarda | — |

### ESC

**14 · Ampliar de regiões a países e planeta.** Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

**Saída da etapa.** Simular a carga mundial de referência sem duplicar eventos entre escalas, com páginas residentes limitadas e retorno comprovado.

**Prova exigida.** Balanços entre escalas, custo de troca de foco, uso de páginas e limites de validade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [ESC-01](<docs/planning/prompts/ESC-01.md>) | Representar fronteiras, países e jurisdição | LOC-08 | Aguarda | — |
| [ESC-02](<docs/planning/prompts/ESC-02.md>) | Distinguir coerção, direitos e saída de instituições | ESC-01 | Aguarda | — |
| [ESC-03](<docs/planning/prompts/ESC-03.md>) | Simular acordos, conflitos e efeitos materiais | ESC-02 | Aguarda | — |
| [ESC-04](<docs/planning/prompts/ESC-04.md>) | Validar países antes da agregação mundial | ESC-03 | Aguarda | — |
| [ESC-05](<docs/planning/prompts/ESC-05.md>) | Gerar transições mundiais e choques comuns | ESC-04 | Aguarda | — |
| [ESC-06](<docs/planning/prompts/ESC-06.md>) | Sincronizar relógios e trocar a cidade em foco | ESC-05 | Aguarda | — |
| [ESC-07](<docs/planning/prompts/ESC-07.md>) | Simular mundos além da memória residente | ESC-06 | Aguarda | — |
| [ESC-08](<docs/planning/prompts/ESC-08.md>) | Conferir múltiplas histórias e a troca de escala | ESC-07 | Aguarda | — |

### BAS

**15 · Produzir um Mundo Base pronto para continuar.** Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

**Saída da etapa.** Gerar, transportar, abrir duas vezes e continuar um Mundo Base imutável com anos de história, agenda e provas de integridade.

**Prova exigida.** Manifesto de base, cronologia de geração, custos frios e comparações de continuidade.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [BAS-01](<docs/planning/prompts/BAS-01.md>) | Contratar o mundo de entrega e sua data inicial | ESC-08 | Aguarda | — |
| [BAS-02](<docs/planning/prompts/BAS-02.md>) | Gerar múltiplas sementes com isolamento de campanhas | BAS-01 | Aguarda | — |
| [BAS-03](<docs/planning/prompts/BAS-03.md>) | Pré-simular anos até o início da observação | BAS-02 | Aguarda | — |
| [BAS-04](<docs/planning/prompts/BAS-04.md>) | Indexar datas, habitantes e acontecimentos da base | BAS-03 | Aguarda | — |
| [BAS-05](<docs/planning/prompts/BAS-05.md>) | Congelar e conferir a base reutilizável | BAS-04 | Aguarda | — |
| [BAS-06](<docs/planning/prompts/BAS-06.md>) | Continuar uma base por sessões independentes | BAS-05 | Aguarda | — |
| [BAS-07](<docs/planning/prompts/BAS-07.md>) | Reduzir tempo até a primeira consulta e o primeiro passo | BAS-06 | Aguarda | — |
| [BAS-08](<docs/planning/prompts/BAS-08.md>) | Provar que a entrega continua além do horizonte | BAS-07 | Aguarda | — |

### VEL

**16 · Otimizar e medir o custo real na RTX.** Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

**Saída da etapa.** Aprovar tempo ponta a ponta, vazão, latência de observação, memória e estabilidade prolongada na placa de referência.

**Prova exigida.** Amostras brutas pareadas, rastros de GPU e relatório com limites e dispersão.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [VEL-01](<docs/planning/prompts/VEL-01.md>) | Congelar o ponto de comparação antes de otimizar | BAS-08 | Aguarda | — |
| [VEL-02](<docs/planning/prompts/VEL-02.md>) | Determinar onde tempo e memória são gastos | VEL-01 | Aguarda | — |
| [VEL-03](<docs/planning/prompts/VEL-03.md>) | Reduzir bytes por entidade e acesso disperso | VEL-02 | Aguarda | — |
| [VEL-04](<docs/planning/prompts/VEL-04.md>) | Agrupar despachos sem perder capacidade de parar | VEL-03 | Aguarda | — |
| [VEL-05](<docs/planning/prompts/VEL-05.md>) | Sobrepor cópias e gravação com cálculo independente | VEL-04 | Aguarda | — |
| [VEL-06](<docs/planning/prompts/VEL-06.md>) | Medir aceleração real da criação da base | VEL-05 | Aguarda | — |
| [VEL-07](<docs/planning/prompts/VEL-07.md>) | Demonstrar estabilidade sob criação e descarte repetidos | VEL-06 | Aguarda | — |
| [VEL-08](<docs/planning/prompts/VEL-08.md>) | Certificar a revisão otimizada em reserva inédita | VEL-07 | Aguarda | — |

### LIB

**17 · Entregar o motor independente de qualquer cliente.** Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

**Saída da etapa.** Em instalação limpa, um projeto externo abre, consulta, salva e continua o mundo só pela API publicada. Toda a qualificação é reproduzível.

**Prova exigida.** Pacote candidato, consumidor independente, matriz de compatibilidade e parecer final.

| Ficha | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| [LIB-01](<docs/planning/prompts/LIB-01.md>) | Estabilizar a superfície pública em Rust | VEL-08 | Aguarda | — |
| [LIB-02](<docs/planning/prompts/LIB-02.md>) | Permitir configurações externas sem executar código alheio | LIB-01 | Aguarda | — |
| [LIB-03](<docs/planning/prompts/LIB-03.md>) | Provar usos futuros com consumidores de dados | LIB-02 | Aguarda | — |
| [LIB-04](<docs/planning/prompts/LIB-04.md>) | Endurecer a leitura de arquivos e pedidos externos | LIB-03 | Aguarda | — |
| [LIB-05](<docs/planning/prompts/LIB-05.md>) | Preparar uma distribuição mínima e identificável | LIB-04 | Aguarda | — |
| [LIB-06](<docs/planning/prompts/LIB-06.md>) | Retirar o protótipo da cadeia de entrega | LIB-05 | Aguarda | — |
| [LIB-07](<docs/planning/prompts/LIB-07.md>) | Ensaiar instalação, atualização e reversão | LIB-06 | Aguarda | — |
| [LIB-08](<docs/planning/prompts/LIB-08.md>) | Emitir o parecer final do Hermeneutic Core | LIB-07 | Aguarda | — |

## Transição

A [fotografia do roteiro anterior](<ROADMAP-legacy.md>) conserva os 125 IDs, os prompts e as provas da rodada TypeScript. Na revisão `e7da73d` do protótipo, 60 tarefas haviam entrado na `main`. Elas fornecem exemplos e resultados de comparação. A contagem nativa considera apenas as fichas integradas do roteiro atual. O protótipo permanece consultável até a retirada controlada em [LIB-06](<docs/planning/prompts/LIB-06.md>).

| Trabalho salvo em 22/12/2026 | Uso no plano nativo |
| --- | --- |
| [CUL-01 · PR #158](https://github.com/frederico-kluser/ai-fantasy/pull/158) em `a5f6322`, aberto na revisão deste plano | Usar o cenário das normas e da influência em [ORG-01](<docs/planning/prompts/ORG-01.md>). A integração desse PR deixou de ser pré-requisito do roteiro. |
| DIL-03 em `e4ab18c` e TEC-01 em `30bd331` | Portar os pares de histórias para [COG-08](<docs/planning/prompts/COG-08.md>) e o [caso do inventor](<docs/planning/retomada-2026-12-22-inventor.patch>) para [ORG-06](<docs/planning/prompts/ORG-06.md>). |
| ECO-07 em `01a3fc9` e correção de RET-00 em `9bd7702` | Reutilizar os requisitos de propriedade em [TRC-06](<docs/planning/prompts/TRC-06.md>) e os casos de extremidades em [LOC-01](<docs/planning/prompts/LOC-01.md>). |
| OBSERV-03 em `a939150` | Preservar as comparações e lacunas em [VDA-02](<docs/planning/prompts/VDA-02.md>). O painel web fica no acervo. |
| Medições do Mac mini, pilotos, reservas e avaliações humanas | Manter identificados como históricos. As medições de aceite são novas, na RTX. O Mac mini pode conferir documentos e dados. |
| Tarefas de site, encenação, IA, autoria e integração visual | Retiradas do produto. [API](#api) e [LIB](#lib) oferecem ao futuro cliente atos, projeções e causas em dados estruturados. |

As pontas locais acima constam no [inventário da pausa](<ROADMAP-legacy.md#trabalho-salvo>). Um clone do remoto pode não conter essas branches. Antes de extrair casos, confira os objetos disponíveis e a procedência da cópia local. Não misture o código das pontas antigas com o workspace nativo.

## Protocolos de decisão

A [pesquisa sobre os mecanismos](<docs/planning/research-findings.md>) continua útil para escolher experiências. O [protocolo nativo](<docs/engineering/gpu-qualification.md>) rege sua execução e seu aceite.

### E1

Dois lares e um moinho. [POP-08](<docs/planning/prompts/POP-08.md>) executa o mês, [SAV-04](<docs/planning/prompts/SAV-04.md>) retoma o dia 15 e [TRC-08](<docs/planning/prompts/TRC-08.md>) confere a década. [Cenário original](<ROADMAP-legacy.md#e1>).

### E2

Separar a mudança de proprietário, a notícia e a oferta de inovação com as mesmas oportunidades de sorteio. [ORG-07](<docs/planning/prompts/ORG-07.md>) mede o mecanismo e [VDA-07](<docs/planning/prompts/VDA-07.md>) compara décadas. [Cenário original](<ROADMAP-legacy.md#e2>).

### E3

O retorno a uma cidade precisa preservar os fatos externos e atribuir probabilidades corretas aos passados possíveis. [LOC-07](<docs/planning/prompts/LOC-07.md>) publica apenas uma trajetória reexecutada. [Cenário original](<ROADMAP-legacy.md#e3>).

#### Referência finita

[LOC-01](<docs/planning/prompts/LOC-01.md>) verifica os [casos exatos e massas](<ROADMAP-legacy.md#referência-finita>) antes de qualquer redução de escala. Possibilidade, probabilidade e falta de orçamento têm diagnósticos próprios.

### E4

[LOC-08](<docs/planning/prompts/LOC-08.md>) compara a previsão, a reconstrução e o custo total da troca de escala. Inclui falhas, preparação, certificação e retorno frio. [Cenário original](<ROADMAP-legacy.md#e4>).

### Correspondência com os marcos antigos

Os identificadores a seguir preservam os atalhos usados pelas decisões anteriores. Eles não participam da fila de execução.

#### P00

[Fundação e pesquisa anteriores](<ROADMAP-legacy.md#p00>). A nova contratação de evidências começa em [RIG](#rig).

#### LAR-07

[Primeiro mês do protótipo](<ROADMAP-legacy.md#lar-07>). O ensaio correspondente está em [POP-08](<docs/planning/prompts/POP-08.md>).

#### INT-01

[Intenção de reparar](<docs/planning/prompts/INT-01.md>). A consequência durável passa para [COG-07](<docs/planning/prompts/COG-07.md>).

#### GRP-01

[Oportunidade de falar](<docs/planning/prompts/GRP-01.md>). A disputa de turno passa para [COG-06](<docs/planning/prompts/COG-06.md>).

#### DIA-01

[Ecos de relatos](<docs/planning/prompts/DIA-01.md>). A revisão de crenças passa para [COG-02](<docs/planning/prompts/COG-02.md>).

#### COR-01

[Reação e corpo](<docs/planning/prompts/COR-01.md>). Os efeitos persistentes passam para [BIO](#bio) e [COG](#cog).
