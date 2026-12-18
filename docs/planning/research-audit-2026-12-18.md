# Revisão independente da pesquisa — 2026-12-18

**PES-01 · Conferência das referências que sustentam decisões de alto custo em R01, R02, R03 e
R14.** [Matriz revisada](<research-findings.md>) · [Relatório integral](<../studies/AI-Fantasy-Pesquisa.md>) ·
[Pedido de pesquisa](<deep-research.md>) · [PES-01](<prompts/PES-01.md>)

**Data de corte:** 2026-12-18 (America/Sao_Paulo). **Base:** `1c1a951`; motor `0.12.0`, igual a
`0e047c5` (o código não mudou entre as duas revisões). **Escopo:** R01, R02, R03 e R14 e as
decisões que eles sustentam; as demais frentes não foram reauditadas. **Consequência:** nenhuma
regra ativa, parâmetro, prompt, aresta ou nível mudou; o [ADR 0033](<../architecture/adr/0033-village-and-world.md>)
segue proposto. Uma alteração de regra ou de calibração exige proposta separada.

## 1. Resultado

As decisões de alto custo conferidas continuam sustentadas no escopo que o relatório lhes
atribui. Não encontrei motivo para rever uma decisão do maintainer nem para alterar o DAG. A
antecipação de RET-00 e as três arestas novas — PES-01 → RET-00, BASE-03 → RET-00 e RET-00 →
APR-01 — permanecem justificadas. O que existe são correções de citação, de licença e de versão,
uma fonte citada que saiu do ar e limites que precisam continuar explícitos.

- A derivação da ponte exata em R14 e os ensaios de RET-00 são matemática verificável e
  reproduzível. O que falta é medir a vila, não a coerência do oráculo pequeno. **Confiança alta**
  no domínio finito; **baixa** para transferir custo e cobertura a 50 anos.
- R01 não autoriza usar o protótipo de 1997 como especificação do jogo comercial. Confirmei a
  nota de Hopkins, o texto de Forbus e Wright de 2001, o e-mail de 1998 e o relato de 2006. Eles
  descrevem peças compatíveis, mas **não a mesma regra de seleção**: um texto didático fala em
  maximizar a felicidade, o relato de 2006 fala em sortear entre cerca de cinco finalistas e uma
  análise externa de Sims 4 fala em dez finalistas ponderados. Nenhum desses números deve virar
  parâmetro.
- R02 não contém demonstração pública de reconstrução de um intervalo a partir de totais. As
  falas de Tarn Adams sustentam advertência de design, gravação seletiva e migração abstrata; não
  demonstram o reconstrutor. A página de 0.40.01 não é fonte única do texto: uma cópia em espelho
  comunitário traz a mesma nota. Ainda assim, todas as cópias derivam do mesmo autor e nenhuma
  testa o comportamento em execução.
- R03 oferece comparadores abertos úteis para propriedades do próprio motor. A reimplementação
  FreeSO e o código do OpenTTD não são o algoritmo comercial original e não autorizam copiar
  código. Fixei a revisão do FreeSO e registrei a deriva da revisão do OpenTTD.
- R14 tem uma **correção de referência**: a ponte exata compara os algoritmos 2, 3 e 5 de
  Hobolth e Stone, não “2 a 4”. A linha de 1998 também diz **duração** onde o e-mail do
  desenvolvedor diz **prioridade/interrupção**.
- A URL citada da análise externa LifeSim retornou 404 em 2026-12-18 e o artigo não aparece no
  índice atual de pesquisa do site. A alegação permanece no máximo como hipótese de baixa
  confiança, sem uso quantitativo.
- Os 19 arquivos do ZIP conferem com `SHA256SUMS.txt`; a cópia publicada do relatório conserva o
  conteúdo recebido depois de normalizar espaços e cercas de código. Os ensaios locais de R14
  foram reexecutados e produziram os mesmos hashes. A contagem de 125 tarefas e as 235 arestas do
  DAG também conferem; o DAG é acíclico, tem 53 níveis, duas entradas e uma saída.

## 2. Método, integridade e limites

### 2.1 O que foi conferido

Conferi os trechos originais, quando acessíveis, e os limites publicados para as referências que
sustentam RET-00, LAR-02/LAR-06, ARQ-01/REG-02, TEM-03/ECO-04/USO-01 e os controles de R14.
Abri fontes primárias e documentos de desenvolvedor, li as versões correntes de código aberto
listadas em R03, baixei os artigos de R14 e verifiquei as páginas indicadas. Para os jogos
comerciais não executei binários, não inspecionei código proprietário e não recebi os arquivos
que a EA distribui. Para The Sims, usei apenas fontes públicas. Para Dwarf Fortress, usei apenas
fontes públicas e a documentação do DFHack como pista externa, sem testar o jogo.

### 2.2 Integridade dos materiais recebidos

