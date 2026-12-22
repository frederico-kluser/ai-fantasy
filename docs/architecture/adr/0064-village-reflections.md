# ADR 0064 — Reservar tempo para a reflexão privada

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [PSI-08](<../../planning/prompts/PSI-08.md>),
  [sorteios](<0035-village-addressed-draws.md>),
  [alegações](<0052-village-private-claims.md>),
  [atividades](<0053-village-needs.md>) e
  [emoções](<0057-village-emotions.md>)

## Contexto

Uma pessoa pode voltar a pensar numa dívida enquanto trabalha. A mesma
hipótese pode ter vindo sempre da mesma fonte. Transformar cada retorno
num novo relato daria ao boato apoio fictício. Cobrar o minuto no instante
do impulso poderia ocupar parte de um turno já comprometido ou de um
deslocamento. Repetir o sorteio a cada leitura favoreceria execuções com
mais cortes.

## Decisão

Cada pessoa guarda um relógio privado com saldo de exposição por
proposição conhecida. Um sorteio endereçado fornece o limiar de cada
episódio. Saliência, pendência, pressão e repetições determinam a taxa.
O perfil e o recibo acompanham a continuação. A escolha deliberada permite
antecipar o pedido e continua sujeita à mesma agenda.

O motor aguarda uma janela inteira em `WAIT` e reserva 60 segundos
exclusivos. O registro identifica o impulso, a atividade naquele instante,
a origem escolhida ou espontânea e o minuto efetivamente ocupado.
Uma pausa mínima de 600 segundos após cada término atravessa a meia-noite.
Cada morador pode concluir até duas reflexões por dia civil. A pendência
conserva a próxima oportunidade quando a cota se esgota.

O acesso passa pela leitura individual de PSI-02. A lembrança usa o voto
e o conjunto de fontes percebidas no início do minuto. Uma correção no
meio desse intervalo pode alterar a próxima consulta. Somente o término
grava o evento na lista de conclusões. O motor preserva o arquivo e o
registro de alegações. Os resultados permanecem privados. Planejamento,
decisão de falar e efeitos sociais exigem operações próprias.

## Consequências

### Positivas

- O mesmo saldo sobrevive a cortes de duração arbitrária e à retomada
  dentro do minuto. O custo avança junto com o corpo.
- Um eco de fonte reconhecida preserva o freio de repetição. Contabilizar
  os retornos por proposição permite identificar quem atingiu a cota.

### Custos e riscos

- A leitura da continuação percorre os eventos e confere os recibos.
  A lista cresce com o número de retornos. A medição longa terá de
  incluir esse custo.
- Uma agenda cheia pode adiar uma questão por vários dias. A concentração
  de retornos perto da meia-noite e o teto diário censuram a frequência
  observada. Os valores iniciais são hipóteses de simulação.
- A consistência entre o arquivo e as demais projeções da campanha cabe
  ao coordenador da revisão. O hash local auxilia a comparação de estados.

## Alternativas consideradas

- O sorteio independente por consulta faria a trajetória depender da
  quantidade de leituras.
- Uma cota por tema permitiria a muitos temas consumirem o mesmo minuto.
- Um relato por lembrança alteraria o peso de evidência sem contato com
  uma fonte.

## Critérios de verificação

O [contrato](<../../engineering/village-reflections.md>) exige igualdade
em cortes intermediários, conservação do salário, dos relatos e das fontes,
e recusa de intervalos ou recibos impossíveis. O
[ensaio](<../../evaluation/2026-12-22-psi-08-village-reflections.md>)
compara dez retornos ao mesmo boato. Para reverter, preservar a entrada,
os recibos e o primeiro corte divergente. Retomar a revisão anterior à
abertura da agenda privada e remover em conjunto as duas operações de
PSI-08.

## Referências

[Conhecimento privado](<../village.md#53-conhecimento-privado>) e
[proposta R07](<../../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>),
consultados em 2026-12-22.
