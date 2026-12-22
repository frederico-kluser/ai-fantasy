# Arquivo canônico, notícias privadas e projeções da vila

> **ARQ-01 · 2026-12-19.** Fixa o formato canônico do arquivo da vila, as
> cópias privadas de notícia, os diagnósticos técnicos separados e o esquema
> versionado de projeções. O contrato observável está em
> [contrato da vila](<../architecture/village.md>) §3.5, §5, §6 e §8; a decisão
> estrutural está no
> [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>). O
> módulo fica em `packages/engine/src/village/archive*.ts` e é exportado por
> `@ai-fantasy/engine`. A evidência está na
> [verificação do arquivo](<../evaluation/2026-12-19-arq-01-village-archive.md>).

## 1. Escopo e autoridade

O arquivo guarda o que aconteceu e o que cada pessoa recebeu sobre isso. Um
**fato** é uma ocorrência consolidada com autoria, participantes, causas e
campos tipados. Cada campo registra origem, sujeito, causa, direitos de leitura
e instante de visibilidade. Uma **notícia privada** é uma cópia de ocorrência,
percepção, recebimento, versão alegada e linhagem; nunca se confunde com o fato
que a originou. Os **diagnósticos técnicos** ficam numa coleção à parte e não
viram fato nem entram em projeção.

O núcleo só calcula com inteiros e vocabulário fechado. Ele não lê arquivos,
relógio, rede ou modelo, não cria regras econômicas e não apresenta relatos. A
persistência segmentada, os pontos de restauração, a gravação no servidor e o
aproveitamento econômico dos fatos pertencem a ARQ-02, ARQ-03 e às tarefas
consumidoras. A leitura de arquivos continua no servidor; este módulo trabalha
com valores já validados.

**Sinal de bloqueio.** Referência a um fato que ainda não foi consolidado,
cópia com campo alheio aos direitos do destinatário ou vazamento por id,
contagem ou metadado. **Retomada.** Recusar o registro inteiro, reduzir a
projeção ao corte e repetir o caso espelhado com a evidência anexada.

## 2. Formato canônico do arquivo

`villageArchiveSchema` valida a forma e `parseVillageArchive` aplica ainda
`checkVillageArchive`; qualquer falha é um `ArchiveError` em valor. O documento
tem `formatVersion: ARCHIVE_FORMAT_VERSION` (1), `facts`, `news`,
`diagnostics`, `nextFact` e `nextNews`. Os contadores são densos: `nextFact`
igual ao número de fatos e `nextNews` ao número de notícias. Uma versão
desconhecida devolve `UNSUPPORTED_ARCHIVE_VERSION`; forma inválida devolve
`INVALID_ARCHIVE`.

Um fato (`ArchiveFact`) tem:

| Campo | Regra |
| --- | --- |
| `id` | `VillageFactId` sequencial a partir de 0, nunca reciclado. |
| `kind` | Vocabulário fechado: `OCCURRENCE`, `SALE`, `PAYMENT`, `DELIVERY`, `BIRTH`, `DEATH`, `SPEECH`, `OBSERVATION`. |
| `occurredAt` | Instante do acontecimento; inteiro seguro. |
| `consolidatedAt` | Instante de aceitação no arquivo, igual ou posterior ao fato; metadado técnico, fora do corte de leitura. |
| `author` | Morador ou autoridade (`FOUNDATION`, `FIXED_ENTRY`, `ENGINE`, `RECONSTRUCTION`). |
| `participants` | Moradores únicos em ordem crescente; podem ser vazios. |
| `causes` | Fatos já consolidados, únicos, em ordem crescente e com ocorrência não posterior; cada id é estritamente menor. |
| `generation` | Zero sem causas; um mais a maior geração das causas. É o vínculo entre gerações. |
| `fields` | Campos não vazios, únicos e ordenados pelo catálogo de atributos. |

