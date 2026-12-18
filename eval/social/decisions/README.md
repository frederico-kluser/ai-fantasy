# Piloto de avaliação tipada

O [arquivo piloto](<pilot.json>) conserva os oito exemplos do anexo B do roteiro histórico em `0e047c5`. Consulte o [índice da rodada](<../../../docs/planning/prompts/README.md#simulação-social-assistida>). Os lotes abaixo usam o Gemini Decision 2 com duas repetições por caso. Os textos da versão inicial permanecem no piloto para referência.

| Lote | Histórias sintéticas | Finalidade |
| --- | --- | --- |
| [Desenvolvimento](<development.json>) | 29 | Identificar erros e formular regras por tipo de sinal. |
| [Calibração](<calibration.json>) | 27 | Ajustar faixas e limiares com histórias próprias. |
| [Reserva](<holdout.json>) | 25 | Verificar uma política congelada em MAT-03. |

Os três lotes passam em `decisions validate --strict`. Cada ID identifica uma história e uma família do catálogo social. Os lotes têm histórias distintas e desativam o ajuste automático do Prompt Builder. O rótulo `outro` representa a indeterminação. As perguntas descrevem a evidência afirmativamente para evitar inversão de polaridade.

As referências foram escritas antes de qualquer resposta do modelo e revistas pela rubrica do contrato. A segunda anotação humana independente segue pendente. A escala de tensão tem exemplos esparsos nos níveis intermediários e altos. Os lotes servem a um estudo inicial de erros e estabilidade. A reserva presente é insuficiente para promover dispensa de consulta por família nos limites da seção 7 do ROADMAP.

## Perfil exclusivo de avaliação

| Caminho | Papel na rodada |
| --- | --- |
| [Configuração do servidor](<../../../apps/server/src/config.ts>) | Fixa o ID solicitado e a revisão validada na campanha. |
| [Ponte social](<../../../apps/server/src/social-evaluation.ts>) | Expõe somente o POST de avaliação, em processo separado, com porta de loopback, credencial de execução e o destino fixo da Decisions API v1. |
| [Esquema da ponte](<../../../apps/server/src/social-evaluation-schema.ts>) | Aceita evidência sintética projetada e perguntas tipadas. Confere a revisão resolvida, as chaves, as recusas e a cobrança antes de devolver o formato original. |
| [Testes da ponte](<../../../apps/server/src/social-evaluation.test.ts>) | Usam transporte falso. O CI pode verificar escala, recusa, custo e rejeição de alias sem uma chave real. |
| [Gravações históricas](<../../../packages/ai/test/recordings/>) | Preservam a origem e as respostas do modelo gravado. |
| [Executor da rodada anterior](<../../../scripts/eval/live.ts>) | Compara os papéis do produto e fica fora da coleta social. |

A CLI recebe a URL apontada por `OPENROUTER_DECISIONS_URL` e a credencial efêmera do processo de avaliação. O servidor usa a chave do provedor somente para o destino fixo. Um pedido leva apenas a evidência pública de um observador e as instruções tipadas. A escala do `score` retornado fica em 0 a 8 para que a CLI a interprete no formato original. A validação reaproveita a normalização da biblioteca internamente.

O processo limita o tráfego local a 60 pedidos por minuto antes de verificar a credencial. O plugin `@fastify/rate-limit` tem licença MIT e aplica o limite no próprio Fastify. A ponte reserva uma chamada paga por vez e subtrai o custo informado a cada resposta. A incerteza sobre cobrança suspende a fila para conciliação. O teto do Prompt Builder complementa a reserva por tentativa. DEC-03 acrescenta a operação remota e o registro persistente da coleta.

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

### Coleta remota

O workflow manual [Social simulation](<../../../.github/workflows/social-simulation.yml>) aceita os lotes de decisões, com a edição do Prompt Builder fixada em `d2ed388e9ae9c5eae5742297395851027409b5a0`. O executor oferece o catálogo público de um único modelo na mesma ponte. A CLI recebe uma credencial efêmera e roda validação estrita, prévia com teto e coleta somente se a estimativa couber. Uma função de custo do servidor reserva US$ 0,01 por tentativa, contabiliza o valor informado e suspende a coleta em caso de resposta inválida. O teto inicial é de US$ 0,125 por lote.

Os artefatos guardam a prévia, as respostas tipadas, os custos, o provedor e a revisão retornada por tentativa. O arquivo de reserva fica fechado para o protocolo de MAT-03. O ambiente do workflow fornece a chave ao processo servidor. Uma nova tentativa de uma rodada exige conciliar a cobrança registrada.
