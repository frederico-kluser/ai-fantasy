# Qualificação do motor Rust na GPU

**Versão 1 proposta em 22/12/2026.** Este protocolo integra o [ROADMAP](<../../ROADMAP.md>) e a [decisão 0090](<../architecture/adr/0090-native-gpu-engine.md>). Os limites são **metas bloqueantes de engenharia**. Ainda não há resultado de simulação nativa. O registro de uma placa e a disponibilidade de um compilador não comprovam velocidade, correção ou segurança.

## Como decidir se pode avançar

Cada ficha tem três testes numerados T1 a T3 e três critérios A1 a A3, em ordem de leitura. Todos são obrigatórios. Os controles cumulativos aplicáveis são exigidos além dos critérios específicos. Registrar os subcasos de cada teste separadamente. Um teste com 18 combinações passa somente com 18 resultados aprovados.

| Situação | Decisão |
| --- | --- |
| Primeiro ID sem aceite, prefixo completo na main, sem impedimento | Pode ser iniciado quando o desenvolvimento estiver autorizado. |
| Um valor fora do limite, teste instável, caso omitido, resultado inconclusivo, versão incompatível ou falha mascarada por repetição | Bloquear o ID e todo o desenvolvimento posterior. Conservar a tentativa e o menor caso. |
| Ferramenta ausente, GPU ausente para ensaio físico, cota de CI esgotada, falta de revisão ou prova inacessível | A verificação permanece pendente e impede a passagem. Aguardar a evidência real. |
| Regressão ou prova invalidada após integração | Reabrir o primeiro ID responsável. Suspender todos os posteriores e revalidar em ordem, incluindo consumidores do contrato alterado. |
| Correção | Executar novamente o caso negativo, a suíte aplicável e as combinações afetadas. Guardar as duas tentativas. O responsável pela revisão confere a nova prova. |
| Limite fisicamente inviável ou hipótese refutada | Registrar a conclusão e manter bloqueado. Uma nova decisão fundamentada muda o protocolo **antes** de uma nova coleta, preserva a versão anterior e explica o impacto. |

O status de PR e o de integração são distintos. O verificador do PR pode aprovar a **candidata** com o prefixo anterior já integrado. A linha proposta no PR só tem efeito na fila depois do squash e da conferência da árvore resultante. Esse procedimento evita exigir o próprio commit de integração antes de testar o PR.

### Controles cumulativos

A coluna inicial identifica quando um controle passa a valer. Manter os já introduzidos em todas as tarefas posteriores pertinentes. A documentação de um algoritmo futuro exige seus casos e oráculos. A prova de execução começa quando o comportamento é implementado.

| Desde | Prova que passa a ser exigida |
| --- | --- |
| RIG-01 | Ordem sem lacuna, ficha com três cenários e três critérios, fontes legíveis, branch correta, links locais, governança, varredura de segredos e revisão. Verificação manual do prefixo até RIG-03. |
| RIG-02 | Compilação das áreas já entregues com versões fixadas, formatação, análise estática sem avisos, testes da área, documentação Rust e licenças. Proibir dependência de aplicação web e de IA no produto. |
| RIG-03 | Verificador Rust dos recibos e da ordem, incluindo retroverificação de RIG-01 e RIG-02. Preservar o agregador obrigatório de CI. O verificador deve rejeitar recibo vazio, duplicado ou de outra revisão. |
| RIG-04 | Admissão e monitor independente em toda carga física. Antes das arenas, limitar a sonda a 16 MiB de buffers próprios, além do contexto contabilizado. |
| RIG-05 e RIG-06 | Inventário real de dispositivo e ferramenta, módulo gerado de Rust, arquitetura e símbolos verificados. Sem substituir uma carga por execução de referência em CPU. |
| RIG-07 | Toda mudança de kernel ou ABI exige execução física, vetores previstos, tamanhos de borda, erros de despacho e confirmação, inventário de operações inseguras e rastro de módulo. |
| VRM-08 | Para cada kernel alterado e seus consumidores, executar testes reduzidos de segurança e repetir as auditorias de propriedade de memória. Repetir a matriz inteira antes de cada marco de entrega. |
| DET-08 | Toda regra nova tem controle de replay, ordem permutada, limite de lote e identificação da primeira diferença. Comparar o futuro pendente e o estado presente. |
| SAV-04, API-08 | Comparar execução direta e reinício em processo novo. Com a API disponível, adicionar execução observada, cancelamento e validação dos recibos. |
| VDA-03 em diante | Separar piloto de confirmação. Controlar exclusões, custo, qualidade e validade por estrato. Aplicar os perfis de referência quando a etapa que os entrega for atingida. |
| VEL-08 a LIB-08 | Requalificar qualquer mudança capaz de alterar o artefato certificado ou os limites de execução. Entregar o binário ensaiado e o conjunto exato de regras. |

