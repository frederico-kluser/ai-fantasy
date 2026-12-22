# ADR 0056 — Projetar capacidade funcional e cuidado no relógio da vila

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** VID-03, [R09](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>),
  [agenda](<0042-village-visits-and-local-encounters.md>),
  [capacidade por idade](<0044-village-life-stages-and-functional-capacity.md>),
  [necessidades](<0053-village-needs.md>)

## Contexto

Um compromisso de cuidado pode ocupar a mesma pessoa que já está trabalhando
ou em trânsito. Reservar tempo também não demonstra que o atendimento
aconteceu. Uma interrupção do trabalho em razão de um estado privado precisa
alcançar o relógio da atividade sem informar a causa a todos os presentes.

## Decisão

1. Conservar o instante de VID-02 como único relógio. Uma nova projeção lê
   o perfil funcional de VID-01, o histórico de atividades e o diário
   versionado de episódios e cuidados. Cada episódio tem um fim obrigatório.
   Na data de recuperação, outra restrição ainda vigente continua valendo.
2. Usar a agenda lógica para verificar as duas estadias da reserva. Exigir
   consentimento, acesso e vaga. A ocupação em curso conta antes do seu
   lançamento definitivo. Resolver na ordem do compromisso e do seu fato.
   Rejeitar a reserva inteira quando faltar disponibilidade a qualquer parte.
3. Contar minutos completos efetivamente prestados, até o corte pedido ou a
   primeira indisponibilidade do ajudante. Preservar reservas, recebimentos
   e falta em campos distintos. A [especificação](<../../engineering/village-health.md>)
   fixa os valores e sua origem. O controle de atendimento máximo usa a rede
   conhecida pelo avaliador e fica fora da decisão local.
4. Ao admitir uma atividade, aplicar os limites vigentes. Marcar o primeiro
   instante de interrupção funcional ou por cuidado para a continuação de
   VID-02. Limitar a estadia provisória pelo cuidado já conhecido. Manter
   a data de uma lesão futura privada até que o relógio a alcance.
   Consumir recursos exige a mesma autorização e a mesma operação
   de estoque do perfil doméstico, mesmo com assistência disponível.
5. A projeção privada registra a causa do episódio. A leitura de outra pessoa
   exige atenção conjunta no encontro, usa uma lista fechada de campos e
   revela apenas a atividade reduzida naquele instante.

## Consequências

A recuperação no mesmo dia libera uma atividade quando as outras condições
a permitem. O atendimento registrado pode ajudar nas tarefas de autonomia,
sem criar matéria e sem antecipar o fim dos episódios. Os valores representam
hipóteses funcionais do jogo. Esta decisão não fornece parâmetros clínicos,
modelos de órgãos ou previsões individuais. O cálculo usa uma agenda de
cada vez. Uma coordenação futura da vila deve confirmar os fatos aceitos
antes de avançar os moradores em conjunto.

## Alternativas

Tratar o compromisso como atendimento esconderia ausências. Subtrair
somente os turnos concluídos duplicaria a disponibilidade de quem já começou
um trabalho. Copiar o episódio na observação revelaria a causa e o prazo
sem evidência perceptível.

## Verificação e reversão

Reproduzir o [caso de cuidado](<../../../eval/village/health/README.md>) e
comparar com a [medição](<../../evaluation/2026-12-22-vid-03-village-health.md>).
Se a recuperação deixar de ocorrer ou um observador descobrir uma causa
privada, bloquear a integração e repetir o primeiro intervalo divergente.
Para reverter, recuperar o marco anterior à admissão das atividades com o
perfil de VID-03 e reverter a API e a marca opcional de interrupção.