| Verificação | Condição | Resultado |
| --- | --- | --- |
| Manifesto do ZIP | `SHA256SUMS.txt`, 19 entradas, arquivos extraídos | **19/19** iguais; `SHA256SUMS.txt` não se autoverifica |
| Relatório publicado | `docs/studies/AI-Fantasy-Pesquisa.md` contra a cópia do ZIP, normalizando espaços, divisórias de tabela e cercas de código | Conteúdo textual igual; 12 diferenças de cerca e espaços. O relatório e o ZIP mantêm a revisão recebida |
| Matriz de fontes | `fontes.csv` | 241 alegações: 191 D, 16 T, 24 I, 8 H e 2 lacunas (`?`); contagem igual à síntese |
| Matriz do plano | `roadmap.csv` | 125 linhas: 19 P0, 13 P1, 13 P2 e 3 P3; 77 tarefas sem alteração, 47 tarefas alteradas e RET-00 novo; as 47 têm teste de quebra e aceite |
| Oráculo de R14 | `python reproduzir.py`, depois `experimentos.py` e `ponte_30.py`, em CPython 3.12.10/Windows | Executou; os JSON gerados mantiveram os hashes do manifesto. O teste de integridade do ZIP passou |
| DAG vigente | tabela de dependências do ROADMAP, leitura própria | 125 tarefas, 235 arestas, 53 níveis, entradas BASE-01 e PES-01, saída ENT-06; acíclico |
| Anexo de `deep-research.md` | 125 linhas de dependência contra o DAG | 125/125 tarefas iguais e 235/235 arestas iguais; nenhuma divergência |

Os hashes dos ensaios reexecutados foram: `resultados.json` `ee7b2289…`, `ponte_30.json`
`04dfe57f…` e `ensaio_contas.json` `091512d7…`, os mesmos do manifesto. A execução foi feita em
diretório temporário, fora da árvore versionada. Isso confirma reprodutibilidade dos controles
sintéticos; não é validação do produto nem de uma vila.

### 2.3 O que ficou fora

- Não reauditei R04–R13, exceto onde seus documentos aparecem nas referências de R14 e na
  comparação com o pedido de pesquisa. O plano tem 16 frentes e esta tarefa tinha quatro.
- O PDF de `Motive.c` é imagem. A nota de Hopkins foi lida; as fórmulas do código não foram
  reconferidas por OCR nesta sessão. O que sustento é o **estado de protótipo** e a mudança de
  representação, não uma fórmula comercial.
- O guia Prima de The Sims, o artigo da Game Developer de 2005 sobre The Sims 2 e outras fontes
  secundárias de R01 não foram todos reabertos quando não sustentavam as decisões conferidas.
  Não usei esses trechos como prova nova.
- A análise LifeSim não pôde ser recuperada na URL citada. As menções a “dez finalistas” foram
  registradas como lacuna, não como fonte confirmada.
- Os quatro anexos da pesquisa não foram reanexados nesta sessão. Para os números do relatório
  que aparecem no repositório, conferi os relatórios atuais: 400 pares, 800 execuções, 900 fatias
  por versão, mediana de 14,28 ms e log de 49,25 MB.

## 3. Propostas de alto custo e controles

As propostas abaixo são recomendações de **manutenção com limites**, não mudanças de regra. Cada
uma tem origem, confiança, rival mais barato, teste que a refuta, condição de abandono e ação para
quando a fonte faltar. Os IDs se apoiam nas tarefas do DAG e nas frentes de
[research-findings.md](<research-findings.md>).

