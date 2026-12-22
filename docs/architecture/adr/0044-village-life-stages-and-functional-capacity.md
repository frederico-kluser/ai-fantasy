# ADR 0044 — Representar estágios de vida, capacidade funcional e datas aproximadas

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>), TEM-01, LAR-01, VID-01, R09,
  [contrato da vila](<../village.md>) §3.2, §3.4, §5 e §7,
  [estágios de vida](<../../engineering/village-life-stages.md>)

## Contexto

O contrato da vila já fixa tempo civil, identidades estáveis, arquivo, fundação e
locais funcionais. A idade não pode continuar sendo apenas uma faixa de
apresentação: precisa ser causa de capacidades, dependência de cuidados e
eventos ao longo de décadas, com o valor usado na decisão guardado no estado.
Ao mesmo tempo, uma campanha histórica tem só a faixa estética de idade; ela não
pode virar datas individuais retroativas. Fundadores podem ter um instante de
nascimento exato, um intervalo explícito ou nenhuma data, e o estado precisa
preservar essa incerteza de origem.

As transições de etapa e de capacidade também precisam ser reproduzíveis e
ocorrer uma única vez, inclusive quando um aniversário cai durante um encontro
ou quando a campanha é salva e reaberta. O modelo deve separar capacidade
funcional do corpo de parâmetros clínicos, diagnóstico e simulação de órgãos,
que pertencem a outras tarefas. [R09](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>)
pede instante de nascimento, incerteza de fundadores, calendário, capacidades e
transições funcionais no estado causal, intervalo e imputação registrados uma
vez quando só a faixa é conhecida, e a descrição visual fora do hash causal.

## Decisão

1. **Estado de vida versionado e puro.** `VillageLifeState` tem
   `formatVersion` 1, `profile` 1, o calendário versionado de TEM-01, `since` e
   `instant` fechados e um registro por identidade de LAR-01, em ordem de id.
   A fundação declara a semente (A1); o motor deriva a posição inicial e aplica
   as transições (A3). Não há relógio, sorteio, rede, arquivo ou modelo no
   caminho, e a apresentação não entra no documento.
2. **Nascimento com origem explícita.** `EXACT` guarda o instante e exige que
   ele coincida com `bornAt` de TEM-01. `APPROXIMATE` guarda um intervalo
   inclusivo declarado e uma imputação `MIDPOINT` sobre o piso do ponto médio,
   calculada e gravada na criação. `UNKNOWN` não guarda data e exige uma posição
   funcional declarada. Um nascimento exato é recusado quando a identidade não
   tem `bornAt`, e a faixa `AgeBand` legada não é entrada nem é convertida em
   intervalo ou data. A faixa de apresentação e os formatos históricos ficam
   como estão.
3. **Perfil de idade versionado.** O perfil 1 tem 16 passos de idade civil
   completa, com etapa `INFANT`, `CHILD`, `ADOLESCENT`, `ADULT` ou `ELDER`,
   capacidades funcionais em pontos-base e dependência de cuidados derivada de
   `selfCare` e `mobility` e guardada na posição. Os limiares e valores são
   hipóteses de cenário com origem e limites declarados na especificação; não
   são parâmetros clínicos, organograma de órgãos nem calibração histórica.
4. **Posição e transição única.** A posição `{ step, stage, care, capabilities }`
   é o valor usado nas decisões. O passo é a chave estável da transição no
   morador; a lista `transitions` registra cada passo aplicado uma vez. Uma
   transição acontece no primeiro segundo do aniversário observado do ano
   `nascimento + fromAge`, pela regra de TEM-01, inclusive com data suprimida ou
   reforma. `advanceLife` é idempotente, recusa voltar no tempo e aplica apenas
   os passos entre a posição corrente e a idade no instante alvo. A checagem
   recalcula a linha do tempo e recusa transição faltante, repetida ou alterada.
5. **Eventos do calendário de vida.** `lifeCalendarEvents` lista aniversários e
   transições futuras depois do último instante fechado, em ordem canônica de
   instante, morador, tipo e ano ou passo. Um nascimento aproximado marca os
   eventos como `APPROXIMATE`; um fundador sem data não gera eventos. O
   encontro é lateral e não pausa nem duplica o calendário de vida.
6. **Fronteira de validação.** O estado é validado por esquema estrito e por
   checagem semântica antes do uso; versão desconhecida e dados malformados são
   erros tipados, nunca leitura parcial. A persistência, a gravação e a
   combinação com o arquivo e a agenda ficam nas tarefas de arquivo e nas
   consumidoras.
7. **Saúde funcional separada.** O estado contém apenas capacidade funcional e
   dependência de cuidados. Parâmetros clínicos, diagnóstico, medicamentos,
   sintomas e órgãos ficam fora desta decisão; VID-03, VID-05, VID-06 e VID-07
   estenderão o modelo por regras e versões próprias.
