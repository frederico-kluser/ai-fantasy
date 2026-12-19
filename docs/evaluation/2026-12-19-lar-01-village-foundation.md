# Verificação da fundação, dos moradores e dos locais da vila

**2026-12-19 · LAR-01.** Relatório do esquema de fundação da vila, das relações
de presença, residência, propriedade e acesso, das capacidades e ofertas dos
locais e do caso reproduzível de duas famílias. A especificação é
[fundação da vila](<../engineering/village-foundation.md>); o ADR,
[0040](<../architecture/adr/0040-village-foundation-and-households.md>). Nenhum
caso depende de rede, chave, relógio real ou modelo.

## Resultado

O [PR #105](<https://github.com/frederico-kluser/ai-fantasy/pull/105>) entrega
`villageFoundationSchema`, `parseVillageFoundation`, `checkVillageFoundation`,
`presentResidentsAt`, `presenceOfResident`, `residenceOfResident`,
`ownedPlacesOfResident`, `canEnterPlace`, `knowsPlaceOffer`, `moveResidence`, o
vocabulário fechado e os tipos da fundação, exportados por
`@ai-fantasy/engine`. O teste do ponto de entrada confere a lista completa da
API pública.

O caso [eval/village/foundation](<../../eval/village/foundation/README.md>)
tem oito residentes, dois domicílios, cinco lugares (duas casas ocupadas, uma
casa vazia, a oficina e a praça), seis parentescos, oito residências e três
vínculos de propriedade. O script `node scripts/eval/village-foundation.ts`
imprime a observação reproduzível; `scripts/eval/village-foundation.test.ts` a
confere.

Os testes novos passam: `foundation.test.ts` tem 24 testes e o cenário em
`scripts/eval/village-foundation.test.ts` tem 4. `npm test` tem 4.045 testes
em 227 arquivos, incluindo os 155 testes de `src/village` com
`src/index.test.ts`. O `npm run coverage` mediu 90,57% de linhas e 79,25% de
ramos; o `coverage:diff` mediu 90,26% das linhas novas (241 de 267; mínimo
60%). `npm run lint`, `npm run typecheck` e `npm run docs:lint` passaram na
mesma árvore. O `oss-gate.sh push --scan-only` passou sem segredos.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Morador sem imóvel próprio | Residente 1 na casa 0, cujo proprietário é o residente 0 | `ownedPlacesOfResident` vazio, `residenceOfResident` na casa 0 e presença ativa no mesmo lugar; a identidade não depende de propriedade. |
| Casa desocupada | Lugar 2, casa de capacidade 2, sem domicílio, ocupação, entrada ou oferta conhecida | `presentResidentsAt` vazio, casa fora da lista de entrada de 0 e 4, oferta de abrigo desconhecida por 0; a casa vazia continua inacessível. |
| Referência a habitante inexistente | Nove variações do caso válido, cada uma citando residente 99, domicílio 99 ou lugar 99 | `parseVillageFoundation` devolve erro tipado que nomeia o vínculo (`PARENT`, `RESIDENCE`, `OWNERSHIP`, `ACCESS`, `OFFER_KNOWLEDGE`, `OCCUPANCY` ou `HOUSEHOLD_HOME`). |

## Invariantes verificadas

- **Identidade no endereço.** `moveResidence` troca o vínculo de residência do
  residente 3 do domicílio 0 para o domicílio 1; o teste e o caso `eval`
  confirmam o mesmo id e o mesmo objeto do registro de identidades. O estado
  anterior permanece intacto quando o destino está cheio (`CAPACITY_EXCEEDED`).
- **Quatro relações separadas.** Presença é ocupação `[from, until)`; residência
  é vínculo a domicílio; propriedade é vínculo residente–lugar; acesso é a
  lista `allowed`. Conhecer `WORK` não autoriza entrada na oficina (residente
  5); um lugar vazio não abre a lista de entrada; uma pessoa sem propriedade
  mantém residência.
- **Conhecidos ausentes.** Os residentes 3 e 7 não têm ocupação ativa no
  instante 0 e continuam no registro de identidades, com parentesco,
  residência, entrada e conhecimento de ofertas. O ids não são reciclados.
- **Capacidade e fim da ocupação.** A capacidade do lugar limita residentes
  vinculados ao lar e ocupação simultânea; `CAPACITY_EXCEEDED` identifica o
  vínculo, o lugar, a capacidade e a contagem. A ocupação do residente 2
  termina em 25.200, instante em que já não está presente; `presentAtZero` e
  `presentAtOccupancyEnd` distinguem os dois lados do intervalo.
- **Parentesco acíclico.** Laço de dois residentes e autoparentesco devolvem
  `FAMILY_CYCLE` nomeando o vínculo que fecha o ciclo; referências
  inexistentes em qualquer vínculo devolvem o erro tipado do vínculo.
- **Validação externa e determinismo.** O esquema estrito recusa versão
  desconhecida, campo de apresentação e documento malformado; o caso canônico
  aceita ida e volta por JSON. Todas as listas têm ordem canônica e não há
  relógio, aleatoriedade, I/O ou modelo no caminho.
- **Presença única.** Um residente presente em dois lugares no instante 0
  devolve `PRESENCE_CONFLICT` nomeando a segunda ocupação.

## Critérios de aceite

- **Uma pessoa mantém sua identidade ao trocar de endereço.** O teste
  `foundation.test.ts` chama `moveResidence` e compara o registro de
  identidades antes e depois, o id e a residência; o cenário `eval` repete a
  mudança do residente 3 com `identityRegistryPreserved: true` e
  `residenceAfter: 1`. Nenhum vínculo de parentesco, acesso ou propriedade é
  alterado.
- **Toda residência e vínculo inicial passa por verificação de existência e
  capacidade.** A tabela de referências ausentes cobre cada tipo de vínculo; o
  teste de capacidade de residências usa uma casa com mais residentes que a
  capacidade; o de ocupação simultânea usa duas ocupações na praça acima da
  capacidade; a mudança para casa cheia é recusada sem alterar o estado. Um
  ciclo familiar impossível devolve `FAMILY_CYCLE` com o vínculo nomeado.

## Limites

O esquema não implementa mercado completo, preços, crédito, partilha de bens,
herança ou sucessão patrimonial, direitos completos de uso de LAR-05, idade,
saúde, rotas físicas ou mapa contínuo. A propriedade é simples, com no máximo
um proprietário por lugar, e a capacidade é usada tanto para residentes do lar
quanto para ocupação simultânea na fundação; capacidade de cômodo e direitos
de uso pertencem a LAR-05. A ocupação é declarada só no instante zero com fim
exclusivo; reservas e deslocamentos pertencem a LAR-02. A faixa de 100 a 300
habitantes e a persistência/leitura de arquivo pertencem a VIL-01, ARQ-02 e
ARQ-03. O caso é sintético e não mede custo de campanhas longas.

Os cenários extras não automatizados estão em `docs/engineering/test-backlog.md`,
seção LAR-01.

## Reprodução

```bash
npx vitest run --project engine src/village/foundation.test.ts
npx vitest run --project engine src/village src/index.test.ts
npx vitest run --project scripts scripts/eval/village-foundation.test.ts
node scripts/eval/village-foundation.ts
npm run lint
npm run typecheck
npm run coverage
npm run coverage:diff
npm run docs:lint
```
