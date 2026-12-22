# VIL-01 — Fundação da população

A [decisão 0070](<../architecture/adr/0070-village-population.md>) aplica o
[contrato da vila](<../architecture/village.md#71-parâmetros-da-fundação>).
Os [manifestos](<../../eval/village/population/README.md>) descrevem entradas sintéticas.
Os números servem para testar a integração. A plausibilidade histórica requer outra avaliação.

## Lista anterior aos testes

1. Abrir a fundação de 100 por semente. Conferir referências, saldos, casas, papéis, idade no
   nascimento, capacidade, direitos e conhecimento. Reabrir um JSON. Recusar adulteração de um
   vínculo, recibo ou estoque, mesmo que todos os IDs ainda existam.
2. Conferir 200 e 300. Preservar homônimos com IDs e recibos distintos. Verificar atendimento
   de reuniões na praça, oficina e casa grande pelo contrato de visitas. Garantir a consulta privada
   sem efeito na agenda.
3. Recusar parâmetros malformados, faixa de fundação, parentesco inviável, falta de moradores
   adultos, casa pequena, oficina sem vagas e recurso inválido, com o motivo identificado.
4. Repetir a fundação e variar apenas a semente. Manter ramos e descendentes no mesmo bloco.
   Calcular exposição até o segundo, pico simultâneo, visitantes, trânsito, retorno e o saldo
   305 com seis nascimentos, duas mortes e uma entrada. Recusar fluxo duplicado ou impossível.
5. Gerar um descendente pelo contrato de VID-05. Conferir o ordinal, o direito de ocupação
   e o bloco no corte posterior. Recusar mistura do piloto e da reserva no mesmo bloco.
6. Verificar os manifestos de ponta a ponta com a mesma implementação pública e consumidores
   existentes. Publicar a [medição](<../evaluation/2026-12-22-vil-01-village-population.md>).

## Interface

As funções públicas saem de `@ai-fantasy/engine`. O perfil 1 usa a época do dia 1 do mês 1
do ano 1 e anos de 365 dias de TEM-01. O relógio inicial é zero.

- `populationPreset(population, key)` entrega um pedido completo. Quem prepara o cenário pode
  substituir qualquer quota antes da validação. A população pedida permanece no documento
  mesmo quando está fora da faixa válida.
- `generateVillagePopulation(raw)` valida o pedido e monta uma revisão inicial ou devolve
  `PopulationError`. Cada erro tem um código e, quando aplicável, campo, fato ou residente.
- `parseVillagePopulation(raw)` valida a abertura persistida. Regenera pela entrada, compara
  toda a serialização canônica, inclusive versões, IDs, direitos, saldos e recibos, e devolve
  a cópia regenerada. Um hash informado por quem gravou o arquivo é insuficiente.
- `populationView(world, resident)` lê uma cópia da ficha própria e as ofertas conhecidas
  com fonte, fidelidade e instante. A vista exclui os integrantes das listas de acesso,
  parentesco, outras contas, chave e diagnósticos. A [lista de nomes](<../../eval/village/population/names.json>)
  faz parte da apresentação. O motor só registra `nameId`. Dois homônimos mantêm agendas,
  contas privadas e cópias distintas.
- `measureVillagePopulation(world, raw)` lê um prefixo completo de recibos normalizados.
  O contrato detalhado está em [censo](#censo).

A revisão `VillagePopulation` contém `formatVersion`, `profile`, `engineVersion`,
`presetsVersion`, `request`, `block`, `foundation`, `life`, `family`, `housing`, `ledger`,
`visits`, `archive`, `people`, `square`, `workshops` e `draws`. Os registros de visitas
e o arquivo de notícias abrem vazios. A ocupação inicial cobre o intervalo
`[0, 1)` da própria fundação. A partir de 1 as estadias vêm da agenda.
A abertura é compatível com `createVillageBirths` de VID-05.

## Quotas e composição

O pedido v1 é estrito. A chave `key` de TEM-02 tem palavras `low` e `high` sem sinal de
32 bits. As quantidades são inteiras e os extremos das faixas são inclusivos.

| Campo | Regra do perfil 1 | Preset |
| --- | --- | --- |
| `population` | 100 a 300 apenas na fundação | valor do pedido |
| `households`, `homeCapacity` | 1 a 300. Cada lar tem pelo menos um adulto e deve comportar os moradores atribuídos | um lar por quatro, arredondando para cima, com seis lugares |
| `children`, `parentsPerChild` | 0 a um menor por lar. Cada menor exige um ou dois pais adultos no mesmo lar | um menor a cada quatro, arredondando para baixo, com dois pais |
| `childAge`, `adultAge` | `min` e `max` dentro das respectivas faixas do perfil. A idade máxima adulta deve admitir 18 anos completos no nascimento do menor mais velho | 1 a 17 e 18 a 64 anos |
| `workers`, `workshops`, `placesPerWorkshop` | 1 a 300. Pelo menos um adulto por oficina. Uma oficina por trabalhador. O total deve caber nos postos | metade da população arredondada para baixo, uma oficina por 25 trabalhadores arredondando para cima e 32 lugares |
| `nameCount` | 1 a 16 entradas da lista sintética | 16 |
| `resources` | 1 a 1.000.000 por quantia, exceto a variação de dinheiro, que pode ser zero e deve ser menor que a quantia por lar | tabela de recursos abaixo |

Os três manifestos têm três adultos e um menor por lar. Essa uniformidade facilita comparar
as contagens. Ela exclui moradores idosos, bebês na abertura e lares com vários menores.
Um pedido diferente admite lares sem filhos, um pai por menor e lotações desiguais.
Nascimentos posteriores seguem as regras de VID-05. Categorias de ocupação inicial
`CHILD`, `HOUSEHOLD` e `WORKER` distinguem menores, adultos em casa e adultos alocados.
O último grupo recebe a referência da oficina. A alocação abre a oportunidade de trabalho.
Os minutos efetivos e os pagamentos dependem dos módulos de rotina e economia.

## Distribuição e índices

No domínio `DIRECT_CHOICE`, o propósito 70 no instante zero usa posição zero e cinco
causas. A primeira escolhe a rotação dos lares e a segunda escolhe a dos postos, ambas
com entidade zero. A terceira sorteia a diferença simétrica de dinheiro por par de lares,
indexada pelo ID par. A quarta escolhe dias completos de idade e a quinta seleciona o
nome, ambas indexadas pelo residente. Os recibos ficam em `draws`. A variação familiar
mantém os recibos próprios no estado de VID-04.

Primeiro atribuir um adulto a cada lar e os vínculos pedidos aos lares com menores.
Distribuir os demais adultos em ordem circular pulando casas cheias. Gerar os dias do menor
antes dos pais para condicionar o mínimo adulto a 18 anos completos no nascimento.
O primeiro adulto de cada casa é o titular. O primeiro adulto com vínculo parental recebe
também um fato próprio de cuidado. A presença de um pai por si só não cria atendimento.
O primeiro trabalhador de cada oficina é o titular. A praça pública tem capacidade para
todos os fundadores. As ofertas de lar são conhecidas pelos moradores. A oferta de trabalho
é conhecida pelos trabalhadores da oficina. Todos conhecem os encontros e o lazer da praça.

Para `N` pessoas, `H` lares, `C` menores e `W` oficinas, as faixas abaixo começam em zero.
Os limites à direita são exclusivos.

| Domínio | Alocação e próximo índice |
| --- | --- |
| Pessoas | Adultos em `[0, N−C)`, menores em `[N−C, N)`. Próximo `N`. Cada menor tem ordinal 1 no seu lar |
| Lares | `[0, H)`. Próximo `H` |
| Locais | Casas em `[0, H)`, oficinas em `[H, H+W)`, praça em `H+W`. Próximo `P = H+W+1` |
| Fatos | Criação dos lares, locais, pessoas e papéis de cuidado, nessa ordem. Próximo `H+P+N+C`, exposto em `foundation.identities.nextFact` |
| Contas | Lares em `[0, H)`. Conta privada em `H+resident`. Próxima `H+N` |
| Direitos | Títulos das casas e oficinas seguidos das ocupações. Próximo `H+W+N` em `housing.nextRight` |
| Lançamentos | Um lançamento de origem por saldo positivo. Próximo `3H+2W` em `ledger.nextEntry`. Obrigação e reserva seguintes em zero |

| Recurso | ID | Quantia inicial do preset |
| --- | --- | --- |
| Moeda | 0 | `cashPerHome` de 80 por lar com `cashSpread` de 10. Um par recebe diferenças opostas. O último lar avulso mantém a base. `cashPerWorkshop` de 900 na conta do titular de cada oficina |
| Grão | 1 | `grainPerWorkshop` de 300 por titular de oficina |
| Farinha e farelo | 2 e 3 | zero |
| Alimento | 4 | `foodPerPerson` de 30, agregado na conta do lar |
| Água | 5 | `waterPerPerson` de 45, agregado na conta do lar |

O custo de cada casa, `costPerHome` de 600 no preset, integra a abertura de LAR-05.
O valor é uma referência de moradia. O livro abre sem dívida, reserva, turno ou salário.

## Censo

O prefixo traz `formatVersion: 1`, `until` e `events`. Cada registro contém `fact`, `at`,
`resident` e `kind`. O ID de fato referencia o recibo causal do módulo de origem.
O censo valida unicidade e sequência de estados e mede o efeito de registros já emitidos.
A produção de provas de nascimento, morte e viagem cabe a cada autoridade. Os eventos do
controle 305 são entradas contábeis dirigidas. O ensaio com VID-05 usa um recibo efetivo.

- `BIRTH` exige ID inédito. `DEATH` encerra definitivamente um residente presente ou em trânsito.
- `ENTRY` estabelece residência de uma pessoa externa. `EXIT` encerra a residência e permite
  uma entrada posterior. O mesmo ID acompanha a pessoa.
- `TRAVEL` e `RETURN` mudam entre presença e trânsito. `VISIT` e `END_VISIT` abrem e
  encerram uma visita de quem vem de fora. Visitantes ficam em conjunto próprio.

A leitura ordena por instante e ID de fato. Mudanças simultâneas só entram no pico depois
de fechar o grupo. O estado final inclui fatos em `until`. A exposição mede `[0, until)`.
Para residentes, presentes, viajantes e visitantes, a saída registra contagem final, pico,
pessoa-segundos, dias completos e segundos restantes. Uma soma fora do intervalo inteiro
seguro é recusada. O saldo de residentes acompanha nascimentos, óbitos, entradas e saídas
sem reaplicar a faixa de fundação.

O bloco é o hash canônico da entrada com as versões de origem. Cada censo e ramo remetem
à abertura original. Mudar a chave dos sorteios posteriores preserva o bloco. Gerar outra
abertura com outra chave cria um novo bloco. O verificador de partições no
[ensaio](<../../scripts/eval/village-population.ts>) recusa piloto, ajuste e reserva misturados
no mesmo bloco. A unidade estatística é a fundação inteira.
