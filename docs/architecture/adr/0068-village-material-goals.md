# ADR 0068 — Separar carência atual de preferência material duradoura

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [PSI-06](<../../planning/prompts/PSI-06.md>),
  [direção da vila](<0033-village-and-world.md>),
  [moradia](<0048-village-housing-rights.md>),
  [rotina](<0049-village-routines.md>) e
  [valor pessoal](<0065-village-values.md>)

## Contexto

Uma família pode dormir sob um teto alugado e ainda desejar privacidade.
Um morador receia perder o lugar, enquanto outro prefere poder decidir
sobre o uso do espaço. O preço de uma casa e a condição de titular não
bastam para explicar a diferença. Uma compra que parece atraente também
pode estar fora do orçamento daquela pessoa.

## Decisão

Reconstruir em cada fechamento de LAR-06 uma projeção individual de
carências e metas. As experiências de identidade em PSI-05 sustentam
preferências por privacidade, estabilidade, autonomia e prestígio.
A carência atual decorre dos sinais que o morador recebeu. As referências
para comparação social exigem observação ou relato sobre alguém
identificado. O apego acompanha a história da pessoa com o lugar ou
objeto, independentemente do título e da cotação.

Comparar no mesmo horizonte comprar, alugar, dividir, sair, adquirir um
objeto e esperar. Um vínculo de moradia em vigor para o morador cobre o
abrigo da noite uma única vez. A diferença ponderada entre a carência
atual e a que restaria se a meta fosse alcançada explica o ganho
condicional. Cada proposta registra as condições desejadas, a origem,
o custo em moeda e o custo em segundos.

Usar o saldo livre de reservas da conta autorizada, o crédito pessoal
vigente no corte e o tempo contínuo fora dos compromissos conhecidos.
Preservar uma proposta inacessível com o motivo do adiamento e a data
da próxima revisão. A primeira evidência pessoal posterior de satisfação
ou desistência encerra a meta. A mudança de endereço e de titularidade
permanece com as operações de LAR-05. MEN-02 trata do planejamento.

## Consequências

### Positivas

- Pessoas abrigadas podem continuar valorizando uma dimensão já atendida
  ou discordar sobre a melhoria mais importante.
- O leitor consegue distinguir uma rejeição por falta de ganho de uma
  meta desejável ainda fora de alcance.
- O diagnóstico é reconstituível sem ler o saldo ou as escolhas privadas
  de outra pessoa.

### Custos e riscos

- O piloto reabre a projeção pessoal na data de cada recibo e percorre
  os registros de satisfação por proposta. A escala de décadas ainda
  requer medição.
- As preferências e os coeficientes do piloto são hipóteses. O crédito
  disponível na abertura pode expirar e uma ação posterior precisa
  conferir novamente a disponibilidade.
- A avaliação individual não arbitra o uso simultâneo de uma conta
  familiar. O coordenador deve preservar os documentos da mesma revisão.

## Alternativas consideradas

- Dar pontuação extra pela compra premiaria de novo uma noite já
  coberta por aluguel.
- Comparar cada família com a riqueza total do bairro introduziria
  informação sem evidência pessoal.
- Apagar propostas por falta de caixa confundiria uma restrição provisória
  com a decisão duradoura de desistir.

## Critérios de verificação e reversão

O [contrato](<../../engineering/village-material-goals.md>) fixa os
controles. O [ensaio](<../../evaluation/2026-12-22-psi-06-village-material-goals.md>)
compara duas histórias no mesmo abrigo e exige hashes idênticos ao
alterar uma referência oculta. A suíte cobre reservas de caixa, tempo
fragmentado e encerramentos. Em caso de divergência, conservar o pedido,
o arquivo, as entradas de rotina e o primeiro corte divergente. Reverter
a leitura e a exposição interna da validação da rotina em conjunto.
Nenhum formato persistido das dependências precisa de migração.

## Referências

[Escolha e moradia em R06](<../../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>),
[perspectiva em R07](<../../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>)
e [conhecimento privado](<../village.md#53-conhecimento-privado>),
consultados em 2026-12-22.
