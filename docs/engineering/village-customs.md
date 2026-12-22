# CUL-01 · Origem, pressão e escolha diante de um costume

Versão 1. Hipóteses locais definidas antes de abrir os resultados do ensaio.
O [ADR 0088](../architecture/adr/0088-village-customs.md) delimita a autoridade.
As [entradas de controle](../../eval/village/society/customs/README.md) e o
[relatório](../evaluation/2026-12-22-cul-01-village-customs.md) separam previsão de medição.

## Lista anterior ao primeiro teste

1. Um jovem reproduz um gesto visto do mestre com prestígio ou cuidado efetivo.
   Sem exemplo, nem a origem familiar nem a pressão permitem inventar o passo.
2. Com experiência própria de −3 e custo percebido de recusa 5, um morador cumpre
   a prática em público. Retirado o custo, contesta. Sua aprovação continua −3.
   A testemunha só vê a conduta. Nenhuma técnica ou crença é concedida.
3. Um grupo isolado segue a sua própria orientação. Quando duas orientações se
   encontram, ambas permanecem explicáveis. Sair e reentrar não reativa uma ameaça
   antiga. O prefixo permanece igual ao reabrir o histórico.
4. Verificar o alcance da informação direta, a ordem das entradas, sobreposições
   e versões inválidas. Coerção não passa por cima da recusa de contato em DIL-02.

Na revisão, após ver os oito casos e a matriz sintética, acrescentamos dois
controles de integridade. Um aviso emitido antes da readmissão e reapresentado
depois não pode renovar pressão. Uma cópia com custo diferente do fato direto
não pode alterar a conta. A escala e a matriz previstas permanecem iguais.

## Hipóteses da primeira versão

Uma prática referencia uma parte concreta de técnica de MEN-07. Um costume
de grupo indica praticar ou recusar. A conduta observável é o gesto ou a recusa
explícita diante da ocasião. Executar o método completo exige outra decisão. Uma proposta de
reconciliação exige ainda consentimento bilateral para conversar. O resultado não
transfere material, habilidade, recursos, perdão, poder ou bem-estar.

Para este perfil, a qualidade percebida na última prática ou uso pessoal que
reproduziu aquele gesto é um indicador de satisfação. A aprovação íntima vale
`trunc((qualidade − 5000) / 1000)`, de −5 a +5. Imitar não conta como
experiência própria. Sem prática, a aprovação fica em zero. A influência do
exemplo só participa na **ausência** de experiência. Além de ver o gesto
do modelo, é preciso partilhar grupo com ele ou ter recebido seu cuidado
naquela data. O prestígio usa a confiança e a reputação na direção do aprendiz para o
modelo quando chegou a observação, `trunc((confiança + reputação) / 2000)`
limitado a 0…5. Cuidado efetivo acrescenta um. Ler não confere prestígio.

Cada norma conhecida soma o custo percebido de contrariá-la, de 0 a 10,
com sinal positivo para praticar e negativo para recusar. Vale a última
comunicação direta ainda aplicável, inclusive a retirada por zero. É preciso
também que haja outro membro atento. Com gesto lembrado e ocasião possível,
resultado positivo leva a praticar, negativo a recusar, empate a aguardar.
A causa é coerção se remover o custo muda a escolha, influência se retirar o
exemplo muda a escolha restante, experiência própria nos demais atos. O histórico
privado preserva os termos da conta e a comparação com cada norma.

A escala, a precedência da experiência e o uso da qualidade como indicador são
escolhas deste ensaio. Não são estimativas sobre pessoas reais.

## Contrato do motor

O coordenador chama `villageCustomsAt(context, journal, at)`. O resultado
é a reconstituição privada de um titular até o segundo `at` inclusive.
O motor não avança o tempo. Não há sorteio, filtro por idade, rótulo de
instituição ou escrita nos históricos de origem. Consulte o
[esquema estrito](<../../packages/engine/src/village/custom-schema.ts>).

### Entradas

O diário `VillageCustomRequest` v1 exige `resident` e as quatro coleções
abaixo. Cada coleção usa identificadores positivos únicos no próprio espaço.
Referências pessoais e segundos começam em zero. O perfil aceita inteiros
sem sinal de 32 bits. Um fim nulo representa um intervalo aberto.

| Campo | Limite | Conteúdo |
| --- | ---: | --- |
| `practices` | 1…64 | `id`, `kind` (GESTURE ou RECONCILE), `technique`, `index` de 1 a 8 e `gesture` |
| `memberships` | 512 | `id`, `group`, `resident`, `from`, `until` |
| `norms` | 128 | `id`, `group`, `practice`, `founder`, `since`, `until`, `expected` (DO ou REFUSE) |
| `occasions` | 512 | `id`, `at`, `practice`, `meeting`, `other` (interlocutor distinto só para RECONCILE, nulo nos demais casos) |