8. **Caso reproduzível e API pública.** O caso em `eval/village/life` constrói
   três moradores, compara avanço contínuo e em cortes e confere o hash; a API
   é exportada por `@ai-fantasy/engine`. Os testes cobrem aniversário durante
   encontro, reabertura após mudança de etapa e fundador sem data detalhada.

## Consequências

### Positivas

- A idade vira causa observável: a decisão lê etapa, cuidado e capacidades
  guardados, sem recalcular a partir de ano corrente ou de rótulo.
- Cada transição tem chave estável e ocorre uma vez, mesmo após pausa, reforma
  de calendário ou reabertura.
- A incerteza de nascimento fica explícita e reproduzível; a faixa de
  apresentação legada não contamina o estado causal.
- O calendário de vida reaproveita `birthdayInYear` e `ageInYears` de TEM-01, e
  o estado é validável e determinístico sem IA.

### Negativas / custos

- O estado carrega a tabela civil e uma linha do tempo calculada a cada checagem;
  campanhas longas pagam o custo de recalcular aniversários e transições.
- A tabela de idade é uma hipótese sintética e precisará de perfis e calibração
  posteriores; mudar o perfil não reescreve estados já criados.
- Fundadores sem data ficam sem aniversários e sem transições; informações
  novas sobre o nascimento exigirão regra própria em uma tarefa futura.
- A imputação por ponto médio é uma convenção determinística, não uma medida de
  incerteza; o intervalo e a marca `APPROXIMATE` são o limite declarado.

### Riscos

- Uma regra futura pode voltar a recalcular a etapa pela idade em vez de ler a
  posição guardada, reintroduzindo divergência entre apresentação e estado.
- Um estado persistido com perfil novo pode ser lido com a tabela errada se a
  versão não for validada; o esquema e o campo `profile` são a barreira.
- Tratar capacidade funcional como diagnóstico clínico ou órgão misturaria as
  fronteiras desta decisão; VID-03 deve estender o estado sem reinterpretar a
  tabela de idade como fisiologia.

## Alternativas consideradas

- **Guardar idade ou faixa etária no estado.** Rejeitada: a idade é derivada do
  nascimento e do calendário; uma faixa legada é apresentação e não fornece
  data individual retroativa.
- **Converter a faixa legada em um instante de nascimento estimado.** Rejeitada:
  a faixa não tem limites numéricos no formato histórico e criar um instante
  retroativo seria inventar fato; uma campanha nova declara intervalo ou data.
- **Recalcular etapa, cuidado e capacidades a cada decisão pela idade.** Rejeitada:
  contraria o critério de que o valor usado na decisão está no estado e impede
  que uma regra de saúde ou experiência altere a posição.
- **Usar `Date`, probabilidade em ponto flutuante ou sorteio para a data
  aproximada.** Rejeitada: o motor exige aritmética inteira e reprodução exata;
  a imputação determinística e o registro da incerteza resolvem o caso.
- **Guardar parâmetros clínicos e órgãos junto da capacidade funcional.**
  Rejeitada: mistura níveis de modelo e antecipa VID-03, VID-05 e VID-06, que
  têm regras e hipóteses próprias.

## Critérios de verificação

- O aniversário de 18 anos dentro de um encontro aberto grava a transição uma
  vez; avançar no aniversário e no fim do encontro deixa a mesma posição.
- Reabrir o estado depois da 13.ª idade e avançar até a 18.ª acrescenta somente
  os passos 6 e 7; o estado relido é igual e não há transição repetida.
- Um fundador com intervalo explícito grava o intervalo e uma imputação
  `MIDPOINT`; eventos, idade e transições trazem `APPROXIMATE`. Um fundador sem
  data não ganha idade, aniversário nem transição.
- Quatro cortes e um avanço contínuo até a mesma data produzem as mesmas
  transições e o mesmo hash `7a302b71ce1e82f0` no caso sintético.
- `villageLifeStateSchema`, `parseVillageLifeState` e `checkVillageLifeState`
  recusam versão desconhecida, campo de apresentação, capacidade fora da escala,
  imputação alterada e linha do tempo adulterada sem leitura parcial.
- `npm run lint`, `npm run typecheck`, os testes de `src/village/life.test.ts` e
  o caso `scripts/eval/village-life.test.ts` passam; a API pública está no teste
  do ponto de entrada do motor. O controle de independência de narração do
  [ADR 0033](<0033-village-and-world.md>) continua sem chamadas de modelo.

## Referências

- [Contrato observável da vila](<../village.md>), §3.2, §3.4, §5 e §7.
- [Estágios de vida, idade e capacidade funcional](<../../engineering/village-life-stages.md>).
- [Tempo civil e identidade estável](<../../engineering/village-time.md>).
- [Fundação, moradores e locais](<../../engineering/village-foundation.md>).
- [Pesquisa, R09](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>).
- [Visão da vila](<../../planning/village-vision.md>).
- [Relatório de VID-01](<../../evaluation/2026-12-19-vid-01-life-stages.md>) e
  [caso reproduzível](<../../../eval/village/life/README.md>).
