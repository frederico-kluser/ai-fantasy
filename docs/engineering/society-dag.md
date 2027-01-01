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

**Bloqueada pelos prazos na instrumentação CUDA.** A [comparação física](<../evaluation/poc/POR-01-rtx.md>) confirmou os mesmos 69 registros no M1 e na RTX 4070 Laptop. Isolar o tempo de preparação, lançamento e resposta do filho supervisionado. Completar os quatro diagnósticos da [receita](<native-clock-profiles.md>) com os limites vigentes e repetir a comparação em ambos os perfis se mudar a revisão técnica.

Executar em uma placa de cada vez. Comparar os vetores comuns do relógio no M1 e na RTX, recusar dispositivo incompatível sem fallback e medir recursos por perfil. Repetir ao ampliar a cobertura.

### POR-02

Reabrir Metal em CUDA, repetir no sentido inverso e medir tempo total, latência das consultas e picos de memória em pelo menos duas escalas. Comparar acontecimentos, saldos e pendências. Declarar apenas os limites demonstrados.

## Expansão local

As [fichas completas](<../../roadmap-futere.md#fichas-de-implementação>) especificam operações, exemplos e invariantes. Leia também os [contratos compartilhados](<../../roadmap-futere.md#contratos-compartilhados>) e os [critérios de medição](<../../roadmap-futere.md#medição-e-critérios-de-saída>). Cada FUT exige prova física na GPU usada, inclusive para filtros e índices de domínio. A consulta de elegibilidade continua por `roadmap next`. As [provas de portabilidade](#por-01) mantêm a comparação entre perfis e seus controles. Ver [ADR 0099](<../architecture/adr/0099-local-society-expansion.md>).

### FUT-01

[Agenda por lotes e revalidação](<../../roadmap-futere.md#fut-01>). T1 comparar a agenda original e a nova até 16 entradas, com avanço direto e dividido. T2 colocar concorrentes nas posições 16 e 17, inverter as páginas e obter um vencedor. T3 invalidar uma tentativa antes do prazo e verificar nova decisão, sem duplicar cobrança nem criar um laço no mesmo segundo.

### FUT-02

[História por pessoa, local e papel](<../../roadmap-futere.md#fut-02>). T1 uma contratação com três papéis aparece uma vez por consulta pertinente. T2 uma notícia recebida no dia 8 fica ausente da perspectiva do dia 7. T3 abrir dois ramos no dia 5, consultar páginas em ordens diferentes e conferir isolamento do futuro e identidade das continuações sem intervenção.

### FUT-03

[Vizinhança e escuta na GPU](<../../roadmap-futere.md#fut-03>). T1 comparar o índice com uma enumeração exaustiva na GPU em mapas pequenos, incluindo bordas de células. T2 variar uma porta e um sussurro com nove testemunhas potenciais, preservando a fala única. T3 repetir sem jogador presente, sob outra paginação, e comparar cada percepção.

### FUT-04

[Lares, empregos e rotinas mutáveis](<../../roadmap-futere.md#fut-04>). T1 comparar o mapa fornecido antes e depois de formar os lares. T2 encerrar um emprego entre dois turnos e pagar somente o já realizado. T3 comparar duas continuações com a mesma semente e localizar o primeiro encontro que deixou de ocorrer por mudança de percurso.

### FUT-05

[Memória privada e evocação](<../../roadmap-futere.md#fut-05>). T1 reproduzir a classificação numérica e inverter a preferência ao mudar o assunto. T2 consultar repetidamente, comparar agenda, lembranças, sorteios e próximo ato com o controle. T3 repetir o relato após o esquecimento do nome e verificar que a evocação não recupera a identidade oculta.

### FUT-06

[Emoções e personalidade em contexto](<../../roadmap-futere.md#fut-06>). T1 usar o mesmo ato com atribuições diferentes e verificar os canais previstos. T2 comparar recuperação direta e dividida por salvamento. T3 impedir que o reenvio de uma percepção forme um traço ou exponha ao observador o valor interno de culpa.

### FUT-07

[Objetivos, planos e tempo de viagem](<../../roadmap-futere.md#fut-07>). T1 variar apenas o fechamento e observar a troca de loja. T2 bloquear a casa depois da partida, cobrar o tempo percorrido e preservar a fome. T3 remover a rota de volta e comprovar que conhecer a ida não cria o retorno.

### FUT-08

[Compra, retirada e consumo separados](<../../roadmap-futere.md#fut-08>). T1 disputar uma unidade com dois compradores e verificar todos os saldos. T2 salvar depois de pagar, bloquear o caminho, reabrir e retirar uma vez. T3 colocar cancelamento e retirada no mesmo instante, exigir um resultado terminal e conferir conservação inclusive quando a operação perde a disputa.

### FUT-09

[Preços aprendidos por cada pessoa](<../../roadmap-futere.md#fut-09>). T1 dois agentes com conhecimentos diferentes apresentam lances diferentes para o mesmo pão. T2 anunciar, fechar sem acordo e negociar de fato produzem três leituras distinguíveis. T3 comparar preço fixo e adaptativo sob a mesma receita, medindo recusas, dispersão de ofertas, refeições realizadas e conservação. A convergência é hipótese a medir.

### FUT-10

[Conversas com vontades independentes](<../../roadmap-futere.md#fut-10>). T1 em “Maria, você viu João?”, Maria é a destinatária e João o assunto, mesmo se ele estiver presente. T2 variar só a distância de um terceiro, comparando direto, fragmento e ausência. T3 interromper entre pedido e resposta, reabrir e obter a mesma sequência de atos sem texto gerado.

### FUT-11

[Promessas, crédito e reparação](<../../roadmap-futere.md#fut-11>). T1 promessa sem entrega não movimenta caixa nem cria dívida financeira. T2 pagamento parcial, quitação tardia e reenvio conservam caixa, direito, dívida e mora histórica. T3 mostrar justificativa apenas ao credor e verificar a revisão privada, o controle desinformado e a independência entre perdão e baixa financeira.

### FUT-12

[Rumores, fontes e correções](<../../roadmap-futere.md#fut-12>). T1 circular o mesmo relato por A → B → C → A sem fabricar uma confirmação independente. T2 uma segunda testemunha direta conserva sua contribuição após a retratação da primeira. T3 no mesmo dia, consultar uma pessoa antes e depois da correção e outra que não a ouviu. Conferir crença, oferta seguinte e saldo inalterado.

### FUT-13

[Controle físico durante a gameplay](<../../roadmap-futere.md#fut-13>). T1 comparar simulação autônoma e observada com a mesma entrada. T2 delegar, salvar, reabrir, devolver bloqueio duas vezes e exigir um único replanejamento. T3 cruzar respostas entre ramos e rejeitar ambas as chaves estranhas, preservando o original.

### FUT-14

[Descoberta de histórias e conflitos](<../../roadmap-futere.md#fut-14>). T1 achar um conflito com evidências e rejeitar uma coincidência sem causa. T2 não revelar um vínculo privado por texto, contagem ou ordenação. T3 consultar uma dívida antes e depois de quitada e manter intactos os dois recortes históricos.

### FUT-15

[Encenação externa dos diálogos](<../../roadmap-futere.md#fut-15>). T1 comparar estado e próximo ato sem modelo, com duas formulações diferentes e com falha simulada. T2 recusar troca de sujeito, valor e chave de contexto. T3 isolar o texto completo e o fragmento em caches diferentes e impedir que uma resposta tardia atravesse ramo ou observador.

### FUT-16

[Duas histórias verificáveis no dia 15](<../../roadmap-futere.md#fut-16>). T1 repetir o caso controlado comparando fatos, créditos, oferta, fome, sentimentos, pendências e próximos sorteios de cada continuação. T2 no mesmo ramo, intervir numa porta depois de uma compra e explicar cada diferença a partir desse comando. T3 rodar um conjunto de sementes definido antes do ensaio autônomo e publicar também os mundos sem demissão, boato ou recusa.
