# ADR 0098 — Avaliar uma promessa pelo que a testemunha soube

**Estado** · Escolha de implementação para [FAL-03](<../../engineering/society-dag.md#fal-03>), subordinada ao [ADR 0097](<0097-living-society.md>).

## Contexto

O recibo da venda é privado. O pagamento afeta as contas mesmo quando ninguém está ouvindo. A resposta a outro pedido de fiado depende do acesso de cada pessoa à notícia. Usar o saldo em aberto como prova de que houve atraso daria o mesmo resultado antes e depois do vencimento.

## Decisão

A GPU recebe a pergunta pública, a escuta individual, o recibo da venda a crédito e o plano atual da testemunha. Nesta prova, a venda acontece no mesmo turno da pergunta. A escuta direta naquele turno dá acesso aos termos do acordo. A verificação da situação posterior ocorre no balcão.

O dispositivo distingue promessa em curso, pagamento pontual, descumprimento e pagamento tardio. A [tabela da prova](<../../engineering/native-credit.md>) fixa a variação relativa ao traço inicial de confiança e o limiar de recusa. Uma única obrigação fundamenta a resposta. O coordenador preserva os recibos do mesmo ramo e aplica a percepção apenas na ocasião em que a pessoa recebe a notícia.

## Consequências

Repetir a consulta conserva o resultado. A quitação tardia extingue a dívida e mantém a informação de atraso. Quem não teve acesso ao registro conserva a decisão de base. A API não calcula reputação coletiva nem combina várias dívidas. Um aceite de crédito precisa de uma venda própria para ter efeito nas contas.

## Verificação

O [consumidor Rust](<../../../crates/engine/examples/check_credit.rs>) compara continuações do mesmo pedido, confere a memória da testemunha e mantém controles com escuta parcial, ausência e consulta em outro local.
