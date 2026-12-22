# ADR 0057 — Recuperar emoções e estresse pelo tempo de atividade

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [PSI-03](<../../planning/prompts/PSI-03.md>),
  [ADR 0051](<0051-village-private-episodes.md>),
  [ADR 0053](<0053-village-needs.md>),
  [R04 e R07](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

Uma pessoa pode adormecer com medo, acordar com sede antes do horário
planejado e voltar a falar com quem a ofendeu. Se cada observação guardar
a intensidade arredondada como referência, a recuperação dependerá da
frequência das leituras. Na conversa antiga, cada transição usa a parte
inteira do intervalo em dias. Assim, duas transições de doze horas podem
preservar um déficit que uma de vinte e quatro reduziria. Gravações
existentes dependem desse comportamento.

## Decisão

1. Cada emoção e a pressão acumulada têm uma referência privada versionada.
   Guardamos o nível após a última mudança efetiva, a base, o instante,
   as causas percebidas e a idade efetiva em unidades de meio segundo.
   O relógio de VID-02 continua sendo a única fonte de tempo do corpo.
2. Uma atividade pesa somente durante a duração cumprida. Em trabalho,
   espera, lazer e sono, uma mesma hora produz idades efetivas diferentes.
   A leitura usa uma tabela racional por oitavos de meia-vida. Só o desvio
   projetado em relação à base sofre truncamento, em direção a zero.
3. A nova percepção exige um recibo disponível ao próprio morador naquele
   instante de PSI-01. O coordenador entrega um único lote por instante.
   A ordem dos apelidos determina a ordem das referências, e o motor soma
   os efeitos antes de limitar o nível e a base. Apenas uma mudança efetiva
   estabelece a próxima referência.
4. A pressão recupera-se mais devagar e pode atingir o limiar de sobrecarga.
   Quando a oportunidade de observar está autorizada, o observador externo
   recebe uma pista de tensão. Os detalhes da causa ficam na continuação
   privada. A escolha de um ato ou o planejamento cabe a outras regras.
5. O controle de justiça conserva segundos entre dias e aplica a redução
   inteira uma vez por dia completo. Ele serve de controle independente
   das emoções. A transição entre fatias antigas continua inalterada.

## Consequências

O avanço em partes e o contínuo coincidem inclusive quando um corte cai
no meio do sono. A reabertura requer a mesma revisão de corpo, a continuação
privada e as percepções pertinentes. O coordenador conserva a responsabilidade
por validar a revisão e autorizar leitores. A calibração inicial é sintética.
A diferença entre atividades é uma hipótese de ensaio que poderá mudar
em outra versão do perfil.

## Alternativas consideradas

- Aplicar a taxa da cena antiga a cada cinco segundos de um dia apagaria
  rapidamente a reação e aumentaria o número de passos da campanha.
- Usar o horário de término planejado do sono atribuiria recuperação a
  minutos que uma interrupção eliminou.
- Recalcular a partir da última leitura truncada acumularia diferenças
  entre campanhas submetidas aos mesmos acontecimentos.
- Alterar a transição antiga faria uma gravação mudar ao ser reproduzida.

## Critérios de verificação e reversão

O [contrato e a lista de testes](<../../engineering/village-emotions.md>)
fixam as curvas e os limites. O
[ensaio](<../../evaluation/2026-12-22-psi-03-village-emotions.md>) compara
estado privado e corporal, retomada e cálculo antigo. Para reverter,
preserve os documentos e a última revisão que passou no verificador.
Remova as operações da PSI-03 juntas. Os formatos de percepção, de corpo
e das fatias antigas permanecem independentes.

## Referências

[Camadas de status](<../simulation-model.md#5-camadas-de-status>),
[intervalos](<../simulation-model.md#14-entre-uma-fatia-e-outra>) e
[perspectiva na vila](<../village.md#53-conhecimento-privado>).