Cada campo (`ArchiveField`) tem `attribute` (`AMOUNT`, `COUNT`, `FLAG`, `TERM`,
`VALUE`, `DEATH_NOTICE`), `value` inteiro seguro, `origin` (`DIRECT_HISTORY`, `RECONSTRUCTED`,
`PRESENTATION_HYPOTHESIS`), `subject` (morador, domicílio, lugar, fato ou
`SELF`), `cause` opcional já consolidado, `readers` únicos e ordenados
(`RESIDENT` ou `ARCHIVIST`) e `visibleAt` igual ou posterior à ocorrência. O
valor é interpretado pela regra que escreveu o fato; o arquivo não inventa
semântica para ele. Direitos vazios são permitidos e significam campo invisível
em qualquer projeção. O `ARCHIVIST` não é superusuário: só lê quando está na
lista.

As referências são fechadas por construção: causas, sujeitos de evento e causas
de campo só apontam para fatos com id menor, já presentes e cuja ocorrência não
é posterior. Uma referência futura, inclusive um ciclo forjado num documento
externo, devolve `FUTURE_REFERENCE` com o fato e a referência. Guardar o arquivo
com ids sequenciais e campos ordenados dá o mesmo documento canônico
independentemente da ordem de entrada das listas.

## 3. Notícia privada

Uma notícia (`ArchiveNews`) mantém separados:

| Parte | Conteúdo |
| --- | --- |
| `occurrence` | Fato consolidado de que trata a notícia. |
| `perception` | Observador, perspectiva (`DIRECT`, `SEEN`, `FRAGMENT`, `TOLD`) e instante da percepção, igual ou posterior ao fato. |
| `receipt` | Morador que recebeu esta cópia e instante do recebimento. |
| `allegedVersion` | Versão inteira positiva e origem alegada da cópia. |
| `lineage` | Raiz factual, cópia pai e profundidade. |
| `claims` | Campos que a cópia efetivamente carrega, com a origem de cada um. |

A primeira cópia (`parent: null`, profundidade 0) nasce de um fato: o
observador é o próprio destinatário, a perspectiva não é `TOLD` e os campos são
os que o destinatário pode ler e já estão visíveis no instante do recebimento.
Se nenhum campo sobra, o registro é `PROHIBITED_COPY`. Uma cópia seguinte
herda ocorrência, percepção e raiz, aponta para a cópia pai e recebe a
profundidade seguinte. O recebimento não pode ser anterior ao da cópia pai, nem
os campos podem introduzir atributo que o pai não possuía.

Cada campo de uma cópia precisa existir no fato de ocorrência com a mesma
origem, sujeito, causa e visibilidade; o valor pode diferir, porque a cópia é
uma versão alegada, não uma prova. O destinatário precisa estar nos direitos de
leitura do campo e ambos os instantes de visibilidade precisam ter passado no
recebimento. Assim uma cópia nunca amplia acesso: quando o campo não é
autorizado ou ainda não é visível, ele simplesmente não entra. A linhagem
inteira compartilha a mesma raiz factual; dez ecos continuam apontando para o
mesmo fato sem multiplicar o fato original.

## 4. Projeção autorizada e versionada

`projectVillageArchive(archive, { observer, at })` é uma leitura pura num corte
de memória. O resultado (`ArchiveProjection`) tem `projectionVersion:
ARCHIVE_PROJECTION_VERSION` (1), o observador, o corte, `facts` e `news`. O
esquema `archiveProjectionSchema` descreve esse documento. O pedido inválido
devolve `INVALID_READ`.

O filtro aplica, por campo, o direito de leitura e `visibleAt <= at`; o fato
precisa ter ocorrido até o corte e só entra se tiver ao menos um campo
autorizado. Fatos e notícias usam **aliases locais opacos e contíguos** (1, 2,
3… na ordem canônica), nunca os ids estáveis: lacunas de ids não aparecem.
Toda referência a fato oculto vira `null` (sujeito de evento, causa de campo,
item de causas) ou é omitida, sem contagem do que faltou. O cabeçalho do fato
(tipo, instante, autor, participantes e geração) acompanha a ocorrência quando
ao menos um campo é autorizado.