Manter TDD, casos de regressão e revisão de complexidade das [regras de engenharia](<development-rules.md>). No código nativo instrumentável, exigir linhas/ramos mínimos de 80%/70% e 85%/75% no núcleo, além de 60% das linhas novas. O relatório de mutação continua informativo. Informar denominador e partes não instrumentáveis. Para código de dispositivo, mapear **100% das entradas de kernel e de suas saídas de erro declaradas** a ensaios físicos. Não atribuir porcentagens do host ao dispositivo. Verificar ainda que cada regra permite rastrear seu ponto de entrada, a causa e a transição gerada na placa.

## Máquina e limites de memória

A consulta local de 22/12/2026 obteve Linux x86-64, Intel Core i9-14900HX, cerca de 31 GiB de RAM visíveis, NVIDIA GeForce RTX 4070 Laptop GPU com 8.188 MiB reportados, capacidade 8.9 e driver 610.57.04. O compilador local listou o alvo de dispositivo e `sm_89`. Só o alvo do host constava como instalado. A configuração final será comprovada em RIG-06 a RIG-08.

Para renovar o inventário, sem criar uma carga de simulação, use na máquina Linux os comandos de leitura abaixo.

```bash
nvidia-smi --query-gpu=name,memory.total,memory.free,driver_version,compute_cap --format=csv
grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
cat /proc/pressure/memory
rustup target list --installed
rustc --target=nvptx64-nvidia-cuda --print target-cpus
```

### Orçamento verificável

Converter tudo para bytes antes de comparar. Arredondar necessidades para cima e disponibilidade para baixo. Uma admissão deve considerar o pico simultâneo futuro de todas as filas, inclusive candidatos abortáveis e leituras. Limites de projeto se aplicam a processos filhos e auxiliares próprios em conjunto.

| Medida | Admitir e executar | Recuar ou encerrar |
| --- | --- | --- |
| RAM disponível | `MemAvailable` projetada após o pico maior que 10 GiB. | A 10 GiB ou menos, fechar novas submissões e liberar reservas ociosas. A 5 GiB ou menos, cancelar imediatamente o trabalho próprio e recuperar a última confirmação durável. |
| RAM do grupo | Pico de RSS até 4.096 MiB. RAM fixada até 256 MiB dentro do mesmo teto. | Cancelar antes de crescer além do orçamento. Informar eventual dupla contagem de páginas compartilhadas. |
| VRAM do trabalho | Pico de 5.120 MiB incluindo contexto, módulos, arenas e cópias em voo. Deixar pelo menos 2.048 MiB livres no dispositivo. | Rejeitar reserva incompatível. Se a margem desaparecer durante o trabalho, suspender a fila e descartar a candidata se necessário. |
| Telemetria | Observar antes de criar contexto, antes de cada reserva e a cada 250 ms no máximo. | Interromper por pressão crítica, sensor inválido ou amostra vencida. Não aguardar 5 GiB quando a máquina já estiver sofrendo. |
| Disco | Estimar arquivo, diário, retenção, cópias e espaço de troca atômica. Preservar ao menos 10 GiB livres depois do pico. | Sem espaço, recusar publicação e manter a geração anterior legível. Usar volumes sintéticos limitados para ensaiar o erro. |

Se `P` é a VRAM do processo, `F` a livre global e `D` o pico adicional de todas as filas, em MiB, aceitar somente quando `P + D ≤ 5120` e `F − D ≥ 2048`. Com `P = 400` e `F = 6100`, o teto adicional é 4.052 MiB. Pedir 4.053 MiB falha, mesmo cabendo no teto do processo. Não contabilizar como livre uma página prometida mas ainda em uso.

