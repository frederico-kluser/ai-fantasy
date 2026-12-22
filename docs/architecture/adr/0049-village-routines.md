# ADR 0049 — Alocar tempo, trabalho e renda em rotinas domésticas

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** LAR-06, R01, R04, R06, [transações](<0037-village-transactions.md>),
  [visitas](<0042-village-visits-and-local-encounters.md>), [livros](<0043-village-ledgers.md>),
  [rotinas domésticas](<../../engineering/village-routines.md>)

## Contexto

A vila precisa explicar como o tempo gasto numa atividade afeta o dinheiro e
as demais possibilidades da mesma pessoa. Uma jornada paga duas vezes, um
convite sem presença e o bloqueio de uma cama pela oficina criariam histórias
incompatíveis com a agenda e os livros. R01 fornece o controle de dois blocos
em que esses recursos podem ser usados em paralelo. As oportunidades conhecidas
e a autorização de entrada continuam distintas, como na fundação.

## Decisão

1. `allocateVillageDay` recebe o estado da fundação, agenda e livros, mais uma
   solicitação de formato 1 validada por esquema estrito. O dia conta desde
   zero. Compromissos já existentes e deslocamentos consomem apenas sua
   interseção com o dia. Nenhuma profissão é presumida.
2. Cada morador considera as ofertas conhecidas no início de cada intervalo.
   Autorizar a entrada, ter vaga, conseguir pagar e reunir companhia são
   condições de viabilidade. Em cada horário o motor compara as opções com
   a espera. Ele grava duração, pontuação e saldo da opção escolhida e da
   melhor alternativa preterida. As escalas e o desempate estão na
   [especificação](<../../engineering/village-routines.md>).
3. Testar cada opção sobre cópias da agenda e do livro. Publicar juntos
   a estadia, o encontro quando houver e a transferência de cada atividade
   aceita. O salário exige contratante, operação nova e instante de pagamento
   igual ou posterior ao encerramento. O gasto exige saldo livre no início.
   A liquidação de meia-noite segue em `pending` para a próxima abertura.
   Isso permite intercalar a cobrança do último segundo prevista em R04 e
   distinguir remuneração gerada de caixa recebido. A recusa conserva o estado anterior.
4. `runRoutineQueue` resolve blocos sucessivos para um único recurso exclusivo.
   A intenção declara conhecimento, autorização, consentimento, urgência e
   prazo. TEM-04 ordena os elegíveis e desempata por sorteio registrado.
   A espera só acumula em derrotas consecutivas com elegibilidade. A reserva
   termina no limite do bloco. Quem deixou de usá-la perde a renovação
   imediata. O uso declarado no ensaio só afeta o bloco seguinte.
5. A enumeração exaustiva e as políticas de comparação pertencem à avaliação.
   O caso de reserva só considera o turno conhecido e a anuência de quem
   aguarda. Uma emergência declarada pode vencer o prazo.

## Consequências

O demonstrativo permite recontar segundos e moedas sem modelo ou relógio.
O planejamento individual por horário não otimiza o dia inteiro. A fila
fechada permite aferir a alternância em condições simétricas. Uma fila aberta,
urgências contínuas e necessidades que evoluem dentro do dia exigem outros
ensaios. O escopo termina antes do mercado completo e da sucessão patrimonial.

## Alternativas

Uma única fila para todas as atividades impediria o uso da oficina enquanto
outra pessoa descansa. Creditar renda pela profissão desligaria o pagamento
da jornada. Consultar a agenda privada alheia permitiria reservar em função
de turnos desconhecidos. As três opções prejudicam a reconstrução da história.

## Verificação e reversão

Reproduzir o [caso doméstico](<../../../eval/village/routines/README.md>),
conferir os testes de agenda e livro e verificar a [lista de decisão](<../../engineering/village-routines.md>).
Para reverter, retirar esta API e sua avaliação. Os formatos persistidos das
visitas, dos livros e das transações continuam inalterados.