| ID | Recomendação e tarefas | Origem e evidência delimitada | Versão conferida | Direito de uso | Independência | Confiança |
| --- | --- | --- | --- | --- | --- | --- |
| P-01 | Manter RET-00 antecipado; exigir verificação exata em domínio finito antes de efeitos externos. Tarefas: RET-00, REG-03, RET-05, APR-01. | R14, §§Ficha do problema inverso, Ponte exata e Protocolo; `experimentos.py`; `ponte_30.py`; Hobolth e Stone; Sheldon et al.; status UNKNOWN/INFEASIBLE do CP-SAT. | Relatório de 2026-12-18; arXiv:0910.1683v1 (2009); PMLR v28 (2013); documentação OR-Tools consultada em 2026-12-18. | Derivação e ensaios do projeto; artigos apenas para consulta; preprint arXiv sob `nonexclusive-distrib 1.0`; nenhum código redistribuído. | Os artigos são independentes do projeto. Os ensaios locais não são independentes do relatório, mas são determinísticos e foram reexecutados. | Alta no domínio finito e na aritmética exata; baixa para custo e cobertura de 50 anos. |
| P-02 | Manter a separação entre oferta, disponibilidade, ação, reserva e consentimento; não adotar a regra de seleção do jogo comercial como especificação. Tarefas: LAR-02, LAR-06, MEN-04, PSI-07, TEM-04. | R01; nota de Hopkins sobre Motive.c (1997); Forbus e Wright (2001), §2 e §3.4; e-mail de 19–21/08/1998, p. 23; Hopkins (2006); atualizações da EA de 2026; `cama()`. | Motive.c de 23/01/1997; Forbus e Wright de 31/05/2001; e-mail de 1998; relato de 07/11/2006; The Sims 4 PC 1.122.205.1030, 1.124.54.1030 e 1.128.90.1030. | Motive.c tem permissão de publicação e nenhuma licença de reutilização identificada; Forbus (2001) e e-mail são consulta; o repositório de Hopkins tem licença MIT; atualizações da EA são consulta. | Três relatos vêm do mesmo ecossistema Maxis/EA; o guia oficial é secundário. Não houve inspeção do código comercial. | Alta na existência das peças testadas; média na arquitetura cooperativa; baixa na regra final de seleção; alta no controle sintético de cama e turno. |
| P-03 | Manter a continuidade seletiva e não prometer reconstrução a partir de totais; medir cobertura, qualidade e custo em E3/RET-07. Tarefas: ARQ-01, REG-02, REG-04, RET-01 a RET-07. | R02; DF Talk 4, 9, 20 e 24; entrevistas de 2008, 2019 e 2023; diário de 0.47.x; notas de 0.40.01 e 0.44.01; índice oficial de versões. | Talk 4 (2009), Talk 9 (2010), Talk 20 (2013), Talk 24 (2020); 0.40.01 (07/07/2014); 0.44.01 (22/11/2017); 0.47.01 (29/01/2020); Classic 53.18 (17/12/2026). | Páginas da wiki de 0.40.01 e 0.44.01 declaram GFDL & MIT; transcrições e entrevistas são consulta; o espelho comunitário das notas não tem licença independente confirmada. | Todos os relatos de implementação são de Tarn Adams; a wiki reproduz notas e o espelho só repete o mesmo texto. Não há teste independente do runtime. | Alta em que não há demonstração pública de reconstrução; alta nas advertências de design; baixa em qualquer algoritmo interno atribuído ao jogo. |
| P-04 | Usar implementações abertas para testar propriedades do próprio motor, fixando revisão e licença; não atribuir seus mecanismos ao jogo original. Tarefas: TEM-03, ECO-04, USO-01. | R03; FreeSO (`VMContext.cs`); OpenTTD (`economy.cpp`); NetLogo; Repast Simphony; Mesa; MASON. | FreeSO em `2cf94cc76082d5fac47082ed22a06284601e1a67` (16/12/2026); OpenTTD citado em `20261216-master-g2ca63d67b7`; a documentação consultada em 18/12/2026 já mostra `20261218-master-g237f71bc54`; NetLogo 7.0.4; Repast 2.11; MASON 22. | FreeSO: MPL-2.0 no README; OpenTTD: GPL-2.0 no cabeçalho; Mesa: Apache-2.0; NetLogo, Repast e MASON exigem conferir licença antes de portar. Nenhum código foi copiado. | São implementações e frameworks de terceiros, independentes da Maxis/EA. FreeSO reimplementa The Sims Online e não é o SimAntics original. | Alta no fato de API documentado na revisão conferida; baixa na transferência para a vila e no algoritmo comercial original. |
| P-05 | Tratar análise externa, manuais e notas de versão como pistas e limites; não importar número de finalistas nem fórmula de seleção. Tarefas: MEN-04, TEM-05, REG-02, LAR-06. | R01; LifeSim; Hopkins (2006); Forbus e Wright (2001); notas da EA de 2026. | LifeSim citada como instalação de 20/07/2026; URL indisponível em 18/12/2026; Hopkins de 2006; Forbus de 31/05/2001; EA com as versões de P-02. | LifeSim não acessível, licença não conferida; notas da EA © consulta; Hopkins MIT; Forbus consulta. | A análise externa não é afiliada à EA; os relatos de Hopkins e Forbus são de autores do projeto em datas distintas; as notas da EA são oficiais. | Baixa para LifeSim; alta para os efeitos específicos descritos em notas de patch; nenhuma para uma fórmula comercial. |

| ID | Alternativa mais barata | Teste que pode refutar | Condição de abandono | Ação se a fonte ficar indisponível |
| --- | --- | --- | --- | --- |
| P-01 | Guardar tudo e reexecutar direto; ou rejeição simples conferindo apenas margens, sem verificador antecipado. | O oráculo de RET-00: seis alternativas geram quatro válidas, uma vira CD e nenhuma aceita B; massas exatas pelos dois sentidos; os padrões de 30 dias; e o teste cego E3. | Abandonar a antecipação se o verificador não separar os quatro resultados, se uma história válida for excluída, ou se a simulação direta for mais barata no menor caso com fronteira. | A derivação e os ensaios estão no repositório; manter o resultado finito, registrar a lacuna e não extrapolar a 50 anos. |
| P-02 | Política de maior utilidade imediata com desempate fixo, fila FIFO e rendição por prazo, sem reserva antecipada. | O caso de duas pessoas, uma cama e um turno: 18, 25,5, 33 e 23; 100 disputas simétricas com 50/50; troca de IDs e ordem; interrupção no sétimo segundo de uma fala de 15. | Abandonar a reserva se uma política mais simples cumprir E1/LAR-07 sem fome, bloqueio, alternância infinita ou perda de trabalho. | Manter o ensaio local e a escolha de produto; retirar qualquer número comercial do texto e registrar a lacuna. |
| P-03 | Manter toda a cidade em detalhe e reexecutar; ou não oferecer modo comprimido. | E3/RET-07 cego, com cobertura, massas, TV, Brier e custo; um histórico plausível e completo que contradiga a alegação de ausência; ou demonstração pública de reconstrução validada pelo mesmo simulador direto. | Reabrir o requisito de prova conjunta só se E3 mostrar que a simulação direta é mais barata que certificar. A ausência de demo em jogo comercial não é prova de impossibilidade. | Sem as falas de Adams, a lacuna continua; manter o teste E3 e não converter ausência de evidência em prova. |
| P-04 | Um heap mínimo local com busca linear de referência e nenhum código externo. | Ordem de inserção invertida, cancelamento, empate no mesmo instante, fim do dia e troca de prioridade; paridade com a referência; licença e revisão do código conferido. | Abandonar o comparador se a licença impedir o uso, se a revisão não puder ser fixada ou se ele não alterar decisão em teste controlado. | Usar apenas o próprio contrato e a referência local; registrar a indisponibilidade e não transformar relato em função. |
| P-05 | Usar somente as notas oficiais da EA e os testes locais; ignorar LifeSim e relatos antigos. | Recuperar a página citada ou um arquivo datado que identifique a versão; mesmo assim, continuar marcada como inferência externa. O teste principal é o contraste de políticas de finalistas no mesmo caso local. | Abandonar a pista se ela continuar inacessível, sem versão identificável, ou se o número de finalistas não alterar o controle. | Manter no máximo H ou lacuna; retirar LifeSim como fonte quantitativa; se uma nota da EA sumir, preservar o snapshot citado e não atribuir fórmula. |

