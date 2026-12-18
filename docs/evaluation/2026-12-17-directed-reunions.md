# Saudade, reputação e iniciativa em reencontros

O [PR 79](https://github.com/frederico-kluser/ai-fantasy/pull/79) usa
experiências guardadas pelo próprio personagem para ponderar pedidos e
relatos dirigidos. A
[coorte isolada](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50197278674)
executou 400 pares com replay e zero inferências.
A [rodada composta com mediação](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50198264009)
repetiu as contagens de S02 abaixo. Os replays foram atualizados no
[GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50198260568/job/154812742981).

## S02 após três dias

| Observação de Iara na segunda fatia | Separados | Juntos |
| --- | ---: | ---: |
| Execuções com a primeira escolha observável | 50/50 | 50/50 |
| Défice médio de intimidade dirigido a Nilo na primeira escolha | 1.500 | 0 |
| Aproximações, saudações ou falas dirigidas a Nilo | 281 de 361 escolhas | 264 de 349 escolhas |
| Fração de escolhas nesses atos | 77,8% | 75,6% |

As mesmas sementes produziram diferença em 44 de 50 pares nos seis
primeiros atos do reencontro. O déficit dirigido identifica a pessoa
em falta. A fração de iniciativas inclui efeitos da sequência posterior
e descreve esta amostra.

## Controles

- A mesma abertura com três personagens preserva o histórico inicial e
  altera o intervalo da dupla. Só a intimidade dirigida ao amigo ausente
  difere no controle. A presença de uma terceira pessoa ajuda a verificar
  a especificidade do efeito.
- Quem guarda a cópia detalhada de uma ofensa pode ter menor disposição
  para revelar um segredo à pessoa que a sua versão responsabiliza. O
  ausente sem aquela cópia começa com reputação neutra para esse evento.
- Respostas contrárias modificam a expectativa de cooperação com quem
  as deu. O outro vínculo mantém seu próprio histórico. Os testes
  de cristalização preservam o limiar de atos em fatias diferentes.

As contribuições ficam limitadas por evidência, fidelidade e janela de
memória. Para cálculo e tradeoffs, consulte a
[ADR 0032](<../architecture/adr/0032-directed-history-and-reunions.md>).
