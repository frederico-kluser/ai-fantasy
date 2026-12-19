# ADR 0036 — Ordenar eventos da vila por chave estável e invalidar revisões superadas

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>), TEM-03, D-36 a D-43,
  [contrato da vila](<../village.md>) §3.4 e §8,
  [agenda lógica](<../../engineering/village-schedule.md>)

## Contexto

A vila tem histórias simultâneas na mesma campanha. Um vencimento, uma transferência, um
reagendamento, um cancelamento e um evento instantâneo disparado por regra podem cair no mesmo
segundo, e um deles pode gerar outro sem avançar o relógio. A ordem de leitura, a ordem de
trabalhadores e a ordem de inserção não podem decidir o resultado. O contrato já fixa a chave
`(tempo, onda, fase, id causal, revisão)`, a visão congelada por fase e a onda seguinte para um
efeito instantâneo. Faltava um valor de agenda puro, um protocolo de invalidação de revisões e
um teto de cascata que devolvesse diagnóstico sem publicar estado parcial.

## Decisão

1. **Chave total e agenda canônica.** Cada entrada tem `eventId` de `VillageFactId`, revisão,
   segundo, onda causal, fase e causa imediata. A ordem é a chave `(instant, wave, phase, eventId,
   revision)`; a agenda guarda as entradas pendentes ordenadas e o marcador da última revisão
   cancelada de cada evento, ordenado por id. A identidade do evento vem de TEM-01; a agenda não
   cria outro espaço de ids. A agenda não depende da ordem de inserção.
2. **Revisão e invalidação imediatas.** Um agendamento novo nasce na revisão 1 e na onda 0. O
   reagendamento exige a revisão esperada, incrementa sem passar do máximo de u32, remove a
   entrada antiga e conserva a causa; no mesmo instante mantém a onda, num instante novo começa
   na onda 0. O cancelamento exige a revisão esperada, remove a entrada e grava o marcador;
   repetir a mesma revisão é inócuo e uma revisão vencida não altera a agenda. Evento cancelado
   não é reaberto: exige um fato novo.
3. **Cascata transacional e ondulada.** `runInstant` trabalha sobre uma cópia privada, percorre
   64 ondas e sete fases, retira juntas as entradas de cada par `(instante, onda, fase)` e aplica
   as ações das regras em ordem determinística. Filho instantâneo entra na onda seguinte; filho
   futuro entra na onda 0; filho no passado é erro. As ações de uma fase ficam visíveis na fase
   ou onda seguinte. O sucesso devolve a agenda e as entradas consumidas; qualquer falha devolve
   o diagnóstico e a agenda original, sem estado parcial.
4. **Limites e diagnóstico de ciclo.** Os padrões são 64 ondas (0 a 63), 65.536 eventos
   processados ou propostos por instante e 256 filhos por evento, ajustáveis por perfil para
   teste. Ultrapassar a onda é `CASCADE_LIMIT`, com a cadeia de causas e a revisão anterior do
   alvo; o evento não é adiado para o segundo seguinte. O teto de eventos conta o orçamento do
   instante; o de filhos é conferido antes de expandir as ações.
5. **Estrutura de comparação.** A agenda publicada é uma lista canônica ordenada, com invalidação
   imediata. Um script determinístico compara a busca linear, o heap binário mínimo com remoção
   preguiçosa, a ordenação única e a grade por instante sobre cargas esparsas, simultâneas,
   densas, canceladas e um lote conhecido; todas as estratégias produzem a mesma ordem. O heap
   reduz comparações nas cargas dinâmicas; adotá-lo como índice de estado exige uma forma
   canônica independente da inserção e entra na medição de VIL-03, não nesta etapa.
6. **Escopo.** O motor calcula com inteiros e não lê arquivos. Persistência, gravação no
   servidor, disputa por direitos (TEM-04), avanço até uma data (TEM-05) e mecânicas econômicas
   ficam fora.