## 4. Trechos originais conferidos

### 4.1 The Sims (R01)

- A [nota de Hopkins](<https://www.donhopkins.com/home/images/Sims/>) diz que o código é “the
  prototype for the soul of The Sims, which Will Wright wrote on January 23, 1997”, que o código
  mudou muito e que “there is no longer any ‘stress’ motive” e que “the game doesn't store
  motives in global variables, of course”. Também registra permissão de Will para publicar a
  imagem. **Confirmação:** o protótipo não equivale à implementação comercial; o uso permitido é
  de publicação, não há licença de reutilização identificada.
- O [texto de Forbus e Wright](<https://qrg.northwestern.edu/papers/Files/Programming_Objects_in_The_Sims.pdf>),
  versão de 31/05/2001, diz que versões comerciais têm a VM mas não o ambiente Edith, que a VM usa
  multitarefa cooperativa, que um objeto pode criar um intermediário social e que há árvore de
  verificação, anúncio e ação. A mesma seção afirma que Sims “choose … the behavior that
  maximizes their current happiness”. **Conferência:** as peças estruturais são documentais; a
  frase de maximização **não** é compatível com o sorteio entre finalistas descrito por Hopkins em
  2006. O relatório já limita o documento a “não é a fórmula final de escolha”.
- O [e-mail técnico de 1998](<https://donhopkins.com/home/TheSimsDesignDocuments/TechnicalEmail.pdf#page=23>)
  registra prioridades “being assigned” em 19/08 e, no mesmo fio, a implementação recém-feita de
  prioridades e o TODO sobre “Watch TV” que tem de reduzir a prioridade para a intervenção do
  jogador interromper. **Correção:** a linha da matriz que fala em “duração de certas interações”
  deve dizer **prioridade/interrupção**; a interrupção é o problema descrito.
- O [excerto de 07/11/2006](<https://github.com/SimHacker/WillWrightShowForFood/blob/0705cf1a86e90e8c3918e7cd3cff8083ca6a8c01/characters/will-wright/sources/2006-11-06-thesims-ai-test/don-reply-to-mats-knutsen.md#L30-L31>)
  diz “top ~5 actions” e “chooses one of those top several at random”; na linha 53 dá, como
  exemplo, relação com a cama +1,0 e decaimento ×0,95. O repositório tem
  [licença MIT](<https://github.com/SimHacker/WillWrightShowForFood/blob/0705cf1a86e90e8c3918e7cd3cff8083ca6a8c01/LICENSE>).
  **Conferência:** é relato retrospectivo do desenvolvedor, não código nem garantia de número.
- As notas oficiais da EA conferidas são [17/03/2026](<https://www.ea.com/games/the-sims/the-sims-4/news/update-3-17-2026>),
  [12/05/2026](<https://www.ea.com/games/the-sims/the-sims-4/news/update-5-12-2026>) e
  [22/09/2026](<https://www.ea.com/games/the-sims/the-sims-4/news/update-9-22-2026>). Elas
  confirmam as versões de PC citadas e os efeitos específicos (cooldown, correções de fila e de
  autonomia). Não publicam o algoritmo de seleção. **Direito de uso:** consulta; não
  redistribuído.
- A [análise da LifeSim](<https://lifesim.com/pt-br/research/how-the-sims-4-works>) retornou
  **HTTP 404** em 2026-12-18. O [índice de pesquisa](<https://lifesim.com/pt-br/research>) e o
  [índice em inglês](<https://lifesim.com/research>) não listam mais esse artigo. Os trechos que
  circulam em busca falam de dez opções ponderadas, mas não há versão estável para conferir a
  instalação, os pacotes ou a data. **Conferência:** a alegação não é verificável na fonte
  citada.
- O protótipo de 1997 e a documentação de 2001 têm origens comuns (Maxis/EA), mas papéis
  diferentes. Nenhum dos dois permite afirmar a regra de seleção do jogo lançado. O guia Prima
  de 2001 é fonte secundária. A conclusão de R01 deve continuar limitada a princípios
  transferíveis — oferta, disponibilidade, anúncio, ação, reserva e afinidade — e a testes
  próprios.

### 4.2 Dwarf Fortress (R02)

- No [DF Talk 4](<https://www.bay12games.com/media/df_talk_4_transcript.html>), Rainseeker propõe
  gerar história falsa ao examinar um anão e Adams responde que há discussões sobre as
  dificuldades, que eventos passados inventados podem gerar incoerências. No
  [DF Talk 24](<https://bay12games.com/media/df_talk_24_transcript.html>), a quinze anos, Adams
  diz: “We can't put the world-gen back in the bag, too many details get added to remove them”.
  **Conferência:** advertência de design e limitação de reinício; não demonstração de
  reconstrução.
- No [DF Talk 9, parte 2](<https://bay12games.com/media/df_talk_9_transcript_2.html>) a população
  abstrata de agricultores é discutida como economia de memória. No
  [DF Talk 20](<https://bay12games.com/media/df_talk_20_transcript.html>) aparecem migrantes
  históricos, sucessão em desenvolvimento e a admissão de que cargos antes não eram repostos.
  **Conferência:** continuidade seletiva e histórica, não reconstrução de todos os atos.
- Na [entrevista de 2023](<https://www.gamedeveloper.com/programming/how-tarn-adams-upgraded-and-optimized-dwarf-fortress-for-its-official-steam-release>),
  Adams diz que a ativação do mundo “has a lot of differences and incomplete portions” e que
  comparar 110 anos de geração com 100 anos mais dez anos de jogo muda a história. A
  [entrevista de 2019](<https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams>)
  descreve a história como registro de uma simulação com milhares de agentes. **Conferência:**
  versões e escopos diferentes; não é teste de um reconstruidor.
- As [notas preservadas de 0.40.01](<https://dwarffortresswiki.org/index.php?title=DF2014:Release_information/0.40.01&oldid=233524>)
  e [0.44.01](<https://dwarffortresswiki.org/index.php?title=DF2014:Release_information/0.44.01&oldid=233698>)
  têm rodapé **GFDL & MIT**, última edição em 12/11/2017 e 23/11/2017, e reproduzem texto
  atribuído a Toady One. O [índice oficial](<https://www.bay12games.com/dwarves/older_versions.html>)
  data 0.40.01 em 07/07/2014 e 0.44.01 em 22/11/2017, e traz 53.18 em 17/12/2026. O [espelho
  comunitário das notas](<https://github.com/Qartar/dwarf-fortress/blob/legacy/release%20notes.txt>)
  traz as mesmas notas. **Conferência:** a wiki não é a única cópia textual; é reprodução do
  mesmo anúncio, não uma fonte independente do comportamento. A licença da página é declarada;
  a nota de Toady One continua atribuída a ele.
- A [entrada de 29/01/2020 do diário](<https://www.bay12games.com/dwarves/index.html>) confirma
  artefatos furtados, interrogatório e relatos que podem indicar só o desaparecimento ou um nome;
  ela não fornece uma reconstrução de anos. **Conferência:** eventos e testemunhos documentados,
  sem prova de reconstrução integral.
- A [página de desenvolvimento](<https://www.bay12games.com/dwarves/dev.html>) reúne metas e
  notas de vários estágios; não pode ser lida como lista de funções concluídas. **Conferência:**
  coerente com a limitação do relatório.

### 4.3 Comparadores abertos (R03)

- O FreeSO declara, no [README](<https://github.com/riperiperi/FreeSO/blob/2cf94cc76082d5fac47082ed22a06284601e1a67/README.md>),
  licença **MPL-2.0** e que depende dos arquivos originais do jogo. O
  [VMContext.cs na revisão fixada](<https://github.com/riperiperi/FreeSO/blob/2cf94cc76082d5fac47082ed22a06284601e1a67/TSOClient/tso.simantics/VMContext.cs#L443-L466>)
  registra `VMFindBestAction` em `Opcode = 65` e, sob TS1, `Opcode = 3` com nome
  `find_best_interaction`. **Conferência:** o registro confere; a função de decisão do jogo
  original não é revelada por isso.
- O [código do OpenTTD](<https://docs.openttd.org/source/d9/ddd/economy_8cpp_source>) tem
  cabeçalho **GPL-2.0** e traz `GetTransportedGoodsIncome` e `DeliverGoods`. A revisão citada no
  relatório é `20261216-master-g2ca63d67b7`; a consulta de 18/12/2026 já mostra
  `20261218-master-g237f71bc54`. **Conferência:** a revisão se moveu; tarefas futuras devem fixar
  commit, não usar `master` como versão. Nenhum código foi copiado.
- A documentação do [NetLogo](<https://docs.netlogo.org/programming>) diz que um agentset está
  “always in a random order” e muda a cada uso. A do
  [Repast 2.11](<https://repast.github.io/docs/api/repast_simphony/repast/simphony/engine/schedule/ScheduleParameters.html>)
  diz que número maior significa prioridade maior. O [Mesa](<https://mesa.readthedocs.io/stable/_modules/mesa/agentset.html>)
  documenta `shuffle_do`; a licença indicada pelo relatório é Apache-2.0. O MASON 22 exige
  consulta de licença antes de portar. **Conferência:** as propriedades usadas como contraste
  estão delimitadas; não são especificações do AI Fantasy.
- O relatório lista explicitamente a ordem de prioridades oposta entre NetLogo, MASON e Repast.
  **Conferência:** o ponto transferível é expor fases semânticas e não repassar números de
  prioridade. Não há dependência do projeto nesses frameworks.

### 4.4 Matemática e reprodução (R14)

- [Hobolth e Stone, 2009](<https://arxiv.org/abs/0910.1683>) é o artigo de arXiv:0910.1683v1,
  publicado em *Annals of Applied Statistics* 3(3), pp. 1204–1231,
  DOI [10.1214/09-AOAS247](<https://doi.org/10.1214/09-AOAS247>). A seção 2 apresenta:
  **Algoritmo 2** (rejeição modificada), **Algoritmo 3** (amostragem direta), **Algoritmo 5**
  (uniformização), com a distribuição do número de mudanças na equação (2.9). **Correção:** o
  relatório cita “algoritmos 2 a 4”; deve citar **2, 3 e 5**. A fórmula (2.9) e o algoritmo 5
  estão na p. 8. O preprint é disponibilizado sob
  [licença arXiv de distribuição não exclusiva](<https://arxiv.org/licenses/nonexclusive-distrib/1.0/>);
  a publicação tem os direitos do periódico. Uso: consulta, sem redistribuição.
- [Sheldon, Sun, Kumar e Dietterich, 2013](<https://proceedings.mlr.press/v28/sheldon13.pdf>)
  está em ICML 30, PMLR v28. O resumo e as seções 2–3 confirmam a estrutura de modelos coletivos
  para contagens agregadas, a NP-dificuldade da inferência exata e o limite de independência entre
  pessoas. [OR-Tools](<https://developers.google.com/optimization/cp/cp_solver>) distingue
  `INFEASIBLE` de `UNKNOWN`; a documentação de
  [fluxo de custo mínimo](<https://developers.google.com/optimization/flow/mincostflow>) descreve
  o modelo de capacidades. Uso: consulta.
- Os ensaios de R14 conferidos são **T**, não **D** nem validação empírica. A reexecução confirmou:
  - `experimentos.py`: quatro trajetórias válidas em seis alternativas, uma única CD, nenhuma
    aceita B; TV exata de 5/16 e de 7/16; coincidência de 25/64; 1.022 caminhos binários; e o
    caso de cama com 18, 25,5, 33 e 23.
  - `ponte_30.py`: 16.378.752 padrões, 558 estados, massas 40.703.631.919.100.928,
    263.193.393.090.714.624 e 140.692.408.378.589.184, com chances de cuidado no dia 16 de
    39,1405%, 63,3840% e 43,5132%.
  - `ensaio_contas.py` e `reproduzir.py` também fecharam. Os hashes finais são os do manifesto.
- **Limite:** esses testes usam pesos e domínios artificiais, com oportunidades previamente
  fixadas. Não mostram que uma vila de 50 anos é viável nem que a frequência de uma pessoa real
  é predita. O relatório diz isso repetidamente; a revisão mantém.

## 5. Contradições, versões e lacunas

| Caso | Evidência | Resolução nesta revisão |
| --- | --- | --- |
| Regra de seleção em The Sims | Forbus e Wright (2001): maximizar a felicidade; Hopkins (2006): sortear entre cerca de cinco; LifeSim (Sims 4): dez ponderados | Versões, anos e métodos distintos. Nenhuma vira parâmetro; P-02/P-05 e C-02. A contradição é registrada, não harmonizada por decreto. |
| “Duração” em 1998 | E-mail do desenvolvedor fala de prioridade/interrupção; a matriz fala de duração | Corrigir a palavra na matriz; a fonte primária é o e-mail. C-02. |
| World activation | Nota de 0.40.01 anuncia ativação parcial; entrevista de 2023 diz que há partes incompletas | Não há contradição: o próprio anúncio ressalva partes não ativas. A limitação é preservada. |
| Wiki como fonte | 0.40.01 e 0.44.01 têm rodapé GFDL/MIT; espelho traz a mesma nota | A wiki não é a única cópia textual, mas todas as cópias são do mesmo autor. Não é prova independente do runtime. C-03. |
| Protótipo versus jogo comercial | Nota de Hopkins chama o código de protótipo; Forbus descreve o jogo base | Artefatos e versões diferentes; não usar Motive.c como prova da implementação comercial. P-02. |
| LifeSim | URL da análise retorna 404; o artigo não aparece nos índices atuais | Fonte indisponível: manter como inferência externa de baixa confiança ou H; não usar no cálculo. C-05. |
| Revisões móveis | FreeSO estava em `master`; OpenTTD mudou de 16 para 18/12/2026; Mesa usa `stable` | Fixar commit/tag e data; tarefas futuras não devem tratar `master`/`stable` como imutáveis. C-04. |
| Independência limitada em R02 | Quase todas as falas de implementação são do mesmo desenvolvedor | A conclusão fica restrita a “não há demonstração pública”; não se converte em descrição do algoritmo. P-03. |

**Lacunas que permanecem.** Não há demonstração pública de reconstrução integral em Dwarf
Fortress ou em outro jogo; não há acesso ao algoritmo comercial de The Sims; não há dados brutos
para resolver as diferenças de arredondamento apontadas na auditoria do relatório; não há
medição de uma vila de 50 anos; não há verificação independente do comportamento de 0.40.01 e
0.44.01 em execução. A análise LifeSim está inacessível. O trecho de `Motive.c` em imagem não foi
OCR-conferido. Essas lacunas não são resolvidas por um teste sintético.

## 6. Casos da lista de testes

1. **Fórmula só descrita em wiki.** As duas linhas com a wiki como fonte primária (R02, 0.40.01 e
   0.44.01) descrevem versões e funcionalidades, não uma fórmula. A matriz as classifica como
   `I`/média e o relatório limita a confiança. Se uma tarefa futura encontrar uma fórmula apenas
   em wiki, ela deve ficar como **H/lacuna** e não virar parâmetro; a regra está em §4.2, §5 e
   P-03. A wiki de 0.40.01 tem espelho textual, mas isso resolve a autenticidade do texto, não o
   comportamento do jogo.
2. **Fonte contradiz relato de desenvolvedor.** O caso está em §4.1 e §5: Forbus e Wright (2001)
   descrevem maximização; Hopkins (2006) descreve sorteio entre poucos finalistas; a análise
   externa de Sims 4 descreve dez ponderados. Também há o contraste, mais fino, entre “duração” na
   matriz e “prioridade/interrupção” no e-mail de 1998. A resolução é registrar versão, autoria e
   escopo, não escolher um número. P-02, P-05 e C-02.
3. **Tarefa afetada já tem consumidores.** Nenhum prompt foi alterado. Conferi os consumidores:
   PES-01 tem APR-03 e RET-00 (34 descendentes); RET-00 tem APR-01 (33); LAR-06 tem ECO-02,
   LAR-07, PSI-06, PSI-07 e VID-02 (96); MEN-04 tem ECO-06, MEN-05 e MEN-06 (69); USO-01 tem
   ENT-02, USO-02 e USO-03 (9). Se uma dessas tarefas mudasse, a correção teria de alcançar os
   consumidores; como as correções são de texto de apoio, nenhuma aresta foi tocada. Ver §7 e §8.
4. **Protótipo de 1997 como prova comercial, ou página de comunidade como fonte única da
   reconstrução.** A nota de Hopkins e Forbus (2001) mostram por que o protótipo não serve como
   especificação comercial; a wiki e o espelho do anúncio mostram por que a página não é fonte
   única do texto nem prova de reconstrução. Nenhuma decisão do plano atual se apoia nisso; se
   uma proposta futura depender de uma dessas fontes, ela deve ser tratada como H ou bloqueada
   pelo sinal do prompt. P-02, P-03, §4.1, §4.2 e §5.

## 7. Correções por tarefa e por sucessor

| ID | Correção | Tarefa diretamente afetada | Ajuste no documento da tarefa | Consumidores diretos e descendentes | Efeito no DAG |
| --- | --- | --- | --- | --- | --- |
| C-01 | Trocar a citação “algoritmos 2 a 4” por **algoritmos 2, 3 e 5, eq. (2.9)** em Hobolth e Stone. | PES-01, RET-00, RET-04, REG-03 | Nota de leitura; os prompts não trazem a numeração. | APR-01 (33); RET-05 (14); REG-04 (25) | Nenhum. |
| C-02 | Corrigir “duração de certas interações” para **prioridade/interrupção** na linha de 1998; manter separados os relatos de seleção e não fixar cinco, dez ou maximização. | LAR-06, MEN-04 | Nenhum prompt contém os números; a nota de leitura basta. | LAR-06: ECO-02, LAR-07, PSI-06, PSI-07, VID-02 (96). MEN-04: ECO-06, MEN-05, MEN-06 (69). | Nenhum. |
| C-03 | Atualizar licença de proveniência: wiki de 0.40.01/0.44.01 em **GFDL & MIT**; repositório de Hopkins em **MIT**; manter a ausência de licença de reutilização para Motive.c. | VID-06, POD-02, REG-04, ECO-01, ARQ-01 | Nota de leitura e matriz; usar paráfrase e citação, não redistribuir. | VID-06 → VID-07 (64); POD-02 → NAR-01, PAI-01, VIL-04 (52); REG-04 → REG-05, RET-01 (24); ARQ-01 → ARQ-02, LAR-03, LAR-04 (106). | Nenhum. |
| C-04 | Fixar revisões de código aberto: FreeSO em `2cf94cc…`; OpenTTD no snapshot citado ou em commit escolhido; registrar a consulta de Mesa/NetLogo/Repast/MASON. | USO-01, ECO-04, TEM-03 | Guardar a revisão no registro de evidência; não usar `master`/`stable` como versão. | USO-01 → ENT-02, USO-02, USO-03 (9); ECO-04 → ECO-05, ECO-06 (63); TEM-03 → TEM-04 (113). | Nenhum. |
| C-05 | Retirar LifeSim como fonte quantitativa enquanto a página estiver indisponível; manter no máximo H/I de baixa confiança. | MEN-04, TEM-05, REG-02 | Ajuste de nota; nenhuma fórmula. | MEN-04 (69); TEM-05 → ARQ-02, LAR-01 (110); REG-02 → REG-03 (26). | Nenhum. |

Nenhum prompt foi modificado por esta auditoria. A cópia dos prompts no ROADMAP, o índice e os
diagramas não mudaram. A única mudança de estado é a linha de PES-01, quando o PR abrir.

## 8. Dependências e consumidores

**Nenhuma correção de dependência foi proposta.** O DAG vigente foi lido de novo e conferido:
125 tarefas, 235 arestas, 53 níveis, entradas BASE-01 e PES-01, saída ENT-06, sem ciclo. O anexo
compacto de [deep-research.md](<deep-research.md>) tem exatamente as mesmas 125 tarefas e 235
arestas. A criação de RET-00 e as três arestas novas já registradas no ROADMAP são suficientes.

| Candidato considerado | Por que não adotar agora | Consumidores que seriam afetados |
| --- | --- | --- |
| Acrescentar BASE-01 diretamente a RET-00 | Já é pré-requisito transitivo por BASE-03; a aresta extra não anteciparia nada e ampliaria a contagem sem efeito de disponibilidade. | RET-00 e 33 descendentes. |
| Retirar PES-01 de RET-00 depois do fechamento desta tarefa | A aresta representa a auditoria que libera RET-00; removê-la apagaria a procedência da decisão. PES-01 concluída é a condição de liberação, não motivo para reescrever o DAG. | RET-00 e APR-01 (33). |
| Acrescentar uma tarefa de auditoria de fontes a LAR-06/MEN-04 | As ressalvas são de leitura, não um novo contrato; criaria bloqueio falso para 96 e 69 descendentes, sem teste que refutasse essa necessidade. | LAR-06/MEN-04 e seus descendentes. |
| Acrescentar uma nova tarefa de auditoria de licenças a USO-01/ECO-04/TEM-03 | As licenças das fontes usadas são conhecidas no escopo em que são usadas; o que falta é fixar revisão no registro de cada tarefa, não uma nova porta. | USO-01, ECO-04, TEM-03 e descendentes. |
| Dividir RET-00 ou RET-07 novamente | A separação entre oráculo pequeno e teste cego já existe; a auditoria não encontrou nova mistura de responsabilidades. | APR-01 e os sucessores de RET-07. |

**Disponibilidade após PES-01.** RET-00 continua “Aguarda” porque BASE-03 segue pendente; APR-03
continua “Aguarda” porque APR-02 segue pendente. Nenhuma outra tarefa tem PES-01 como dependência
direta. As decisões do maintainer, os níveis, os prompts e os contratos de aceite permanecem.

## 9. Coerência com o pedido de pesquisa

| Ponto de [deep-research.md](<deep-research.md>) | Verificação |
| --- | --- |
| Revisão de referência `0e047c5`, motor `0.12.0` | Confere. Não houve mudança de código entre `0e047c5` e `1c1a951`; o motor continua `0.12.0`. |
| “A auditoria de fontes prevista em PES-01 continua pendente” | Estava superada pela conclusão desta tarefa; o pedido foi atualizado para apontar esta revisão. |
| 800 execuções, 900 fatias, mediana de 14,28 ms e log de 49,25 MB | Conferem com os relatórios atuais do repositório; são medições de cena, não da vila. |
| Registro de versão e duas fontes independentes | O relatório atende na maior parte; as exceções são as revisões móveis (C-04), a fonte LifeSim removida (C-05) e a dependência de relatos de um só autor em R02. O pedido ganhou a orientação de fixar commit/tag/data para código e documentação viva. |
| Alcance do protótipo e ausência de equivalência | O pedido já pedia verificar; a leitura confirmou o limite. |
| Anexo compacto de 125 tarefas | Idêntico ao DAG vigente em tarefas e arestas. |
| Menor conjunto de mudanças no ROADMAP | A pesquisa propôs uma tarefa e três arestas; a presente auditoria não acrescenta outra mudança estrutural. |

## 10. Limites, reversão e o que mudaria a revisão

- **Limite principal.** A revisão confirma o que as fontes dizem e o que os ensaios pequenos
  mostram. Não mede a vila, não executa os jogos comerciais e não substitui a calibração. Uma
  decisão de produto não muda por causa desta revisão.
- **Reversão.** O documento é uma auditoria; reverter significa remover a seção acrescentada a
  [research-findings.md](<research-findings.md>), este arquivo e os links de estado, sem tocar em
  regras, arestas ou histórico. A revisão anterior da pesquisa permanece intacta no relatório e no
  ZIP.
- **O que mudaria a revisão.** (a) Uma demonstração pública, reproduzível e validada de
  reconstrução integral de um intervalo; (b) o acesso a uma fonte original que mostre a regra
  comercial de seleção de The Sims; (c) uma execução que contradiga a nota de 0.40.01 ou mostre
  que a wiki distorce o texto; (d) um custo de E3/RET-07 que torne a simulação direta mais barata
  que a certificação; (e) a volta de uma cópia verificável da análise LifeSim com versão
  identificada. Até lá, as hipóteses anteriores continuam provisórias.
