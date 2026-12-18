# Política candidata de classificação social

| Campo | Valor da versão 1 |
| --- | --- |
| Camada | Avaliação remota e análise de respostas gravadas |
| Lotes de ajuste | Desenvolvimento e calibração |
| Reserva | Usada uma vez em MAT-03 e arquivada como evidência histórica |
| Evidência literal | Enunciado direto e inteiro de limite físico, com gramática restrita |
| Evidência por faixas | Classe de pista observável, família de cenário e concordância no desenvolvimento |
| Suporte mínimo exploratório | 20 histórias na faixa |
| Nota mínima exploratória | 9.000 pontos-base |
| Famílias promovidas | Nenhuma |

A regra literal avalia somente a pergunta sobre limite explícito. Reconhece formas
completas de pedido de afastamento ou interrupção de contato. Em estados com escuta
parcial, a rota devolve indeterminação. Para atitude, uma única família de pistas
pode indicar apoio, mediação, limite, hostilidade ou outro. Termos de classes
diferentes no mesmo trecho deixam a pista sem classe única.

A tabela estima a precisão da pista com `piso(10000 × (acertos + 1) / (observações + 2))`.
Com 18 acertos em 20, retorna 8.636 pontos-base. Uma repetição do mesmo caso conta
apenas na comparação do modelo. As frequências contam histórias. A falta de
distribuição do modelo aparece como dado ausente.

A tabela permanece condicionada a revisão independente e à validação com a reserva.
Os limiares de 20 histórias e 9.000 pontos-base servem à exploração da tabela.
O [gate de promoção da rodada](<../engineering/social-simulation.md#critérios-históricos-de-dispensa>)
exige 100 histórias por família, além dos limites de qualidade comparada.

## Rotas e custos

- **Regra literal** — responde à pergunta explícita quando a fala é reconhecida.
- **Tabela** — candidata a responder atitude com uma pista calibrada, suporte e
  aprovação daquela família.
- **Consulta** — caso classificável que ainda depende do Decision 2, com autorização
  e saldo.
- **Abstenção** — pista insuficiente ou coleta indisponível.

Uma resposta literal deixa as perguntas de atitude e tensão em aberto. Quando o
pedido reúne as três, retirar uma pergunta economizaria apenas seu custo marginal.
Contabilize uma consulta dispensada somente quando todas as perguntas daquela
requisição estiverem resolvidas. O custo de perder uma fronteira física declarada
é maior que o de conservar uma consulta de avaliação. Uma regra estreita permite
medir os dois erros sem aplicar a classificação ao estado.

A política continua candidata, com zero famílias promovidas. Consulte a
[avaliação da reserva](<2026-12-17-held-out-routing.md>) e o
[parecer de uso e reversão](<2026-12-17-social-decision-policy.md>).
Para reverter a análise, use a referência gravada em DEC-03. O motor
segue seu fluxo determinístico.
