# Avanço da vila até um instante

> **TEM-05 · 2026-12-19.** Fixa a API pura de avanço da vila até uma data, os contadores
> passivos com resto de divisão e o primeiro limiar pertinente. O contrato observável está no
> [contrato da vila](<../architecture/village.md>) §3.4, §4.2 e §8; a decisão estrutural está
> no [ADR 0038](<../architecture/adr/0038-village-advance.md>). O módulo fica em
> `packages/engine/src/village/advance*.ts` e é exportado por `@ai-fantasy/engine`. A
> comparação de um mês com a referência de passos curtos está em
> [`scripts/eval/village-advance.ts`](<../../scripts/eval/village-advance.ts>) e a evidência
> em [verificação do avanço](<../evaluation/2026-12-19-tem-05-village-advance.md>).

## 1. Escopo e autoridade

O avanço executa um estado fechado da vila até um instante alvo sem varrer segundos vazios.
Ele integra a agenda lógica de TEM-03, as decisões tipadas de uma regra pura, o redutor de
transações de TEM-04 e os contadores passivos que evoluem por taxa constante. O estado final
sai fechado no alvo, com histórico causal, agenda pendente e a próxima chave de despertar.

Ficam fora desta etapa a apresentação do navegador, as mecânicas econômicas que produzem
choques, contratos, direitos e obrigações, a persistência e a gravação no servidor (ARQ-01,
ARQ-02), a medição de um ano e o orçamento de operações de VIL-03. O núcleo calcula só com
inteiros seguros validados e não lê relógio, rede, arquivo nem modelo. O avanço não publica
estado parcial: uma falha de agenda, de transação ou de contador devolve o diagnóstico e o
chamador conserva o estado anterior.

**Sinal de bloqueio.** Um salto atravessar um limiar relevante ou uma mudança local. **Retomada.**
Agendar a primeira mudança anterior ao limite, comparar os rastros do salto e da referência de
passos curtos e repetir o caso afetado com a evidência.

## 2. Estado, fundação e pausa

`VillageAdvanceState` é o estado fechado de uma campanha no avanço:

| Campo | Conteúdo |
| --- | --- |
| `instant` | Último instante fechado; o próximo avanço parte dele, inclusive na comparação de intervalos `(a, b]`. |
| `transaction` | Estado fechado de TEM-04, com `transaction.instant === instant`, saldos, reservas, recibos, efeitos, sorteios e contadores de efeitos. |
| `agenda` | Agenda lógica de TEM-03; só entram entradas pendentes com instante maior que `instant`. |
| `counters` | Contadores passivos ordenados por id, com limiares ordenados por nível e direção, sem repetição. |
| `paused` | Pausa publicada pelo operador entre instantes fechados; não altera o relógio nem os restantes campos. |

`createVillageAdvanceState` valida `instant` (u32), a igualdade com `transaction.instant`, a
pausa booleana, a ausência de entrada de agenda com `instant <= estado.instant` e cada
contador. Ela devolve `INVALID_INSTANT`, `INVALID_STATE` (campo indicado) ou `INVALID_COUNTER`
(contador e campo indicados); a criação não copia nem reescreve a transação ou a agenda.

`setOperatorPause(state, paused)` publica só o booleano da pausa. `advanceVillage` recusa
alvo inválido (`INVALID_INSTANT`) e alvo anterior ao instante fechado (`PAST_INSTANT`); com
`paused` verdadeiro, devolve `PAUSED` com o estado intacto, sem consumir evento, limiar ou
resto. A pausa é sempre publicada entre instantes fechados: não existe pausa dentro de um
lote ou de uma cascata. Retomar é publicar `paused: false` no mesmo estado fechado e continuar.

## 3. Contadores passivos

Um contador guarda o nível inteiro `x` e o resto `a` da divisão pela unidade de tempo `d`:
`z = d × x + a`, com `0 ≤ a < d`. A taxa inteira `r` é aplicada por unidade `d` de segundos.
O avanço por `Δt` segundos faz:

```text
z' = min(d × max, max(d × min, z + r × Δt))
x' = piso(z' / d)
a' = z' − d × x'
```

