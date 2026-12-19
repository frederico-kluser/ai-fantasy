# ADR 0040 — Fundar moradores, domicílios e locais funcionais da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0037](<0037-village-transactions.md>),
  [ADR 0038](<0038-village-advance.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>), TEM-05, LAR-01, R01,
  R10, [contrato da vila](<../village.md>) §3.2, §3.4, §5 e §7.1,
  [fundação da vila](<../../engineering/village-foundation.md>)

## Contexto

O contrato da vila já fixa tempo civil, identidades estáveis, sorteios, agenda,
transações, avanço e arquivo. Para começar a simular a vida de duas famílias,
falta o documento que constitui uma campanha: quem são os moradores, onde
moram, o que possuem, quem pode entrar em cada lugar e o que cada lugar oferece.
Essas relações costumam ser confundidas num único campo de "casa", o que apaga
quem reside sem possuir, quem possui sem residir e quem pode entrar sem estar
presente.

Também é preciso representar pessoas conhecidas que não estão presentes sem
perdê-las nem recriá-las, e um lugar vazio que continua fechado. A primeira
entrega de produto não pede mercado completo, sucessão patrimonial, direitos
completos de moradia nem rotas físicas; pede uma fundação pequena, auditável e
validada antes de qualquer efeito.

## Decisão

1. **Documento canônico versionado.** `VillageFoundation` tem
   `formatVersion` 1, calendário e registro de identidades de TEM-01,
   domicílios, locais, parentesco, residências e propriedade. O documento só
   guarda ids, inteiros, instantes e vocabulário fechado; nomes e descrições
   ficam fora do estado. `villageFoundationSchema` valida a forma estrita e
   `parseVillageFoundation`/`checkVillageFoundation` validam versão,
   referências, ordem canônica, capacidade e ciclos.
2. **Quatro relações separadas.** Presença é um intervalo de ocupação
   `[from, until)` num lugar; residência é um vínculo a um domicílio cujo
   `home` é uma casa; propriedade é um vínculo a um lugar; acesso é a lista
   explícita de residentes autorizados a entrar. Nenhuma dessas relações é
   inferida das outras. Um residente sem propriedade pode residir; um
   proprietário pode não residir nem ter entrada; conhecer uma oferta não
   autoriza entrada; um lugar vazio pode continuar inacessível.
3. **Presença com fim explícito.** A fundação declara só a ocupação ativa no
   instante zero, com `from <= 0 < until`; cada ocupação termina no seu `until`,
   exclusivo. Cada residente está presente em no máximo um lugar por vez. Quem
   não tem ocupação ativa é conhecido ausente e mantém o mesmo id, parentesco,
   residência e demais vínculos.
4. **Capacidade declarada no local.** O lugar declara a capacidade simultânea,
   o tipo, a privacidade, a lista de entrada, as ofertas e quem conhece cada
   oferta. A capacidade limita tanto os residentes vinculados ao lar quanto a
   ocupação simultânea no instante zero; o erro nomeia o vínculo excedente. A
   privacidade classifica a observação e não concede entrada.
5. **Parentesco acíclico e referências existentes.** O parentesco é um grafo
   orientado de genitor para filho, sem autoparentesco nem ciclo; o erro
   `FAMILY_CYCLE` nomeia o vínculo que fecha o ciclo. Todo vínculo inicial
   (parentesco, casa, residência, propriedade, entrada, conhecimento e
   ocupação) verifica a existência dos residentes, domicílios e lugares que
   cita. A falha é um valor tipado que nomeia o vínculo.
6. **Mudança doméstica de endereço.** `moveResidence` troca o vínculo de
   residência de um residente para outro domicílio depois de verificar
   existência, vínculo atual e capacidade do destino. O id e o registro de
   identidades permanecem os mesmos. Presença, acesso e propriedade não mudam
   nessa operação; as transições completas de moradia pertencem a LAR-02 e
   LAR-05.