Desde [DIL-01](<village-exchanges.md>), a visão de `SPEECH` cruza os
direitos com a percepção na emissão. Só uma recepção direta permite
consultar todos os campos autorizados. Um fragmento admite apenas
`COUNT` e `FLAG`, a visão sem escuta admite apenas `COUNT`. A projeção
do fato exige uma observação própria recebida até o corte. Cada notícia,
inclusive uma cópia recebida por relato, conserva o limite da percepção
original. A regra protege também recibos históricos v1 sem recalcular
suas assinaturas. A política compartilha o predicado de
[memória pessoal](<village-episodes.md>).

Para `DEATH_NOTICE`, a inclusão de um morador nos leitores permite receber
uma notícia privada. Só o arquivista pode ver esse campo na projeção de fatos.
O recebimento dá acesso à cópia no próprio instante, sem liberar o fato
original, os dados do espólio ou notícias anteriores de terceiros.
Consulte o [contrato de óbito](<village-mortality.md>).

O observador `ARCHIVIST` recebe fatos cujos campos o listam, mas nenhuma cópia
privada por padrão. Um morador recebe apenas as notícias endereçadas a ele com
recebimento até o corte; os campos delas passam pela mesma conferência de
direito e visibilidade. O alias da cópia pai só aparece se essa cópia também
estiver na projeção do mesmo observador; a raiz e a ocorrência só aparecem se o
fato correspondente estiver visível. A lista de leitores nunca é projetada e
os diagnósticos técnicos ficam fora do resultado.

Esta projeção serve à auditoria. O coordenador entrega ao decisor a
[leitura de memória individual](<village-episodes.md>) de PSI-01, que exige
recibo e filtra metadados, alcance e detalhes esquecidos.

## 5. Diagnósticos técnicos e erros

`recordArchiveDiagnostic` acrescenta um `ArchiveDiagnostic` (`at`, `code`,
`fact`, `news`, `field`) à coleção ordenada por instante, código, fato,
notícia e campo. Os códigos são `INCOMPLETE_OBSERVATION`, `REJECTED_RECORD` e
`VERSION_MISMATCH`; referências a fato ou notícia já consolidados são exigidas.
Diagnóstico não cria fato, não altera projeção e pode ser usado para registrar
uma observação incompleta ou um lote recusado.

Os erros esperados, em valor, são `INVALID_ARCHIVE`,
`UNSUPPORTED_ARCHIVE_VERSION`, `INVALID_FACT`, `INVALID_FIELD`, `INVALID_NEWS`,
`INVALID_READ`, `INVALID_DIAGNOSTIC`, `FUTURE_REFERENCE`,
`DUPLICATE_REFERENCE`, `PROHIBITED_COPY` e `ARCHIVE_EXHAUSTED`. Um erro nunca
publica estado parcial: as funções devolvem o resultado ou o diagnóstico e o
arquivo anterior fica intacto.

## 6. Decisões locais

- O vocabulário de fatos, atributos e origens é fechado para que o estado não
  guarde prosa. Valores são inteiros seguros; a semântica de cada atributo é da
  regra que consome o contrato.
- `consolidatedAt` registra quando o arquivo aceitou o fato, mas o corte de
  memória usa ocorrência, visibilidade e recebimento. Uma reconstrução tardia
  pode projetar o que era visível no corte sem transformar o relógio de
  arquivo em relógio epistêmico.
- A geração é derivada das causas; não há campo livre para editá-la. Um mesmo
  fato pode sustentar vários desfechos e um desfecho pode ter várias causas.
- A projeção filtra o cabeçalho do fato apenas pela existência de ao menos um
  campo autorizado; o sigilo por campo vale para os atributos e suas causas,
  sujeitos e direitos. Referências a fatos ocultos são anuladas e ids estáveis
  não saem no resultado.