**Exemplo de particionamento para confrontar com a medição.** O contexto e os módulos recebem 512 MiB, o estado publicado 1.536, as páginas candidatas 1.024, os índices 512, as filas e temporários 1.024, as transferências no dispositivo 256 e a folga interna 256. Total de 5.120 MiB. Redistribuir dentro do teto exige novo cálculo de pico. O contexto real deve ser medido. Essa conta não garante que uma alocação será atendida.

### Recuo e recuperação

1. Manter um supervisor fora do grupo que ele pode encerrar. Uma carga pesada por máquina. Amostrar a pressão do sistema e do grupo. Para o perfil Linux, considerar crítica a indicação de falta de memória do grupo ou pelo menos 50 ms de bloqueio integral de memória no período de 250 ms, medido pelo incremento de `full total` na [telemetria de pressão do Linux](https://docs.kernel.org/accounting/psi.html) em `/proc/pressure/memory`.
2. Bloquear admissão e novos despachos ao primeiro sinal. Reservar no máximo dois lotes em voo, limitados a 100 ms cada na medição de referência. Em situação normal, pausar em corte íntegro em até 500 ms. Em situação crítica, sinalizar cancelamento de imediato, impedir publicação parcial e dispensar qualquer nova alocação de emergência.
3. Se o executor ficar sem resposta, o supervisor encerra somente o grupo próprio, sem reiniciar a GPU ou tocar em outros processos. Registrar separadamente tempo até o sinal, última conclusão de kernel e liberação observada. Um driver travado pode impedir garantia de término instantâneo. Estourar o limite de resposta reprova a carga.
4. Retomar apenas com admissão renovada e comando explícito. Identificar a revisão recuperada, o trecho perdido e a tentativa abortada. A retomada tem identidade própria. Testar pressão por leituras simuladas, injeção de erro e tetos menores, preservando sempre o limite real da máquina.

### Segurança de memória em execução

Separar `memcheck` com verificação de vazamento, `initcheck`, `racecheck` e `synccheck` em execuções pequenas, de acordo com o [manual do Compute Sanitizer](https://docs.nvidia.com/compute-sanitizer/ComputeSanitizer/index.html). Cada ferramenta precisa acusar seu controle negativo e passar o caso íntegro. O teste negativo de sincronização usa um dispositivo de teste compatível e um caso limitado que evite espera infinita. Registrar a versão e o alcance de cada verificação.

Para memória global, registrar em modo diagnóstico o proprietário de cada faixa de saída e as reduções permitidas. Repetir com blocos de 64, 128 e 256 threads quando admitidos pelo kernel. Se uma geometria for restrita, declarar o limite, testar a recusa e escolher três configurações legais para o controle de independência. Exercitar 0, 1, 31, 32, 33, capacidade exata e excesso de um item. Incluir cancelamento em cópia, chave expirada, falha assíncrona e compactação com leitor ativo. Aceitar apenas com zero acesso indevido, leitura inválida, corrida, vazamento próprio, erro de sincronização ou escrita sem dono.

## Matriz de qualificação

### Perfis mínimos

Manter as receitas e os resultados de cada versão. A população é inicial. Nascimento, morte ou migração decorrem de causas simuladas. O custo inclui crescimento real, cruzamento de fronteiras e anos difíceis. Os perfis abaixo são os primeiros ensaios obrigatórios. Não estabelecem o máximo de população do motor.

| Perfil | Cenário fixado | Primeiro aceite |
| --- | --- | --- |
| Micro | Duas casas, moinho, um bem único, uma dívida, uma decisão concorrente e testemunha ausente. 30 dias. | POP-08 e repetição em SAV-04, API-08 e TRC-08. |
| Território | 512 × 512 células e quatro assentamentos solicitados. Distribuir os casos seco, fértil, insular e montanhoso entre 12 sementes públicas viáveis. | GEO-08, com pelo menos duas paginações. |
| Vila | Grade 256 × 256, uma localidade, 100, 200 ou 300 habitantes fundadores, operação normal e crise de safra com rota temporariamente fechada. | VDA-04 em um ano. VDA-05 e VDA-06 em 50 anos nos dois extremos. |
| Região | Quatro vilas de 100 pessoas, duas bacias, um mercado comum, uma migração, uma mercadoria única e dez anos fora de foco. | LOC-08, com retorno às quatro vilas e reconciliação cruzada. |
| Mundo | Grade 1.024 × 1.024, dois países, duas regiões por país, quatro localidades por região e 100 fundadores por localidade. 1.600 pessoas iniciais e 50 anos. | ESC-08. BAS-08 comprova mais cinco anos sem refazer a formação. |
| Resistência | 1.000 ciclos no perfil Micro e duas horas de carga do perfil Mundo, com consultas, ramificações e retornos. | VEL-07 e repetição em VEL-08 com o candidato final. |

No perfil de crise, pré-registrar exatamente a janela, a redução da safra e a aresta fechada antes de selecionar as sementes. A comparação usa o mesmo perfil de regras nos dois lados. Uma falha de capacidade fica no resultado. A equipe não troca a semente para descartar extinção ou crescimento alto.

### Metas quantitativas

Medir o tempo completo com a máquina ligada à alimentação, sem outra carga de qualificação. Identificar política de energia, driver, versão, condições térmicas disponíveis e residência de dados. Já nas primeiras etapas, medir o tempo de parede, do pedido à resposta confirmada, e o tempo de GPU em separado. Um limite superior deve ser atendido em cada perfil indicado. Nunca fazer a média entre 100 e 300 para aprovar o tamanho maior.

| Operação | Meta de engenharia que bloqueia o avanço |
| --- | --- |
| Geração do território | p95 de até 5 s para 512 × 512 após preparar o contexto. Medir também a criação fria separadamente. |
| Vila de um ano | p95 de parede de até 30, 60 e 90 s para 100, 200 e 300 pessoas iniciais, respectivamente, incluindo o fechamento durável. |
| Vila de 50 anos | Até 25 min para 100 e 75 min para 300 por tentativa de confirmação. Tempo real de 50 anos medido de uma vez, incluindo inicialização e última gravação. |
| Região | Até 30 min para formar dez anos e certificar os quatro retornos no perfil mínimo. Aplicar também as margens de qualidade e ganho abaixo. |
| Mundo Base | Até 120 min para chegar a uma base portátil de 50 anos, desde processo novo até o primeiro recorte validado após reabertura. Contar verificação, I/O e drenagem das filas. |
| Primeira leitura e continuação | Pacote já instalado, processo novo. p95 de até 5 s até a primeira página autorizada e até 15 s até a confirmação do primeiro dia adicional desde o pedido de abertura. Medir instalação integral à parte. |
| Observação local | p95 até 100 ms para página de até 256 eventos e 64 KiB de dados já residentes. Troca de foco fria com até dez anos de retorno em uma cidade de 100 iniciais, p95 até 30 s. |
| Pausa | Até 500 ms do pedido até o recibo de parada normal. O supervisor de segurança atua independentemente dessa operação. |
| Aceleração de formação | Em VEL-06 e VEL-08, mediana das razões pareadas de tempo de pelo menos 1,20× no perfil Mundo em relação à referência Rust correta de VEL-01. Nenhum perfil obrigatório pode piorar mais de 5% na mediana. |
| Estabilidade | Após aquecimento, zero recursos próprios órfãos em cada fechamento. Diferença entre medianas de dez janelas de um minuto no começo e no fim de duas horas de até 64 MiB em RSS e em VRAM, comparando a mesma fase do ciclo em repouso. Sem exceder tetos instantâneos. |

Os números foram escolhidos para tornar as ambições verificáveis no primeiro hardware. São independentes do orçamento antigo de conversa. O ganho de 1,20× compara duas implementações Rust na mesma GPU. Não representa uma comparação com TypeScript, CPU ou Mac mini. VEL-01 preserva o primeiro caminho correto anterior às otimizações da rodada. Proibido criar atraso artificial na referência ou reduzir a carga na candidata.

### Desenho dos ensaios

1. **Antes de medir**, registrar o conjunto de casos e as hipóteses. Usar conjuntos disjuntos por linhagem para desenvolvimento, piloto público, confirmação de domínio e confirmação após otimização. As reservas de VIL-05 do protótipo ficam fechadas. Anotar criação, revisão e primeira abertura em UTC, nessa ordem. Congelar parâmetros, sementes, contadores de tentativas, critérios e script de análise sob versão.
2. **Campanhas longas.** Para VDA-06 usar no mínimo duas fundações inéditas por combinação de tamanho extremo e regime, cada uma nos três modos contínuo, com publicação intermediária e com leitura. São 24 execuções principais. Comparar estados no mesmo instante lógico e guardar índices anuais. Em todos os modos fechar e verificar a gravação final. Exigir ao menos uma trajetória de 50 anos com população ativa por combinação para sustentar a alegação de capacidade. Sem essa evidência, bloquear a afirmação e a passagem.
3. **Consultas e pausas.** Medir pelo menos 100 operações por combinação de perfil e estado de residência, com consumidores rápido e lento. Para abertura e troca de foco fria, usar 20 processos novos por perfil. Identificar separadamente cache de arquivos, cache do compilador e processo frio. Um processo novo não prova que o armazenamento está sem cache.
4. **Custo e comparação.** VDA-04 tem 30 observações principais, cinco por célula. Para VEL-06 e VEL-08 exigir pelo menos cinco pares por perfil e regime testado em conjuntos distintos. Alternar ordem AB e BA. A razão de cada par é tempo da referência dividido pelo tempo da candidata. Medir ao menos uma passagem adicional com perfilador, separada dos números de velocidade.
5. **Unidades e caudas.** Ordenar valores independentes de cada célula e usar a posição `ceil(0,95 × n)`, começando em 1. Relatar quantidade, média, mediana, p95, máximo, bytes de entrada e saída, pico e tempo por fase. Identificar o p95 de cinco casos como o máximo observado. Para pessoas-dia usar exposição efetivamente simulada. Para mundos por hora contar apenas bases gravadas, reabertas e verificadas.
6. **Interrupções e erros.** Contabilizar planejadas, não iniciadas, iniciadas, concluídas, censuradas e falhas. A soma deve fechar nas duas etapas. Uma falha técnica real impede o aceite mesmo que o p95 dos sucessos passe. Testes de falha induzida têm registro separado e exigem o erro previsto. Não descartar outliers, tentativas abortadas ou tempo de espera de I/O.
7. **Após a coleta**, lacrar saídas e conferir a identidade do binário. Mudança em kernel, regra, parâmetros ou análise exige novo vínculo de evidência e repetição das provas afetadas. Nenhuma medição aprova outra placa por extrapolação.

### Validade de simulações reduzidas

A fundação independente é a unidade da comparação. Avaliar no mínimo 20 fundações reservadas por estrato obrigatório de região isolada, mercado comum e migração intensa. Comparar horizontes de um e dez anos. Usar a mesma composição de grupos para referência simples, execução detalhada na GPU e candidata. As distribuições sintéticas medem a fidelidade ao detalhe, sem implicar validação histórica universal.

- **Invariantes exatas.** Zero divergência em titularidade fixada, fato já conhecido, balanço, identidade, compromisso, tempo ou intervalo elegível. Atribuições abertas devem ter suporte positivo e continuar reproduzíveis após a confirmação.
- **Previsão.** Para população, produção, renda total e fluxo bruto de migrantes, calcular por estrato e horizonte a soma dos desvios absolutos dividida pela soma dos valores absolutos detalhados. Exigir no máximo 10% por indicador e erro igual ou menor ao da referência simples. Denominador zero exige todas as previsões iguais a zero. Um campo ausente não entra como zero.
- **Distribuição.** Pré-fixar faixas de idade, renda e deslocamento. Metade da soma das diferenças absolutas de frequências entre distribuição projetada e detalhada deve ficar em até 0,10 por grupo com suporte. Relatar tamanho e incerteza por fundação. Em controle finito, exigir igualdade exata das massas. Sem suporte em grupo obrigatório, bloquear a promoção.
- **Economia real.** Mediana do custo total da redução com certificação e volta de até 90% do detalhe integral no perfil regional obrigatório. Incluir busca recusada e qualquer reexecução integral necessária. Uma faixa adicional fora do domínio homologado usa detalhe integral na GPU ou para com diagnóstico de capacidade.
- **Causalidade.** No ensaio de intervenção, igualdade exata até o tratamento, ausência de diferença no controle cego e primeira consequência posterior rastreável. Um efeito nulo após uma oferta recusada é válido. Nenhuma hipótese é considerada comprovada pela simples ausência de falha técnica.

## Recibo de aceite

Em cada PR de implementação, ligar a linha do roteiro a um relatório versionado em `docs/evaluation/`. Nome sugerido `AAAA-MM-DD-<id>-gpu.md`. O recibo deve permitir chegar às saídas brutas, sem segredos, dados pessoais, identificadores privados da máquina ou históricos de usuários. Dados grandes ficam em armazenamento de evidências recuperável com tamanho, resumo de integridade e procedimento de acesso. Um caminho particular em `.work/` sozinho não satisfaz a revisão.

| Seção | Conteúdo obrigatório |
| --- | --- |
| Identidade | ID, contrato, versão do protocolo, PR, base, revisão do código ensaiado, artefato, módulos e perfil. A confirmação posterior associa o squash sem exigir referência circular. |
| Cobertura | Três cenários numerados, subcasos, critérios A1 a A3, controles cumulativos, campos, oráculos e justificativa do estágio. |
| Reprodução | Máquinas, driver, compiladores, opções, instruções reais, receita, sementes autorizadas ou referência lacrada, início e fim. |
| Resultado | Esperado, observado e unidade por subcaso. Vincular cada aceite à linha de resultado correspondente. Incluir primeiro desvio ou confirmação de igualdade. |
| Execução física | Entrada de kernel, domínio, tamanho, contagem de despachos, revisão lida e publicada, eventos de término e falhas. Conferir inventário de caminhos de escrita. Verificar que a retirada da GPU impossibilita o avanço. |
| Recursos | Picos, margem mínima, amostras, pausas, tempos por fase, caudas, contagem de tentativas, motivo de término e possíveis lacunas. |
| Revisão | Parecer, responsável, data, bloqueios, plano de reversão e ponto seguro de retomada. Referenciar o recibo anterior ao corrigir uma falha. |

Para tarefas de documentação, a evidência primária é a conferência dos exemplos, fontes e referências. Elas não precisam inventar uma medição de GPU. Quando uma tarefa documental certifica comportamento, deve referenciar as medições originais da versão certificada.

### Casos de controle do verificador

[RIG-03](<../planning/prompts/RIG-03.md>) deve rejeitar oito alterações estruturais, uma por cópia do índice ou da ficha. Para cada teste, começar com um conjunto íntegro, introduzir apenas o defeito indicado, conferir a rejeição e restaurar o conjunto original. As alterações abaixo exemplificam a primeira versão.

| Defeito | Alteração de controle | Diagnóstico mínimo |
| --- | --- | --- |
| Ficha ausente | Retirar a linha BIO-06. | Contagem e primeiro ID faltante. |
| Pré-requisito pulado | Fazer VRM-08 depender de VRM-06. | Exigir VRM-07. |
| Liberação precoce | Marcar RIG-02 disponível com RIG-01 ainda em execução. | Prefixo sem aceite. |
| Aceite incompleto | Retirar um critério de DET-05. | Quantidade de critérios inválida. |
| Teste ausente | Retirar T2 de SAV-04. | Falta o segundo cenário. |
| Sucessor errado | Apontar GEO-08 para POP-02. | Próxima linha esperada POP-01. |
| Ciclo | Fazer DET-04 depender de DET-05. | Dependência futura e ciclo de duas tarefas. |
| ID repetido | Renomear GEO-03 para GEO-02. | Ocorrência duplicada e linha afetada. |

Depois de verificar o formato, conferir seis decisões de aceite.

| Entrada sintética | Resultado obrigatório |
| --- | --- |
| Primeiro ID integrado com provas completas, segundo com ensaios aprovados em PR aberto | Revisão do segundo permitida. Terceiro continua bloqueado. |
| T2 possui 17 de 18 combinações e os três quadrados estão marcados | Bloquear a ficha e apontar a combinação ausente. |
| Três cenários aprovados, mas uma evidência pertence a outro módulo | Rejeitar a identidade e invalidar todos os consumidores desse módulo. |
| Dois IDs disponíveis ou uma dependência posterior ao consumidor | Rejeitar o índice. Informar a primeira linha fora de ordem. |
| Regressão conhecida após um squash, ou check de CI ainda pendente | Suspender o avanço até correção e comprovação, inclusive se o índice ainda disser concluída. |
| Última ficha proposta com as outras 135 integradas | Validar o parecer candidato. Confirmar o encerramento somente após conferir a revisão integrada. |