Um vínculo ou norma inclui o início e exclui o fim. Uma pessoa pode
pertencer a vários grupos. Duas participações no mesmo grupo não se
sobrepõem. Uma orientação por prática e grupo pode vigorar a cada instante.
O fundador deve pertencer ao grupo ao instituir a norma. O coordenador
declara a origem e a vigência, sem presumir que o fundador tem poder de
punir ou que um integrante conhece a prática. A projeção oculta encerramentos
posteriores ao corte. Cada titular tem no máximo uma ocasião por segundo.

O contexto mantém unidos os seguintes comprovantes de uma revisão autenticada.

- A fundação valida a agenda de [encontros](<village-visits.md>).
  O titular e ao menos outra pessoa devem prestar atenção no encontro
  durante a ocasião. A saída registrada em MEN-07 remove a presença desde
  aquele segundo, inclusive para o cálculo da pressão.
- A [família](<village-family.md>) prova o cuidado no instante do gesto.
  Filiação, adoção e endereço não substituem essa prova.
- A [aprendizagem](<village-skills.md>) fornece o último passo recebido
  até a ocasião e sua interpretação particular. O prazo original só se renova
  pelo exercício comprovado que ainda usava aquela parte. A aprovação anterior
  pode ser lembrada sem que o gesto ainda esteja disponível. Um engano de
  interpretação não dá prestígio ao modelo pelo gesto imaginado.
- As [relações](<village-relationships.md>) fornecem no máximo um corte
  por direção e segundo. Para um modelo elegível, exigir o corte do aprendiz
  sobre ele no recebimento. Para reconciliação, consultar as duas direções
  exatamente na ocasião. Sem contato direto autorizado não há gesto nem
  reabertura automática. A evidência da outra direção só participa da permissão.
- O arquivo contém comunicações pessoais. A revisão de entrada é do
  coordenador. Só a projeção autorizada do titular alimenta seu histórico.

### Avisos

Uma comunicação é uma observação ou ocorrência do motor com cópia direta
do próprio destinatário, profundidade zero, mesmo instante de ocorrência,
percepção e recebimento, cinco valores idênticos aos campos visíveis do
registro, origem `DIRECT_HISTORY` e sujeito residente igual ao destinatário.

| Atributo | Significado |
| --- | --- |
| `FLAG` | 8801 |
| `COUNT` | Identificador da norma |
| `TERM` | Emissor distinto do titular |
| `AMOUNT` | Custo percebido, inteiro de 0 a 10 |
| `VALUE` | Causa positiva e única no histórico de avisos do titular |

A norma, o vínculo do emissor e o do titular devem estar vigentes na emissão.
Avisos alheios, fragmentos e cópias divergentes não produzem pressão. Repetir
o mesmo comprovante tem um efeito. Evidências locais diferentes com a mesma
causa ou simultâneas sobre a mesma norma invalidam a reconstituição. Ordenar
por segundo e identificador de norma antes de aplicar um aviso. Uma ocasião
no mesmo segundo já considera o aviso. Se qualquer vínculo original termina,
o aviso permanece no histórico e deixa de participar da escolha. O conhecimento
do exemplo observado na época não depende de permanecer no grupo.

### Decisão e projeção

`VillageCustomHistory` é uma auditoria exclusiva do coordenador. Registra
`memberships`, `notices` e `decisions`. Cada decisão conserva a ocasião,
o exemplo, a experiência, aprovação, influência, pressão, soma, normas
aplicáveis, testemunhas, resposta e causa. As normas guardam a comparação
CONFORM, DISSENT ou IDLE. O mesmo ato pode contrariar um grupo e seguir outro.

O coordenador autentica a identidade do leitor e entrega somente
`readVillageCustomConduct(history, { observer, at })`. A saída contém
`resident`, `at`, `meeting`, `practice` e `action` (DO ou REFUSE) só
para quem prestava atenção. WAIT não comunica uma intenção. Empate resulta
em UNDECIDED. Falta de gesto, atenção ou acesso resulta em UNAVAILABLE.
Uma testemunha não recebe o motivo, a audiência, o aviso ou qualquer
pontuação. Essa saída por si só não altera uma memória ou relação alheia.

O motor recusa esquema e intervalos inválidos com `INVALID_CUSTOMS`, contexto
incoerente com `INVALID_CONTEXT`, prova necessária ausente ou contraditória
com `INVALID_EVIDENCE` e consulta inválida ou futura com `INVALID_READ`.
Não há publicação parcial. Para reabrir, validar os diários originais,
reconstituir os livros e cortes dirigidos na mesma revisão e repetir a chamada.
O hash compara resultados, sem autenticar a origem. Alterar um registro de
entrada já confirmado equivale a outra revisão, fora da continuação válida.