- Notícias de primeira mão são sempre do destinatário; uma versão alegada
  pode mudar de origem e de número entre cópias, mas a cópia não cria campos.
  A raiz factual é sempre o fato de ocorrência e a profundidade cresce um por
  cópia.
- Os diagnósticos técnicos ficam fora de `facts`, `news` e de toda projeção.
  A gravação em arquivo, o hash de integridade e o transporte ficam para
  ARQ-02/ARQ-03 e para o servidor.

## 7. Casos de referência, testes e reprodução

Os testes de `packages/engine/src/village/archive.test.ts` cobrem:

- fato sem testemunha: permanece no arquivo, sem notícia, e só o leitor
  autorizado o projeta;
- mesma causa em dois desfechos: os dois fatos citam a raiz e ficam na geração
  1, enquanto a raiz permanece igual;
- referência circular malformada: o documento externo é recusado com
  `FUTURE_REFERENCE` ao apontar para o fato ainda não consolidado;
- causa ainda não consolidada no redutor: `FUTURE_REFERENCE`, sem alterar o
  arquivo;
- dez cópias de uma notícia privada: uma raiz factual, profundidades 0 a 9 e
  consulta da venda antes da entrega da cláusula sem o atributo `TERM` nem na
  venda nem nas cópias;
- cópia que já carregava a cláusula para um destinatário sem o direito: a
  cláusula não é copiada;
- destinatário sem nenhum campo autorizado: `PROHIBITED_COPY`;
- origens direta, reconstituída e hipótese de apresentação preservadas na
  cópia privada e na projeção validada pelo esquema versionado;
- diagnóstico técnico separado, sem entrar em fatos, notícias ou projeção;
- ida e volta do documento canônico e recusa de versão desconhecida e de forma
  inválida.

Cenários extras estão na seção ARQ-01 do [backlog de testes](<test-backlog.md#arq-01--versionar-fatos-evidências-e-registros-privados>).
Comandos usados:

```text
npx vitest run --project engine src/village/archive.test.ts src/index.test.ts
npm run coverage
npm run lint
npm run typecheck
npm run docs:lint
```

## 8. Limites e reversão

**Limites.** O formato não persiste nem lê arquivo; não define regras
econômicas, contratos, dívidas ou sucessão; não calcula reconstruções, massas
ou sorteios; e não tem rota no servidor. As projeções percorrem o arquivo
completo e não substituem o índice incremental de ARQ-02/ARQ-03. O valor de um
campo é um inteiro opaco e sua verdade depende da regra e da evidência que o
produziram. Projeções de moradores diferentes podem divergir sem alterar o
histórico; a igualdade exata de projeção vale para o mesmo observador, corte,
revisão e permissões.

**Reversão.** Retirar os módulos `archive*.ts`, suas exportações e seus testes
não altera sessões, presets, calendários, transações ou campanhas existentes,
porque nenhum arquivo novo foi gravado nesta etapa. Se um formato persistido
passar a existir, a reversão mantém o leitor da versão e a última revisão
íntegra; não há migração destrutiva.

## 9. Referências

- [Contrato da vila](<../architecture/village.md>), §3.5, §5, §6 e §8.
- [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>),
  [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>),
  [ADR 0036](<../architecture/adr/0036-village-schedule.md>),
  [ADR 0037](<../architecture/adr/0037-village-transactions.md>) e
  [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>).
- [TEM-01 a TEM-04](<../architecture/village.md#34-época>), [tempo civil](<village-time.md>),
  [sorteios endereçados](<village-draws.md>), [agenda lógica](<village-schedule.md>) e
  [transações da vila](<village-transactions.md>).
- [Pesquisa, R05, R07 e R14](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Testes e cenários](<test-backlog.md>) e
  [verificação do arquivo](<../evaluation/2026-12-19-arq-01-village-archive.md>).
