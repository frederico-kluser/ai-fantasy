# DAG v4 · Dependências e qualificação da sociedade

O [índice ativo](<../../ROADMAP.md#dag>) é a fonte de estado e dependências. O [ADR 0097](<../architecture/adr/0097-living-society.md>) estabelece a fronteira com o jogo. O [arquivo nativo](<../../ROADMAP-native.md#dag>) mantém o protocolo anterior de provas e a linha de memória. O [guia](<../planning/prompts/README.md>) explica a preparação do ambiente.

## Como trabalhar em paralelo

1. Na revisão integrada e limpa, execute `cargo xtask roadmap next`. Reserve um ID disponível numa branch `tipo/id-descrição` em minúsculas. Confira os PRs abertos para não duplicar trabalho. Cada tarefa usa sua própria worktree e seu próprio PR.
2. Comece pelas três verificações da ficha compacta abaixo. Registre o teste vermelho. Na branch, marque a linha `Em curso`. Separe os módulos de mapa, fala e jogo. Combine as exportações compartilhadas ao sincronizar com `origin/main` por merge.
3. Entregue uma única transição por PR. Em caso de impedimento marque `Bloqueada` e registre a causa e a retomada junto à ficha. Só os descendentes esperam. Uma tarefa concluída exige provas. Alterações de escopo pendente devem passar por revisão de planejamento separada.
4. Antes do squash atualize por merge, repita os testes e confira a base. A ordem das linhas é apenas a ordem de exibição. Um PR verde ainda aberto não satisfaz dependências. A revisão integrada e seus checks liberam a próxima frente.
5. Mantenha uma carga física supervisionada por vez. `cargo xtask roadmap qualify` consulta a quitação mais antiga de VRM-04 a VRM-07. Resolva [VRM-08](<../planning/prompts/VRM-08.md>) com prova física antes de executar RIT-01. Após o aceite de VRM-07, `next` indica a recuperação de VRM-08. Nenhum outro sucessor do índice anterior entra automaticamente na PoC.

### Provas por tarefa

`cargo xtask roadmap audit` lê o HEAD limpo sem autorizar desenvolvimento. Em CI, `roadmap pr` compara com a base. Ambos verificam o DAG e o histórico de recibos. `Pendente` fica disponível quando todas as dependências estão concluídas. A revisão deve conferir que as alterações de produto correspondem à tarefa e que a evidência reproduz os resultados descritos.

Ao concluir, use `Concluída` e o vínculo `[Prova](<docs/evaluation/poc/ID.md>)`, substituindo ID. Abra o relatório com `# ID`, declare `Perfil host` ou `Perfil gpu` em linha própria e inclua três itens `- T1 · resultado observado` até T3, nessa ordem das verificações da ficha. Registre revisão testada, comandos, controles, limitações e como repetir. O verificador confere estrutura e vínculo. A revisão e os testes conferem o conteúdo das provas.

Somente MAP-01, FAL-01 e JOG-01 aceitam prova de host. Limitam-se a contratos, validação estrutural e leitura de dados já filtrados. Toda decisão, geração, transição e projeção de domínio exige GPU. Para essas entregas anexar as [provas físicas v3](<multiplatform-qualification.md>) e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>) aplicáveis, incluindo tentativas, revisão, módulos, negativos, supervisão e limites. Uma falha mantém a última revisão íntegra. Uma prova de host não certifica uma GPU.

### Recuperação de informações

Após sincronizar a árvore, `python3 scripts/check-coala-retrieval.py` confere o plano, o arquivo e um símbolo Rust. Use `--kind doc --tags vigente` para restringir a consulta ao DAG v4, ao contrato e a este guia. Use `--tags acervo` para comparar os roteiros. O catálogo sem filtros continua disponível. Cada worktree tem uma base local própria.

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

**Bloqueada por hardware.** A [coleta do M1 e o roteiro para a RTX](<native-clock-profiles.md>) registram a revisão, a comparação e os controles pendentes. Retomar com uma RTX 4070 Laptop em Linux x86-64. Confirmar os mesmos vetores nas duas placas e guardar as medições e os controles de cada perfil.

Executar em uma placa de cada vez. Comparar os vetores comuns do relógio no M1 e na RTX, recusar dispositivo incompatível sem fallback e medir recursos por perfil. Repetir ao ampliar a cobertura.

### POR-02

Reabrir Metal em CUDA, repetir no sentido inverso e medir tempo total, latência das consultas e picos de memória em pelo menos duas escalas. Comparar acontecimentos, saldos e pendências. Declarar apenas os limites demonstrados.
