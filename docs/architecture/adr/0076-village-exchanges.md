# ADR 0076 — Registrar o sentido do ato e limitar a leitura à percepção

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [DIL-01](<../../planning/prompts/DIL-01.md>),
  [encontros](<../../engineering/village-encounters.md>),
  [arquivo](<../../engineering/village-archive.md>),
  [R07](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

O motor de conversa sabe que alguém pediu dinheiro. Um empréstimo
exige também saber quanto e por quanto tempo. Uma pessoa que presenciou
a assinatura pode ignorar essas condições. Usar as palavras da narração
para completar o pedido daria ao modelo uma decisão capaz de alterar
o mundo.

A projeção antiga do arquivo podia revelar o índice do ato e o número
de ticks até a quem só o viu ou ouviu um fragmento. As cópias de LAR-03
já registram a percepção na emissão. A memória de PSI-01 reconhece o
limite dessa percepção.

## Decisão

1. Receber o resultado confirmado de `decideEncounter` com um complemento
   v1 de vocabulário fechado. Conferir encontro, fato e compatibilidade
   com o ato. O motor de conversa mantém autoria, alvos, percepção,
   duração e leitura de tom. A conversão não abre sorteios.
2. Dentro do encontro e fato da emissão, identificar intenção, conteúdo,
   omissão e emissão separadamente. Cada recepção aponta para a emissão
   e cada interpretação aponta para sua recepção. Um motivo privado
   traz uma alternativa explícita. O vínculo a projeto ou hipótese exige
   revisão do autor no mesmo instante. Uma intenção desconhecida fica
   vazia.
3. Projetar o conteúdo somente para a parte que o emitiu e para quem
   o ouviu diretamente. Ver o gesto de assinar depende da visão local.
   Um turno de silêncio do jogador e um intervalo sem autor são registros
   separados. Uma cobrança ligada ao silêncio permanece privada.
4. Aplicar o limite de PSI-01 também nas leituras de uma fala em ARQ-01.
   O fato depende da observação própria no corte. Cada relato continua
   limitado pela observação de origem. A leitura de arquivista permanece
   sujeita aos direitos explícitos. Preservar os bytes do arquivo, os
   recibos, os sorteios e o formato da projeção v1. Como a política
   restringe somente a leitura, a emissão de LAR-03 permanece idêntica
   para campanhas novas e antigas.
5. Distinguir pedido, oferta de promessa, aceite, recusa e relato. Uma
   consulta separada confere se há lançamento de empréstimo com a causa,
   partes, quantidade, recurso e vencimento correspondentes. Só LAR-04
   altera as contas. O [contrato](<../../engineering/village-exchanges.md>)
   fixa os limites da comprovação.

## Alternativas

Acrescentar quantia e prazo ao rótulo de toda sessão mudaria os
formatos legados e sua reprodução. Regravar recibos antigos invalidaria
as referências de continuidade. Filtrar apenas o relato final deixaria
disponível o detalhe na projeção do arquivo. Tratar uma oferta como
desembolso permitiria criar crédito só por conversa.

## Consequências

A revisão do coordenador precisa preservar o complemento junto da
decisão original. A ficha do destinatário deriva desses dados e pode
ser refeita sem modelo. Uma campanha que só guardou o formato anterior
permanece legível e não recebe condições inventadas. A proteção vale
para novas consultas, inclusive sobre arquivos antigos. Cópias de
projeções anteriores à correção precisam ser descartadas do cache de
leitura antes de atender o morador.

O perfil cobre um ato por chamada. Composição de contratos, consequências
de uma promessa ao longo de anos, credibilidade e renegociação permanecem
nos módulos próprios. O código aceita os rótulos existentes sem alterar
as obrigações que o modo de conversa já resolve.

## Verificação e reversão

Repita o [caso mínimo](<../../../eval/village/exchanges/README.md>) e
confira a [medição](<../../evaluation/2026-12-22-dil-01-village-exchanges.md>).
Se houver exposição indevida, suspenda a leitura afetada e conserve a
revisão intacta para reproduzir a divergência. Uma reversão por PR pode
desligar a conversão sem retirar a proteção de leitura aplicada a
arquivos antigos.