A divisão é arredondada para baixo também com nível negativo; o resto fica sempre em
`0 ≤ a' < d`. Limitar `z` no piso e no teto zera o resto quando o contador satura. Todos os
produtos e somas intermediários são conferidos contra o inteiro seguro; um estouro devolve
`COUNTER_OVERFLOW` com contador, instante e campo, sem publicar estado.

`remainder` não é descartado a cada passo: somar os incrementos em `z` antes de dividir
preserva a composição dos intervalos enquanto a taxa é constante. O exemplo de R04 é o teste
de referência: `x = 7498`, `a = 0`, `d = 3`, `r = 2`; o nível alcança 7500 em 3 s, enquanto
três passos de 1 s descartando o resto permaneceriam em 7498. A prova de composição é
`z(Δ1 + Δ2) = z(Δ1) + r × Δ2` sem teto nem limiar no meio; por isso o avanço só salta
intervalos sem evento, sem limiar e com taxa fixa.

Um limiar é um par `(nível, direção)`. `RISE` dispara quando o contador vem de baixo
(`z < d × h`) e termina em `z ≥ d × h`; `FALL` dispara quando vem de cima
(`z > d × (h + 1) − 1`) e termina em `z ≤ d × (h + 1) − 1`. O lado do nível antes e depois do
trecho é o único latch: um cruzamento é consumido uma vez e volta a armar quando o nível
retorna ao outro lado, sem campo extra no estado. Taxa zero não alcança limiar novo. O primeiro
instante de cruzamento é `⌈(d × h − z) / r⌉` para `RISE` com `r > 0`, e
`⌈(z − (d × (h + 1) − 1)) / (−r)⌉` para `FALL` com `r < 0`; um limiar fora do sentido da taxa,
já ultrapassado ou fora do intervalo `[min, max]` não desperta. Cruzamentos que caem no mesmo
instante são todos informados nesse despertar.

Uma regra pode substituir contadores (`VillageDecision.counters`): o contador de mesmo id é
trocado (ou criado) depois do evento do instante, preservando a ordenação por id. Uma troca
direta de nível por regra não dispara limiar por si só; o limiar só dispara na integração
seguinte, pelo lado em que o contador estiver. `createPassiveCounter` valida e ordena um
contador antes de ele entrar no estado.

## 4. Avanço, decisões e instantes

`advanceVillage(state, target, rule, options?)` recebe o estado fechado, o instante alvo, uma
regra pura `(entry, view) => VillageDecision` e opcionais limites de agenda. O intervalo é
`(a, b]`: o estado inicial já está fechado em `a`, eventos e limiares exatamente em `b` são
fechados no avanço e nenhum evento com instante maior que `b` é consumido. `target` precisa
ser inteiro seguro de 0 a `TRANSACTION_INT_MAX` e não pode preceder `state.instant`.

O próximo despertar é o menor entre a primeira entrada pendente da agenda e o primeiro limiar
pertinente dos contadores; `nextWake` informa o instante, a entrada (quando há evento) e os
ids dos contadores que cruzam limiar nesse mesmo instante. O laço:

1. integra os contadores até o despertar, sem atravessar limiar;
2. se há entradas da agenda no instante, chama `runInstant` com uma regra embrulhada que
   recebe a visão fechada do instante (transação antes do redutor e contadores já integrados),
   coleta as decisões na ordem de processamento e devolve as ações de agenda;
3. aplica as substituições de contador das decisões e valida o resultado;
4. chama `runTransaction` uma vez no instante fechado com os choques, contratos e intenções
   acumulados das decisões, mais uma transação vazia quando o despertar é só de limiar ou o
   alvo é projetado sem evento — a transação também fecha intervalos e libera reservas devidas;
5. registra o histórico causal do instante e continua até o alvo, um limiar anterior ao alvo,
   uma pausa ou a ausência de próximo despertar.

As decisões de eventos do mesmo instante leem a mesma visão congelada e não veem os efeitos da
transação desse instante; para reagir a um efeito, a regra agenda o próximo evento no instante
seguinte ou em outra onda. Essa é a ligação local de TEM-05 com a agenda e o redutor: a
agenda resolve ondas e fases pela chave de TEM-03, o redutor resolve as fases internas de
TEM-04 e o avanço fecha o instante depois de completar o lote. O perfil pode baixar os três
limites de `runInstant` por `options.scheduleLimits`.

### 4.1 Resultados

