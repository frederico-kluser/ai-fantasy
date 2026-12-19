# ADR 0039 — Versionar fatos, cópias privadas e projeções da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0037](<0037-village-transactions.md>), TEM-04, ARQ-01, R05, R07 e R14,
  [contrato da vila](<../village.md>) §3.5, §5, §6 e §8,
  [arquivo da vila](<../../engineering/village-archive.md>)

## Contexto

O contrato da vila precisa guardar acontecimentos que continuam verdades
autoritativas por décadas, mesmo quando nenhum morador os presenciou. Também
precisa guardar o que cada pessoa ouviu, quando ouviu, de quem e com qual
versão alegada, sem transformar uma cópia em fato. A projeção de leitura tem de
mostrar só o que o observador pode ler no corte, sem vazar por id, contagem,
causa oculta ou metadado.

TEM-01 fixou tempo e identidade, TEM-02 o sorteio endereçado, TEM-03 a agenda e
TEM-04 o registro causal das transações. Faltava o formato canônico que
recebesse fatos e cópias depois dessas operações e o esquema versionado que
entregasse uma leitura filtrada. A persistência em blocos, os pontos de
restauração e a gravação no servidor pertencem a ARQ-02 e ARQ-03; aqui o
contrato é um valor puro do motor.

## Decisão

1. **Arquivo canônico versionado.** `VillageArchive` tem `formatVersion` 1,
   fatos sequenciais, notícias sequenciais, diagnósticos técnicos separados e
   contadores densos `nextFact`/`nextNews`. O formato usa vocabulário fechado
   para tipo de fato, atributo, origem, autoridade e perspectiva; valores de
   campo são inteiros seguros. `villageArchiveSchema` valida a forma e
   `checkVillageArchive`/`parseVillageArchive` validam as referências, a ordem
   e as regras que só o histórico decide.
2. **Referências fechadas e gerações.** Causas, sujeitos de evento e causas de
   campo citam fatos já consolidados, com id estritamente menor e ocorrência
   não posterior. A referência futura é `FUTURE_REFERENCE`; um documento
   externo com ciclo é recusado do mesmo modo. A geração é derivada: zero sem
   causas e uma unidade acima da maior geração das causas, o que liga
   desfechos e gerações sem campo livre.
3. **Campo com proveniência e direito próprios.** Cada `ArchiveField` registra
   origem (`DIRECT_HISTORY`, `RECONSTRUCTED`, `PRESENTATION_HYPOTHESIS`),
   sujeito, causa, leitores (`RESIDENT` ou `ARCHIVIST`) e instante de
   visibilidade. O `ARCHIVIST` só lê quando está na lista. Nenhum campo tem
   leitura implícita, e o valor não carrega prosa.
4. **Notícia privada separada do fato.** `ArchiveNews` guarda ocorrência,
   percepção, recebimento, versão alegada, linhagem e campos alegados. A
   primeira cópia nasce de um fato e do próprio destinatário; cópias seguintes
   apontam para a cópia pai, herdam ocorrência e percepção, incrementam a
   profundidade e só levam campos que o novo destinatário pode ler naquele
   recebimento. Cópia sem nenhum campo autorizado é `PROHIBITED_COPY`. Uma
   cópia não pode acrescentar atributo que o pai não tinha; o valor alegado
   pode diferir do fato, porque a cópia registra alegação, não verdade.
5. **Projeção versionada e sem vazamento por id.** `projectVillageArchive`
   lê o arquivo num corte com um observador. O resultado tem
   `projectionVersion` 1 e um esquema `archiveProjectionSchema`. Campos fora
   dos direitos ou da visibilidade são omitidos; fatos e notícias recebem
   aliases locais contíguos; referências a fatos ocultos viram `null`; a lista
   de leitores e os diagnósticos técnicos não são projetados. Notícias são
   endereçadas só ao morador destinatário.
6. **Diagnósticos técnicos à parte.** `ArchiveDiagnostic` registra observação
   incompleta, registro recusado ou divergência de versão em coleção ordenada
   própria. Não cria fato, não altera projeção e não participa do histórico
   semântico.
7. **Fronteira de persistência.** O motor devolve valores e diagnósticos; não
   grava arquivo, não lê disco, não calcula integridade de transporte e não
   expõe rota. A gravação pertence ao servidor e às tarefas ARQ-02/ARQ-03.

## Consequências

### Positivas

- Um fato sem testemunha continua no arquivo e só aparece para quem tem
  direito; a ausência de cópia privada não apaga a ocorrência.
- Uma mesma causa pode sustentar dois desfechos e cada desfecho registra a
  própria geração, sem reescrever a raiz.
