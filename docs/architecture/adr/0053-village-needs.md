# ADR 0053 — Acoplar necessidades, estoque e interrupções

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** VID-02, R04, R09,
  [avanço](<0038-village-advance.md>), [livros](<0043-village-ledgers.md>),
  [estágios de vida](<0044-village-life-stages-and-functional-capacity.md>) e
  [rotinas](<0049-village-routines.md>)

## Contexto

Uma refeição precisa consumir um bem disponível e ter efeito uma vez.
Além disso, interromper o relógio para inspecionar a vila pode mudar o
instante de uma urgência se a simulação descartar frações de ponto.
A rotina doméstica anterior escolhe e liquida atividades completas por
dia. Em uma atividade interrompível, o fim planejado pode nunca acontecer.

## Decisão

1. Manter um único relógio por continuação pessoal. A posição de VID-01
   determina a capacidade para trabalho e a necessidade de assistência
   integral. A [especificação](<../../engineering/village-needs.md>) fixa o
   perfil sintético, a escala, os limites e as unidades.
2. Consultar a regra de escolha de LAR-06 com os déficits atuais e validar
   a estadia com LAR-02. Guardar a estadia provisória enquanto o intervalo
   estiver ativo. Confirmar somente o trecho realizado. Um turno rende o
   salário da oferta quando chega ao fim.
3. Liquidar o uso de um bem na abertura da atividade autorizada. Usar a
   saída externa de LAR-04 e ligar a chave da operação ao déficit aliviado.
   A autorização para o gasto depende do saldo livre e do titular. Uma
   operação já liquidada ou prometida a uma cobrança fica indisponível.
4. Reusar os contadores de TEM-05 com resto inteiro. O próximo instante é o
   primeiro entre cruzamento ascendente, cobrança, alarme e término. Empates
   preservam todas as causas. Uma cobrança isolada registra o recibo e deixa
   a atividade em curso. A interrupção exige nova escolha.
5. Deixar a agenda futura, as horas fracionárias e o intervalo em curso no
   estado do motor. Os cortes escolhidos pelo operador não criam fatos. O
   relógio pausado deixa o estado intacto.

## Consequências

O estado resume um morador e uma sequência de atividades. Quem coordena o
domicílio deve serializar o acesso ao livro e reservar o intervalo ativo
antes de admitir outro uso. A simulação simultânea de vários moradores,
assistência prestada, doença e consequências psicológicas têm contratos
próprios. O perfil usa hipóteses funcionais para a vila. Os dados e a escala
temporal das conversas legadas permanecem intactos.

## Alternativas

Arredondar a cada chamada perderia progresso nos cortes curtos. Confirmar o
dia inteiro antes de testar urgências pagaria turnos incompletos. Separar a
baixa do estoque do alívio permitiria que uma repetição funcionasse só de um
lado da operação.

## Verificação e reversão

Reproduzir o [ensaio](<../../../eval/village/needs/README.md>) e comparar
o hash, os restos, o instante e as saídas com o [relatório](<../../evaluation/2026-12-22-vid-02-village-needs.md>).
Se aparecer efeito gratuito ou divergência, manter as dependências bloqueadas
e reproduzir o primeiro intervalo divergente. Para reverter, retirar a API
do perfil e voltar ao marco anterior à abertura. Os formatos de origem dos
livros, das visitas, das rotinas e dos estágios de vida continuam inalterados.