## Consequências

### Positivas

- A mesma agenda e a mesma sequência de eventos valem para qualquer ordem de inserção ou de
  leitura, e a última revisão viva é sempre a única processada.
- Um ciclo instantâneo termina em erro reproduzível com origem e revisão anterior, em vez de
  consumir o segundo seguinte ou publicar metade do lote.
- O cancelamento repetido e o comando vencido são seguros por valor, sem mutar a agenda recebida.
- O diagnóstico de cascata permite localizar o primeiro evento problemático e repetir o caso com
  a lista linear e a ordem invertida.

### Negativas / custos

- A lista canônica ordenada copia a coleção a cada inserção; o heap comparado é mais econômico em
  carga dinâmica, mas sua forma depende da inserção e precisa de índice canônico antes de virar
  estado persistido.
- O teto de filhos por evento e o de eventos por instante são parâmetros de teste; um perfil
  futuro que os mude precisa de medição própria.
- A agenda não guarda o histórico de processados; a idempotência de comandos e os recibos
  completos pertencem ao registro de fatos e às tarefas de arquivo.
- O servidor ainda não persiste a agenda: retomar uma campanha longa depende de ARQ-02 e ARQ-03.

### Riscos

- Um comando externo que reuse o id de um evento já processado não é distinguido pela fila; a
  autoridade de identidade de TEM-01 e o diário de entradas devem impedir a reutilização.
- Uma regra pode devolver ações contra entradas retiradas do mesmo par da fase; a semântica
  declarada as trata como já consumidas e o conflito aparece como erro tipado.

## Alternativas consideradas

- **Heap como estado lógico.** Menos comparações em carga dinâmica, mas o arranjo do vetor do
  heap depende da inserção; duas execuções com a mesma agenda lógica teriam estados diferentes
  antes de uma canonicalização. A comparação fica como evidência e a decisão de índice fica para
  VIL-03.
- **Remoção preguiçosa com reconstrução.** Mantém entradas obsoletas e exige contagem de
  fantasmas e reconstrução em fronteiras fechadas; foi medida como heap com fantasmas, mas a
  agenda canônica atual remove a revisão superada no ato, o que simplifica o estado.
- **Cancelar sem revisão esperada.** Um comando antigo poderia cancelar a revisão nova; por isso
  o protocolo exige a revisão e transforma o comando vencido em `STALE` inócuo.
- **Adiar o ciclo para o segundo seguinte.** Alteraria a regra e esconderia o erro; o teto de
  ondas devolve `CASCADE_LIMIT` com a cadeia e não move o evento.

## Critérios de verificação

- Testes do motor cobrem vencimento simultâneo a transferência, comparador empatado, cancelamento
  repetido, reagendamento que invalida a revisão anterior, evento que se reagenda sem avançar,
  filho em fase anterior, segundo 86.399 com inserção invertida e evento do segundo 86.400
  pendente, cancelamento vencido da revisão anterior, ciclo instantâneo com cadeia e revisão
  anterior, e os limites de eventos, filhos e ondas.
- A comparação em `scripts/eval/village-schedule.ts` devolve paridade verdadeira nas quatro
  cargas dinâmicas e no lote conhecido; o teste de referência repete a mesma saída.
- `compareScheduleEntries` ordena por segundo, onda, fase, id e revisão; duas agendas com a mesma
  entrada em ordens de inserção diferentes são iguais.
- Nenhum teste usa rede, chave, relógio ou modelo; o núcleo não tem `Date`, `Math.random`, I/O
  nem número quebrado.

## Reversão

Retirar `schedule.ts`, `schedule-run.ts`, suas exportações, o script de comparação e os testes
correspondentes não altera sessões, campanhas ou formatos existentes, porque nenhuma agenda da
vila foi persistida nesta etapa. Se uma versão futura já tiver agendas gravadas, a reversão
mantém o leitor do formato e a última revisão íntegra; não há migração destrutiva.