- Um documento externo com causa futura ou ciclo é recusado antes de qualquer
  uso, e um arquivo válido admite ida e volta pelo esquema.
- Dez cópias privadas continuam apontando para uma única raiz factual; o
  destinatário sem a cláusula não recebe a cláusula nem pela venda nem pela
  cópia de quem a leu depois da entrega.
- A projeção não revela lacunas de id nem referências ocultas; o esquema
  versionado deixa explícito o documento que a leitura pode consumir.
- Diagnósticos técnicos não contaminam fatos, notícias ou projeções.

### Negativas / custos

- O arquivo guarda campos e cópias completos; a compressão e o índice
  incremental ficam para as tarefas de persistência. Uma projeção atual
  percorre o arquivo inteiro.
- O vocabulário fechado exige uma extensão versionada quando uma regra nova
  precisar de outro tipo, atributo ou origem; não há texto livre para codificar
  semântica.
- A projeção do cabeçalho do fato depende de existir ao menos um campo
  autorizado. Isso mantém a leitura simples, mas o autor e os participantes
  ficam visíveis a quem lê qualquer atributo autorizado daquela ocorrência.
- Valores alegados podem diferir do fato e a cópia não os corrige; a
  comparação entre versão e evidência pertence às regras de crença e leitura.

### Riscos

- Um chamador pode gravar fatos com campo `PRESENTATION_HYPOTHESIS` se a regra
  não restringir a origem; o formato mantém a classificação, mas a autoridade
  da regra ainda precisa decidir o que é fato aceito.
- A projeção usa aliases contíguos calculados no momento da leitura; se uma
  leitura futura filtrar os fatos em ordem diferente, os aliases mudam. A
  igualdade exata de projeção exige o mesmo observador, corte, revisão e
  permissões.
- O formato não substitui integridade de bytes, autenticação de observador ou
  a última revisão íntegra de ARQ-02/ARQ-03.

## Alternativas consideradas

- **Guardar só o fato e derivar a cópia na leitura.** Simples, mas apaga a
  diferença entre o que ocorreu e o que cada pessoa recebeu, quando recebeu e
  com qual versão; uma versão falsa ou uma cláusula ainda não entregue não
  teriam lugar próprio.
- **Copiar livremente qualquer campo do fato para a cópia.** Facilitaria a
  difusão, mas permitiria vazamento por um direito de leitura que o destinatário
  não possui. A cópia só leva campos autorizados e visíveis no recebimento.
- **Projetar ids estáveis.** Dispensaria aliases, mas lacunas de id,
  referências a fatos ocultos e contagens implícitas vazariam a existência de
  segredos.
- **Misturar diagnósticos com fatos.** Evitaria uma coleção, mas transformaria
  observação incompleta em história e poderia entrar em projeção por engano.
- **Persistir e servir o arquivo nesta etapa.** Exigiria escolher blocos,
  transação de arquivo e rotas antes de ARQ-02/ARQ-03; o contrato puro entrega
  o documento e a projeção que essas tarefas gravarão e lerão.

## Critérios de verificação

- `packages/engine/src/village/archive.test.ts` cobre fato sem testemunha,
  mesma causa em dois desfechos, referência circular malformada, causa futura
  recusada, dez cópias privadas com consulta da venda antes da cláusula, cópia
  proibida, origens direta/reconstituída/hipótese, diagnóstico separado e ida
  e volta do esquema com versão desconhecida.
- `packages/engine/src/index.test.ts` inclui todos os nomes públicos novos,
  inclusive constantes, funções e esquemas.
- `npm run lint`, `npm run typecheck`, os testes do motor, `npm run docs:lint`
  e a cobertura passam sem rede, chave, modelo ou relógio real.
- A especificação em [arquivo da vila](<../../engineering/village-archive.md>)
  registra as decisões locais, os limites e a
  [evidência](<../../evaluation/2026-12-19-arq-01-village-archive.md>).

## Referências

- [Contrato da vila](<../village.md>), §3.5, §5, §6 e §8.
- [Pesquisa, R05, R07 e R14](<../../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese](<../../planning/research-findings.md>).
- [Transações da vila](<../../engineering/village-transactions.md>), TEM-04.
- [Testes e cenários](<../../engineering/test-backlog.md>).

## Reversão

Retirar os módulos `archive*.ts`, suas exportações e seus testes não altera
sessões, presets, calendários, transações ou campanhas existentes, porque ARQ-01
não gravou arquivo. Se uma versão posterior passar a persistir o arquivo, a
reversão mantém o leitor da versão e a última revisão íntegra, sem migração
destrutiva.
