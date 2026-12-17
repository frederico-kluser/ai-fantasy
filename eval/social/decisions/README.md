# Piloto de avaliação tipada

O [arquivo piloto](<pilot.json>) reúne as perguntas completas e os oito exemplos sintéticos do anexo B do [ROADMAP](<../../../ROADMAP.md>). A configuração tem um único modelo, `google/gemini-decision-2`, e duas repetições planejadas por caso. O piloto aguarda a montagem do perfil remoto de DEC-01 e a revisão independente de DEC-02.

## Entrada e rótulos

| Questão | Tipo | Referência proposta |
| --- | --- | --- |
| `atitude` | `choice` | Apoio, mediação, limite, hostilidade ou indeterminada. A interpretação usa as pistas de quem observou. |
| `limite_explicito` | `noul` | Presença de uma recusa expressa de contato ou de um pedido de afastamento. |
| `tensao_observavel` | `score` | Nove níveis de tensão expressa na fala, tom ou gesto, com índices de 0 a 8. |

O campo `state` contém a perspectiva de quem observou. `expected` serve de referência ao avaliador e fica fora da requisição ao modelo. Os rótulos aqui são propostas de revisão. Duas leituras independentes precisam preceder uma coleta que use esses casos como gabarito. Discordâncias ficam registradas por pergunta.

- **p01 e p02** diferenciam ajuda e mediação pelo conteúdo do gesto.
- **p03 e p06** mostram um pedido de distância com tensões diferentes.
- **p04 e p07** exercitam pistas incompletas.
- **p05 e p08** contrastam hostilidade explícita e tentativa de organizar a escuta em uma discussão.

O piloto verifica o contrato e a leitura de casos simples. A estimativa de qualidade e custo depende de histórias independentes e reserva congelada. Para preservar a rastreabilidade, grave o caso que chegou ao modelo, a revisão efetiva, a resposta validada e a cobrança por tentativa. [Contrato da simulação](<../../../docs/engineering/social-simulation.md>)

## Operação futura

Siga a sequência do anexo B no executor remoto quando houver a ponte para a Decisions API v1. A configuração depende de um teto externo reservado no orçamento global. A saída esperada é um relatório de desenvolvimento com resposta por pergunta, recusas, mudanças entre repetições e custo informado ou desconhecido. O replay simbólico permanece verificável pelas próprias regras do motor.