| Resultado | Quando | Estado devolvido |
| --- | --- | --- |
| `REACHED` | O alvo foi fechado; pode haver evento ou limiar futuro pendente. | Fechado no alvo; agenda futura intacta. |
| `IDLE` | Não há entrada nem limiar futuro; o tempo é projetado até o alvo. | Fechado no alvo, sem evento consumido. |
| `THRESHOLD` | Um limiar pertinente cruzou antes do alvo; o instante do limiar foi fechado. | Fechado no limiar, com os cruzamentos; o chamador decide e continua do mesmo estado. |
| `PAUSED` | A pausa do operador está publicada. | O estado pausado é devolvido sem mover nada. |

Falha é valor separado: `Result` com `SCHEDULE_ERROR` (erro de TEM-03), `TRANSACTION_ERROR`
(erro de TEM-04), `COUNTER_OVERFLOW`, `INVALID_STATE`, `INVALID_COUNTER` ou
`INVALID_INSTANT`, cada um com o menor diagnóstico reproduzível (instante, contador, campo,
erro aninhado). Um erro em qualquer etapa — ação de agenda inválida, soma sem
saldo, contador inválido — não consome evento, efeito, recibo, sorteio ou resto; o estado de
entrada permanece inteiro. Um `SCHEDULE_ERROR` dentro de uma onda ou cascata já reverte o
instante inteiro em TEM-03; aqui a falha de transação também reverte o lote inteiro.

**Pausa, término, vazio e falha são distintos.** `PAUSED` só sai da pausa publicada;
`REACHED` só quando o alvo foi fechado; `IDLE` só quando não há nenhum próximo despertar;
erro nunca vira `IDLE` nem `REACHED`. `THRESHOLD` é o despertar de limiar que o chamador
precisa tratar antes de seguir.

## 5. Histórico causal, próxima chave e equivalência

Cada instante fechado com algo causal gera um `VillageAdvanceRecord`:

| Campo | Conteúdo |
| --- | --- |
| `instant` | Instante fechado. |
| `processed` | Entradas de agenda consumidas, na ordem de processamento de TEM-03. |
| `issued`, `replayed` | Recibos emitidos e reapresentados pela transação do instante. |
| `effects` | Efeitos causais novos de TEM-04, na ordem de criação. |
| `draws` | Sorteios emitidos no instante, na ordem canônica. |
| `crossings` | Cruzamentos de limiar observados no instante, por id de contador e nível. |

Registros sem evento consumido, sem cruzamento e sem saída causal de transação não entram no
histórico. O histórico é concatenado na ordem dos instantes; executar o alvo de uma vez ou em
partes produz o mesmo histórico concatenado, porque cada instante é fechado uma única vez e a
transação vazia de uma fronteira de partição não cria recibo, efeito, sorteio nem registro.
O estado final contém o mesmo `transaction` (saldos, reservas, recibos, efeitos e livro de
sorteios com o próximo endereço), a mesma `agenda` (próxima chave de evento), os mesmos
contadores com `level` e `remainder`, a mesma pausa e o mesmo `nextWake`.

A comparação de referência em `scripts/eval/village-advance.ts` executa um mês sintético de
30 dias com refeições, salários, cobranças, um contador com limiar e outro sem limiar. As
execuções contínua, em quatro cortes por dia, nos cortes 7/43.200/86.399/86.400 e em passos
de 1 s produzem o mesmo estado, histórico, hash canônico, restos e próxima chave. A
referência de passos curtos implementa a integração segundo a segundo e a detecção de limiar
pelo lado do nível, sem usar o laço de saltos.

## 6. Passos locais e referência de passos curtos

O avanço só salta trechos em que a taxa é constante, não há evento de agenda e nenhum limiar
pertinente cruza. Qualquer regra cujo arredondamento a cada passo altere o desfecho precisa
manter o passo local como entrada de agenda (ou troca de taxa) no instante em que ele muda;
o avanço não atravessa essa entrada e chama a regra nela. Foi o que fixou o teste em que um
alarme no segundo 2 muda a taxa do contador de 1 para 0: o salto para o segundo 10 não pode
cruzar o alarme e o nível termina em 2, não em 10. Para taxa constante, o acumulador `z`
carrega o resto e a composição é exata; descartar o resto a cada passo local seria uma regra
diferente e está fora do contrato.