7. **Caso reproduzível e fronteira.** Duas famílias sintéticas ficam em
   `eval/village/foundation/`, com casa vazia, parentes ausentes, oficina e
   praça. O caso roda sem relógio, rede, chave ou modelo. Não entram nesta
   decisão mercado, crédito, herança, sucessão, direitos completos de uso,
   idade, saúde, rotas ou mapa contínuo.

## Consequências

### Positivas

- A fundação distingue presença, residência, propriedade e acesso em campos
  próprios, com consultas simples e sem deduções silenciosas.
- Uma pessoa mantém o mesmo id quando muda de endereço; ausentes permanecem no
  registro com vínculos recuperáveis.
- Capacidade e existência são conferidas antes de qualquer uso; um ciclo
  familiar ou uma referência inexistente é recusado com o vínculo nomeado.
- Um lugar vazio e fechado é representável sem regra especial, e uma oferta
  desconhecida por todos não vira acesso nem presença.
- O esquema é estrito e versionado, sem prosa no estado, e serve de base para
  LAR-02, LAR-04, LAR-05 e VID-01.

### Negativas / custos

- A capacidade é usada para dois sentidos na fundação (residentes do lar e
  ocupação simultânea); capacidade de cômodos e direitos de uso exigirão regras
  próprias em LAR-05.
- A propriedade é simples, com um proprietário por lugar; coabitação, aluguel,
  cláusulas de uso e sucessão ficam fora desta etapa.
- A ocupação inicial limitada ao instante zero não descreve reservas nem
  deslocamentos futuros; essas transições pertencem a LAR-02.

### Riscos

- Se uma tarefa futura derivar acesso de residência ou propriedade sem regra
  explícita, a distinção deste ADR se perde; a revisão deve conferir as quatro
  relações separadas.
- O esquema pode crescer com campos de outras tarefas; cada extensão precisa
  subir a versão quando mudar a forma persistida e ser validada por esquema.

## Alternativas consideradas

- **Guardar casa, posse e presença num único registro de domicílio.** Rejeitada:
  confunde quem mora, quem possui e quem pode entrar, e não representa ausente
  nem casa vazia fechada sem casos especiais.
- **Derivar acesso de residência ou propriedade.** Rejeitada: impede um
  proprietário sem entrada, um residente ausente e uma oferta conhecida por
  quem não entra.
- **Guardar nomes e descrições na fundação.** Rejeitada: dado narrativo não
  pertence ao estado canônico nem ao hash das regras.
- **Exigir população de 100 a 300 habitantes já neste esquema.** Rejeitada: a
  faixa é regra de geração de VIL-01; LAR-01 precisa de um caso pequeno e
  reproduzível de duas famílias.

## Critérios de verificação

- O caso de duas famílias passa por `parseVillageFoundation` e ida e volta por
  JSON sem perda.
- Um morador sem imóvel próprio tem `ownedPlacesOfResident` vazio e mantém a
  residência e a presença no mesmo domicílio.
- Uma casa vazia devolve presença vazia, nenhuma entrada e nenhum conhecimento
  de oferta.
- Referência a residente, domicílio ou lugar inexistente devolve o erro tipado
  que nomeia o vínculo; um ciclo de parentesco devolve `FAMILY_CYCLE`.
- Capacidade excedida por residências ou por ocupação devolve
  `CAPACITY_EXCEEDED` nomeando o vínculo e o lugar.
- `moveResidence` de um residente para outro domicílio preserva o id e o
  registro de identidades, e recusa destino cheio.
- A ocupação termina no `until` exclusivo; oferta conhecida por quem não pode
  entrar não concede entrada.

## Reversão

Reverter o PR remove o esquema, as consultas, a operação de mudança doméstica,
o caso em `eval/` e a documentação, sem migrar sessões ou campanhas existentes.
Fundações gravadas por tarefas futuras devem ser lidas pela sua versão;
versão desconhecida é recusa tipada, nunca leitura permissiva.
