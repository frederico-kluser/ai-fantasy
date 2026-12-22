# ADR 0046 — Embutir encontros locais no tempo da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0037](<0037-village-transactions.md>),
  [ADR 0038](<0038-village-advance.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>),
  [ADR 0042](<0042-village-visits-and-local-encounters.md>), LAR-01, LAR-02,
  LAR-03, R04 e R07,
  [contrato da vila](<../village.md>) §3.4 e §6,
  [encontros locais](<../../engineering/village-encounters.md>)

## Contexto

LAR-02 deixou pronta a agenda individual, o índice de presença e os encontros
com atenção explícita. O motor de conversa continua resolvendo uma fatia em
ticks de cinco segundos: um ato custa um, dois, três ou seis ticks; o passo
resolve o ato e avança todos os ticks de uma vez. Entre uma decisão e o fim do
ato, porém, a vila tem compromissos, chegadas, cobranças e urgências no
calendário. Uma fala de quinze segundos interrompida aos sete não pode duplicar
o primeiro tick, perder os dois segundos já decorridos nem reinventar a
semântica que já foi emitida.

Três relações precisam continuar separadas: entrar no lugar, estar presente e
prestar atenção. Um encontro de nove presentes não cabe no elenco de oito do
motor de conversa sem uma política visível: não se apaga o nono, não se
transforma quem só está presente em ouvinte e não se concede atenção retroativa
a quem chega depois. Alguém precisa também ser a autoridade de cada segundo e
de cada efeito: a cena local não pode pausar a vila nem somar sua duração ao
relógio global.

## Decisão

1. **Projeção de participantes versionada.** A projeção de um encontro expõe
   grupos visíveis: a atenção inteira, os presentes, o elenco (os primeiros
   oito da atenção em ordem de residente), o transbordo de atenção, os
   observadores presentes fora da atenção e os autorizados a entrar. A
   política é um campo constante do documento. Nenhum residente é descartado;
   o transbordo mantém agenda e atenção, pode atender a outro encontro e nunca
   vira ouvinte do primeiro. A entrada continua sendo lida da fundação.
2. **Ligação explícita do elenco.** O personagem `i` da cena legada corresponde
   ao residente `cast[i]`. A abertura exige o elenco exato, no início da fatia,
   sem jogador aguardado e sem fim; a fundação, as visitas e o arquivo não são
   alterados, e o `offstage` da cena preserva os vínculos de quem não
   participou.
3. **Continuação serializável.** O passo legado é dividido em decisão e ticks
   pela mesma função de decisão que `step` usa (`beginStep`). A decisão fecha o
   seu drawer e o primeiro tick abre o próximo com o rng devolvido. O
   `EncounterState` versionado guarda o comando decidido, os ouvintes da
   emissão, os ticks pendentes, o resto corporal e o próximo instante
   (`instant + ticks pendentes × 5`); a espera do jogador continua no estado
   legado.
4. **Semântica emitida na decisão.** O ato ou silêncio é resolvido no instante
   da decisão, como no motor antigo; os ouvintes são congelados nesse instante.
   O ato vira fato temporal e fato do arquivo de ARQ-01 (`SPEECH` ou
   `OCCURRENCE`) com autor e ouvintes como participantes, leitores e
   destinatários de cópias privadas; a chegada posterior não recebe leitura nem
   cópia. O silêncio vira `OBSERVATION` com a atenção.
5. **Ticks de cinco segundos e eventos externos.** `advanceEncounter` executa
   um tick por vez. Eventos externos com instante no intervalo do tick são
   aplicados antes dele, ordenados por instante e id; repetir o mesmo id e
   conteúdo é ocioso, repetir com outro conteúdo é conflito, e um evento novo
   no passado é recusado. `ARRIVAL` e `CHARGE` registram fatos temporais sem
   interromper; `URGENCY` cancela o tick corrente e os futuros, soma os segundos
   decorridos do tick cancelado ao acumulador corporal e mantém os eventos do
   mesmo instante. Eventos posteriores ficam em `remaining`.
6. **Fatos temporais de saída e de evento.** Uma saída de um tick vira
   `OCCURRENCE` com o residente e a atenção como leitores. A chegada vira
   `OCCURRENCE` com o residente e a atenção; a urgência vira `OCCURRENCE` com a
   atenção e os ticks executados e cancelados; a cobrança vira `PAYMENT`
   privado do residente. Nenhum desses fatos altera saldo, mora ou herança nesta
   etapa.
7. **Paridade com o passo antigo.** Sem evento externo, decisão e avanço
   produzem os mesmos eventos, os mesmos sorteios (`seq`, tick, fluxo,
   resultado) e o mesmo estado da cena que `step`. A implementação reutiliza
   `beginStep`, `advanceTick` e `finishStep`; não há regra paralela de ato,
   silêncio, saída ou fim de fatia.
8. **Duração local e conclusão global.** A cena local não pausa a vila nem soma
   sua duração ao relógio global. Os eventos externos usam o instante absoluto
   da vila, e a agenda e o avanço de TEM-04/TEM-05 continuam processando o
   vencimento, uma vez, no mesmo instante em que a cena é interrompida. Ficam
   fora desta etapa o mercado completo, a sucessão patrimonial, os direitos
   completos de moradia, a narração, as rotas físicas, o mapa contínuo e a
   persistência.

## Consequências

### Positivas

- A fala longa pode ser interrompida em qualquer segundo sem perder a semântica
  já emitida, sem repetir o tick encerrado e sem inventar um passo parcial.