A referência de passos curtos é independente do laço de saltos, usa o mesmo contrato público
de agenda e transação apenas nos segundos devidos e compara estado, histórico, restos, agenda
e próxima chave. Ela também confirma que o salto não pulou um limiar nem um evento local.

## 7. Casos de referência, testes e reprodução

Os testes de `packages/engine/src/village/advance.test.ts` cobrem:

- um dia com eventos, contador passivo e evento futuro em quatro avanços iguais a um único avanço;
- um ano vazio, com `IDLE`, projeção do contador e resto preservado;
- três eventos simultâneos interrompidos por uma decisão que deixaria saldo negativo, sem
  estado parcial e com os eventos ainda pendentes; a mesma entrada válida consome cada evento
  uma vez;
- cortes em 7, 43.200, 86.399 e 86.400 segundos, cada um com a cobrança no limite consumida e
  a transferência futura ainda pendente, processada só no segundo seguinte;
- pausa do operador separada de `REACHED`, `IDLE` e falha, com retomada igual à execução direta;
- limiar de subida e de descida, primeiro limiar pertinente antes do alvo, resto de divisão
  preservado e composição de 1 s × 3 igual ao salto de 3 s;
- troca local de taxa antes do limiar, sem atravessar o passo local;
- alvo anterior ao instante fechado devolvendo `PAST_INSTANT`.

Cenários extras ficam na seção TEM-05 do [backlog de testes](<test-backlog.md#tem-05--avançar-até-um-instante-sem-varrer-segundos-vazios>).
Comandos usados:

```text
npx vitest run --project engine src/village/advance.test.ts
npx vitest run --project scripts scripts/eval/village-advance.test.ts
node scripts/eval/village-advance.ts
npm run coverage
npm run lint
npm run typecheck
npm run docs:lint
```

## 8. Decisões locais, limites e reversão

- **Decisões locais.** Depois de completar a agenda do instante, o avanço chama o redutor uma
  vez com todas as entradas tipadas das decisões; uma decisão não lê efeitos de outra no mesmo
  instante. Despertar só de limiar fecha o instante e chama a transação vazia, que também
  libera reservas devidas. Limiar é detectado pelo lado do nível, sem latch extra. Troca de
  nível por regra não dispara limiar por si só. A pausa do operador é um booleano do estado
  fechado. Histórico só registra instantes com causa observável.
- **Limites.** O avanço é puro: não persiste, não grava no servidor, não define as mecânicas
  econômicas nem o formato durável (ARQ-01/ARQ-02). Instantes e ids seguem o perfil u32 de
  TEM-02/TEM-04; produtos de contador fora do inteiro seguro são erro. Não há orçamento de
  operações por avanço nesta etapa; a contagem por instante e por lote de VIL-03 decidirá o
  perfil e o limite técnico de BASE-03. A comparação de um mês usa dados sintéticos, não mede
  tempo de parede, memória nem campanhas reais, e o hash canônico é o de replay, não
  criptográfico.
- **Reversão.** Retirar `advance*.ts`, suas exportações, os testes, o script de comparação e
  a documentação não altera sessões, presets, calendários ou campanhas existentes, porque
  nenhum estado de avanço foi persistido nesta etapa. Se uma versão futura já tiver estados
  gravados, a reversão mantém o leitor do formato e a última revisão íntegra; não há migração
  destrutiva.

## 9. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4, §4.2 e §8.
- [ADR 0038](<../architecture/adr/0038-village-advance.md>),
  [ADR 0037](<../architecture/adr/0037-village-transactions.md>),
  [ADR 0036](<../architecture/adr/0036-village-schedule.md>),
  [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>) e
  [ADR 0034](<../architecture/adr/0034-village-civil-time-and-identities.md>).
- [Agenda lógica](<village-schedule.md>), [transações da vila](<village-transactions.md>),
  [sorteios endereçados](<village-draws.md>) e [tempo civil](<village-time.md>).
- [Protocolo de medição da vila](<village-performance.md>) (BASE-03), R04 e R09 de
  [AI-Fantasy-Pesquisa](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Testes e cenários](<test-backlog.md>) e
  [verificação do avanço](<../evaluation/2026-12-19-tem-05-village-advance.md>).
