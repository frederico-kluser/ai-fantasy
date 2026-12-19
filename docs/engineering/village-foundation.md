# Fundação, moradores, domicílios e locais da vila

> **LAR-01 · 2026-12-19.** Fixa o esquema de fundação da vila e as relações
> iniciais de presença, residência, propriedade e acesso. O contrato observável
> está no [contrato da vila](<../architecture/village.md>) §3.2, §3.4, §5 e §7.1;
> a decisão estrutural está no
> [ADR 0040](<../architecture/adr/0040-village-foundation-and-households.md>). O
> módulo fica em `packages/engine/src/village/foundation*.ts` e é exportado por
> `@ai-fantasy/engine`. A evidência está na
> [verificação da fundação](<../evaluation/2026-12-19-lar-01-village-foundation.md>)
> e o caso reproduzível em [eval/village/foundation](<../../eval/village/foundation/README.md>).

## 1. Escopo e autoridade

O documento de fundação é uma escrita de A1
([village.md §4.1](<../architecture/village.md#41-autoridades-de-escrita>)):
constitui uma campanha uma única vez, com dados tipados e sem prosa. Esta etapa
fixa o recorte de pessoas, domicílios e locais funcionais da fundação: o
calendário e o registro de identidades de TEM-01, os parentes, as casas, a
oficina e a praça, os vínculos iniciais e as ocupações presentes no instante
zero.

Não entram nesta etapa o mercado completo, a sucessão patrimonial, os direitos
completos de uso de LAR-05, estoques, obrigações financeiras, instituições,
sementes, versões de regras e a geração de populações de 100 a 300 habitantes.
Os estoques, as contas e as obrigações financeiras foram entregues em
[livros da vila](<village-ledgers.md>) (LAR-04).
Esses campos pertencem às tarefas consumidoras e entram por versão do esquema.
O local indica presença, acesso e privacidade; rotas físicas e mapa contínuo
ficam fora do contrato. Nenhum modelo, relógio, sorteio, arquivo ou rede
participa da validação.

**Sinal de bloqueio.** Ciclo familiar impossível, referência a habitante, casa
ou local inexistente, ou confusão entre posse e residência. **Retomada.**
Recusar o documento inteiro com o erro tipado que nomeia o vínculo; o estado
anterior não é tocado. Repetir o caso afetado com a evidência anexada.

## 2. Documento canônico e versão

`FOUNDATION_FORMAT_VERSION` é 1. O documento `VillageFoundation` tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | 1. Versão desconhecida devolve `UNSUPPORTED_FOUNDATION_VERSION`. |
| `calendar` | Conjunto de calendário versionado de TEM-01, com época e tabelas. |
| `identities` | Registro imutável de identidades de TEM-01: residentes, domicílios, lugares, fatos de criação, contadores e época. |
| `households` | Um registro por identidade de domicílio: `{ id, home }`, com `home` num lugar de tipo `HOME`. |
| `places` | Um registro por identidade de lugar: tipo, privacidade, capacidade, entrada permitida, ofertas e ocupação. |
| `kinship` | Vínculos de parentesco `PARENT` explícitos, ordenados por genitor e filho. |
| `residences` | Vínculos de residência `{ resident, household }`, ordenados por residente. |
| `ownerships` | Vínculos de propriedade `{ resident, place }`, ordenados por lugar. |

O documento é canônico: os registros de domicílios e lugares seguem os ids
sequenciais das identidades; listas de residentes, genitores, ofertas,
conhecidos e ocupações são ordenadas e sem repetição; as ofertas seguem a
ordem de `PLACE_OFFER_KINDS`. A época do calendário e a do registro de
identidades precisam coincidir. Nomes, pronomes, descrições e rótulos são
apresentação e não entram no documento; um campo desconhecido é recusado pelo
esquema estrito.

`villageFoundationSchema` valida a forma. `parseVillageFoundation(raw)` sonda a
versão, aplica o esquema estrito e depois `checkVillageFoundation`. Qualquer
falha é um `FoundationError` em valor; não há leitura parcial nem estado
publicado pela metade.

## 3. Presença, residência, propriedade e acesso

As quatro relações são declarações distintas:

| Relação | Onde vive | O que significa |
| --- | --- | --- |
| **Presença** | `places[].occupancy` | Um intervalo `[from, until)` de um residente num lugar. Só há presença no instante 0 quando `from <= 0 < until`. `until` é o fim explícito da ocupação e é exclusivo. Cada residente ocupa no máximo um lugar por vez. |
| **Residência** | `residences` e `households[].home` | O residente mora no domicílio e o endereço é a casa desse domicílio. Um residente sem vínculo de propriedade continua residindo. |
| **Propriedade** | `ownerships` | Um residente é proprietário de um lugar. No caso doméstico desta fundação, cada lugar tem no máximo um proprietário; um residente pode possuir vários lugares. |
| **Acesso** | `places[].allowed` | Lista explícita de residentes autorizados a entrar. Não decorre de presença, residência ou propriedade. Lista vazia significa lugar inacessível. |

Um lugar vazio pode continuar inacessível: casa sem domicílio, sem ocupação e
com `allowed` vazio é válida e ninguém entra por isso. A privacidade
(`PRIVATE`, `PUBLIC` ou `RESTRICTED`) classifica a observação do lugar e não
concede nem nega entrada; a entrada é sempre a lista explícita. Conhecer uma
oferta também não concede entrada.

Um conhecido ausente mantém o id estável no registro e pode ter parentesco,
residência, propriedade, acesso e conhecimento de oferta. A ausência é a
inexistência de ocupação ativa no instante 0; o residente não é removido do
registro nem recriado quando volta.

## 4. Capacidade, ofertas, conhecimento e ocupação

Cada lugar declara:

- **capacidade** (`capacity`), inteiro positivo: o máximo de residentes
  vinculados ao lar e o máximo de ocupantes simultâneos no instante 0. A mesma
  capacidade limita os dois usos nesta fundação;
- **ofertas** (`offers`), cada uma com um `kind` do vocabulário fechado
  `SHELTER`, `MEAL`, `WORK`, `LEISURE`, `MEET`;
- **quem conhece cada oferta** (`knownBy`), lista explícita de residentes
  ordenada e sem repetição. Pode ser vazia; um residente ausente pode conhecer
  uma oferta;
- **ocupação** (`occupancy`), intervalos iniciais `[from, until)` com
  `from <= 0` e `until > 0`, ordenados por residente;
- **entrada permitida** (`allowed`), lista explícita ordenada e sem repetição;
- **tipo** (`HOME`, `WORKSHOP` ou `SQUARE`) e **privacidade**.

A capacidade é verificada de duas formas: a soma de residentes vinculados a um
lar (considerando todos os domicílios que usam a mesma casa) não pode exceder a
capacidade desse lugar; e a ocupação simultânea no instante 0 não pode exceder
a capacidade do lugar. O erro `CAPACITY_EXCEEDED` nomeia o vínculo de
residência ou de ocupação que excedeu, além do lugar, da capacidade e da
contagem.

A fundação declara apenas a ocupação ativa no instante zero. O fim de cada
ocupação é o `until` do intervalo; em `until` a pessoa já não está presente.
Ofertas, conhecimento e ocupação de outros instantes pertencem às regras de
movimento e encontro de LAR-02.

## 5. Verificação de existência e parentesco

Toda referência inicial precisa existir no registro de identidades e o erro
tipado nomeia o vínculo:

| Vínculo | Referências verificadas | Erros |
| --- | --- | --- |
| `PARENT` | genitor e filho residentes | `UNKNOWN_RESIDENT`, `DUPLICATE_BOND`, `FAMILY_CYCLE` |
| `HOUSEHOLD_HOME` | lugar de casa existente e do tipo `HOME` | `UNKNOWN_PLACE`, `INVALID_HOUSEHOLD` |
| `RESIDENCE` | residente e domicílio existentes; casa dentro da capacidade | `UNKNOWN_RESIDENT`, `UNKNOWN_HOUSEHOLD`, `CAPACITY_EXCEEDED`, `RESIDENCE_CONFLICT` |
| `OWNERSHIP` | residente e lugar existentes; um proprietário por lugar | `UNKNOWN_RESIDENT`, `UNKNOWN_PLACE`, `DUPLICATE_OWNER` |
| `ACCESS` | residente existente | `UNKNOWN_RESIDENT` |
| `OFFER_KNOWLEDGE` | residente existente | `UNKNOWN_RESIDENT` |
| `OCCUPANCY` | residente existente, intervalo ativo no instante 0 e presença única | `UNKNOWN_RESIDENT`, `INVALID_OCCUPANCY`, `PRESENCE_CONFLICT`, `CAPACITY_EXCEEDED` |

O grafo de parentesco é um dígrafo orientado do genitor para o filho. Ele não
admite autoparentesco nem ciclo; o erro `FAMILY_CYCLE` nomeia o vínculo que
encerra o ciclo. Laços recíprocos, mãe/pai sem distinção e outros parentescos
ficam para VID-04; aqui `PARENT` é a única relação declarada. Companheiros e
cuidadores podem aparecer como moradores do mesmo domicílio, sem relação
tipada adicional nesta etapa.

## 6. Operações públicas

- `parseVillageFoundation(raw)` e `checkVillageFoundation(foundation)` validam
  dados externos e devolvem o documento ou um `FoundationError`.
- `presentResidentsAt(foundation, place, instant)` devolve os presentes no
  lugar, em ordem de id.
- `presenceOfResident(foundation, resident, instant)` devolve o lugar e o
  intervalo ativo, ou `null` quando a pessoa está ausente.
- `residenceOfResident(foundation, resident)` devolve o lugar de moradia ou
  `null` sem vínculo de residência; `ownedPlacesOfResident` lista os lugares
  possuídos.
- `canEnterPlace(foundation, resident, place)` lê a lista de entrada;
  `knowsPlaceOffer(foundation, resident, place, offer)` lê o conhecimento da
  oferta. Consultas com id desconhecido respondem ausência, sem lançar erro.
- `moveResidence(foundation, { resident, household })` cobre apenas a mudança
  doméstica de endereço: troca o vínculo de residência para outro domicílio,
  mantendo o mesmo id e o registro de identidades, depois de verificar
  existência, vínculo atual e capacidade do destino. O destino no mesmo
  domicílio devolve o documento igual; mudança para casa cheia devolve
  `CAPACITY_EXCEEDED`. Presença, acesso, propriedade e parentesco não são
  alterados por essa operação; as transições completas de moradia pertencem a
  LAR-05 e LAR-02.

## 7. Duas famílias reproduzíveis

O caso [eval/village/foundation](<../../eval/village/foundation/README.md>)
tem oito residentes, dois domicílios (duas famílias), cinco lugares (duas
casas ocupadas, uma casa vazia, a oficina e a praça), seis vínculos de
parentesco, oito vínculos de residência e três de propriedade. O residente 1
reside numa casa que não possui; a casa 2 está vazia e inacessível; os
residentes 3 e 7 são parentes conhecidos ausentes com ids estáveis; a oficina
tem oferta conhecida por quem não pode entrar; a praça é pública; e a mudança
do residente 3 para o domicílio 1 preserva a identidade. O script
`node scripts/eval/village-foundation.ts` imprime a observação reproduzível e
o teste `scripts/eval/village-foundation.test.ts` a confere sem IA, relógio,
rede ou chave.

## 8. Decisões locais, limites e reversão

- **Calendário e identidades.** A fundação usa os tipos e esquemas de TEM-01
  sem os redefinir; instituições, estoques, obrigações, sementes e versões de
  regras entram nas tarefas consumidoras, com nova versão do documento.
- **Capacidade.** A capacidade simultânea do lugar também limita os residentes
  vinculados ao lar nesta fundação. Capacidade de cômodo, camas e direitos de
  uso ficam para LAR-05.
- **Ocupação inicial.** Só o intervalo ativo no instante zero é aceito na
  fundação; o fim é explícito e exclusivo. Reservas e deslocamentos pertencem a
  LAR-02.
- **Propriedade simples.** Um proprietário por lugar; posse, uso, coabitação e
  cláusulas de ocupação pertencem a LAR-05. O proprietário não é
  automaticamente autorizado a entrar nem residente.
- **Acesso explícito.** A praça pública lista explicitamente os residentes do
  exemplo. Privacidade é classificação de observação, não permissão.
- **Presença não exige acesso na fundação.** A lista de entrada autoriza a
  entrada futura por LAR-02; a ocupação inicial registrada pode ser conferida
  sem derivar acesso dela. Os casos do exemplo mantêm presença e entrada
  coerentes.
- **População.** A faixa de 100 a 300 habitantes é regra de fundação de VIL-01
  e não é imposta a este esquema; o caso de duas famílias é sintético.
- **Sem persistência.** Não há arquivo, rota, servidor ou hash novo nesta
  etapa; `parseVillageFoundation` é a porta para dados externos. A gravação
  pertence a ARQ-02 e ARQ-03.
- **Sem IA.** Nenhuma porta de modelo participa da validação, da consulta ou da
  mudança de residência.
- **Limites.** Não há mercado, preços, crédito, herança, sucessão, direitos
  completos, idade, saúde, rotas ou mapa contínuo. O caso doméstico cobre só o
  necessário aos critérios de LAR-01.
- **Reversão.** Reverter o PR remove o esquema, as consultas, o caso em `eval/`
  e a documentação, sem migrar campanhas ou sessões existentes. Fundações
  gravadas em versões futuras devem ser lidas pela sua versão; versão
  desconhecida é recusa tipada, nunca leitura permissiva.