- O nono residente continua visível, com agenda e possibilidade de outro
  encontro, o que separa o limite de elenco de uma regra demográfica.
- A ausência, a presença sem atenção e a chegada posterior não vazam para os
  ouvintes, porque a lista de ouvintes e as cópias privadas nascem na emissão.
- A continuidade é dados versionados e serializáveis, o que permite gravar,
  retomar ou intercalar eventos sem chamar modelo nem relógio de parede.
- A vila não depende da cena para avançar: o vencimento externo conserva o seu
  instante e a sua execução única.

### Negativas / custos

- A cena legada conhece apenas ticks de cinco segundos; o resto corporal é
  guardado como acumulador, sem um tick parcial novo nesta etapa. Uma regra
  futura que consuma esse resto precisará definir o seu efeito.
- O elenco é fixado na abertura. Chegadas registradas no meio da fala não
  alteram os ouvintes nem adicionam personagens à cena; para isso seria preciso
  uma nova fatia.
- Os fatos de ato no arquivo condensam o rótulo em campos inteiros (`AMOUNT`,
  `COUNT`, `FLAG`, `TERM`, `VALUE`); o rótulo completo permanece no fato
  temporal e no registro legado da cena.
- A validação do arquivo e das visitas a cada abertura pode custar O(n²) nos
  piores casos, como nas etapas anteriores.

### Riscos

- Quem gravar futuramente a continuação precisa validar a versão e a
  consistência de `pending` e `nextInstant`; abrir um documento de versão
  desconhecida deve continuar sendo recusa tipada.
- Se alguma regra futura passar a considerar quem está presente como ouvinte ou
  a derivar acesso da presença, os critérios de LAR-02 e LAR-03 deixam de valer
  e o contrato precisa de novo ADR.
- Consumir o resto corporal duas vezes ou reexecutar um tick cancelado
  quebraria a contagem única de segundos; o campo `executedTicks` e o
  acumulador são a fonte dessa conferência.

## Alternativas consideradas

- **Diferir a semântica do ato para o fim da fala.** Rejeitada: o motor de
  conversa resolve consequências antes dos ticks; diferir o significado seria
  uma regra nova e modificaria a paridade com `step`.
- **Estender o motor legado para segundos arbitrários.** Rejeitada: os ticks
  de cinco segundos, o drawer por tick e o hash fazem parte do contrato da
  modalidade de conversa; alterá-los afetaria sessões e gravações antigas.
- **Adicionar o nono presente ao elenco ou descartá-lo.** Rejeitada: o elenco
  tem limite de oito; descartar apaga um morador e adicioná-lo faria a atenção
  e a apresentação dependerem da contagem.
- **Tratar a atenção como elenco inteiro ou o lugar como ouvinte.** Rejeitada:
  confunde presença, atenção e acesso, e cria ouvintes que não estavam na
  emissão.
- **Pausar a vila durante a cena ou somar a duração local ao calendário.**
  Rejeitada: duplicaria o tempo e paralisaria vencimentos e outros encontros.
- **Registrar a cobrança localmente e liquidá-la na cena.** Rejeitada nesta
  etapa: saldo, cobrança e mora pertencem a LAR-04; aqui a cobrança é apenas
  um fato temporal no instante externo.

## Critérios de verificação

- Nove residentes no quadrado: o elenco tem oito, o nono aparece no grupo
  visível (observador ou transbordo), mantém a agenda e pode atender a outro
  encontro; a soma dos grupos não perde morador.
- Um sussurro emitido antes da chegada do terceiro: os ouvintes da emissão são
  apenas os da atenção; a projeção e as cópias do entrante não contêm o ato.
- Uma fala de 15 s interrompida em 7 s: `executedTicks = 1`,
  `cancelledTicks = 2`, `bodySeconds = 2`, `pending.ticks = 0`, `nextInstant` no
  instante da urgência, estado igual ao legado depois de um tick e semântica
  preservada.
- Sem eventos externos, decisão e avanço de três decisões coincidem com `step`
  em eventos, sorteios e estado.
- Chegada em 6 s, urgência e cobrança em 7 s: cada efeito aplicado uma vez; os
  eventos do mesmo instante processados; a repetição é ociosa; a cobrança tem
  o instante 25.207 s.
- A vila avança até o instante da urgência e processa a sua entrada de agenda
  uma vez, com o saldo esperado, sem pausar pelo encontro local.
- Versão desconhecida, elenco divergente, evento conflitante e evento passado
  são erros tipados; o estado de entrada permanece intacto.

## Referências

- [Contrato observável da vila](<../village.md>), §3.4 e §6.
- [Fundação da vila](<../../engineering/village-foundation.md>),
  [visitas, presença e encontros](<../../engineering/village-visits.md>),
  [arquivo da vila](<../../engineering/village-archive.md>),
  [agenda lógica](<../../engineering/village-schedule.md>),
  [transações da vila](<../../engineering/village-transactions.md>) e
  [avanço da vila](<../../engineering/village-advance.md>).
- [Encontros locais](<../../engineering/village-encounters.md>) e caso
  reproduzível em [eval/village/encounters](<../../../eval/village/encounters/README.md>).
- [Pesquisa R04 e R07](<../../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../../planning/research-findings.md>).

## Reversão

Reverter o PR remove `encounter*.ts`, suas exportações, o caso em `eval/`, os
testes e a documentação. Nenhum formato persistido foi gravado em campanhas;
se uma versão futura gravar continuações, a reversão mantém o leitor da versão
e a última revisão íntegra, sem migração destrutiva.
