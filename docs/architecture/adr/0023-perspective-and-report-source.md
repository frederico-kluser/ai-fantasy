# ADR 0023 — Restringir detalhes e fonte por perspectiva

- **Status** — Proposto em MEM-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, S01, S06, PR #70

## Contexto

A referência simbólica identificou 1.083 omissões em 5.498 relatos sobre um fato. Também foi
possível reproduzir uma exposição de ofensores a partir de uma cópia parcial. São dois
efeitos diferentes da consulta ao registro. O primeiro ocorre quando o fato conhecido sai
da seleção de 12. O segundo abre detalhes que o autor jamais teve.

## Decisão

Uma cópia direta ou relatada permite afirmar detalhes, conforme a versão que o personagem
detém. Ver ou escutar em parte permite reconhecer participantes. Um relato ouvido por inteiro
pode preencher essa lacuna de conhecimento e conserva o id técnico do episódio. O destinatário
pode identificar quem lhe contou pelo campo opcional `reportedBy`. Cada cópia ocupa uma vaga
por episódio, inclusive quando o relato circula de volta a uma testemunha.

O evento reserva uma das 12 vagas para a referência discutida quando sua cópia sustenta
detalhes. O motor mantém as cópias particulares e a ordenação do restante da seleção.

## Consequências

- A representação inclui até um id de informante por cópia relatada. Relatos vindos de
  arquivos anteriores sem esse campo têm informante desconhecido.
- A origem técnica permite identificar a circulação do mesmo episódio. O NPC conhece seu
  informante imediato. Reconstrução de cadeias completas exigiria maior retenção.
- A prioridade da referência desloca no máximo uma lembrança do grupo anterior de 12,
  desde que o conjunto de cópias elegíveis seja o mesmo. A remoção de cópias parciais pode
  substituir mais entradas por cópias aptas a sustentar afirmações.
- A mudança de estado e de seleção passa o protocolo do motor para 0.3.0. Os registros de
  0.2.0 continuam disponíveis na revisão de origem indicada no cabeçalho.

## Alternativas consideradas

- **Somente fidelidade** — uma cópia fragmentária com fidelidade 5000 ainda poderia passar
  numa comparação com o limiar de detecção de mentira.
- **Cadeia completa em cada cópia** — cada elo ampliaria o estado do personagem e exigiria
  uma regra adicional de visibilidade. Um id de informante preserva o elo conhecido.

## Verificação

Use os testes de evento para uma referência válida fora das primeiras 12 e outra sem
cópia. Verifique a regressão de troca do ofensor oculto e um relato circular entre três
personagens com uma testemunha adicional. Regrave os casos dourados no executor remoto.

## Referências

- [Modelo de simulação, memória](<../simulation-model.md#12-memória-fatos-e-perspectiva>)
- [Referência simbólica](<../../evaluation/2026-12-17-social-baseline.md>)
