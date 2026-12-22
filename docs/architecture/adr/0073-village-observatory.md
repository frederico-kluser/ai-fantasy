# ADR 0073 — Mostrar apenas a data confirmada da campanha local

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** OBSERV-01, [VIL-01](<0070-village-population.md>),
  [armazenamento local](<../../engineering/village-storage.md>) e
  [ramos](<../../engineering/village-branches.md>)

## Contexto

A interface pode perder uma resposta, sair da aba no meio de uma gravação ou disputar
a mesma campanha com outra janela. Mostrar uma data calculada antes da publicação
prometeria um estado que poderia desaparecer na recuperação.

## Decisão

Usar a aba Vila com um worker próprio. A cena e a vila têm vidas independentes.
Na revisão inicial, executar a fundação e o calendário de vida do grupo fixo.
Separar esse executor do protocolo para receber o avanço integrado de VIL-04.

Uma ordem do navegador prepara até 90 dias. O worker sela um bloco de história e aguarda
o recibo da publicação no servidor local. A interface só publica a revisão correspondente
ao pedido pendente. O próximo lote exige a revisão esperada e depende da continuação
explícita pelo cliente. Uma pausa ou um cancelamento durante a gravação respeita o lote
em curso e impede a continuação. Congelar o painel é uma ação de leitura separada.

A recuperação lê a ponta do ramo original de ARQ-04, valida a cadeia e o bloco e
reproduz a abertura e o calendário até o corte. O último atalho do navegador é opcional.
A autoridade é o arquivo local de ARQ-03. O histórico da conversa permanece separado.

## Consequências

É possível retomar um alvo incompleto ou escolher um novo destino. Uma resposta perdida
pode exigir reabrir pelo código da vila. Trocar o executor exige distinguir o formato de
reprodução do calendário das versões com mais tipos de eventos. O observador lê contagens
e idades do corte. Nenhuma informação da tela vira conhecimento de personagem.
