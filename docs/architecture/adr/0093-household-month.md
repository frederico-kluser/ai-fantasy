# ADR 0093 — Conservar o calendário e os encontros do mês em uma revisão

- **Estado** — proposto em 23/12/2026 para o experimento histórico LAR-07.
- **Vínculos** — [cena residente](<0091-resident-scene.md>), [limites do módulo](<../../engineering/native-module.md>), [contrato do mês](<../../engineering/native-rules.md#primeiro-mês-de-dois-lares>) e [experimento de origem](<../../../scripts/eval/village-first-month.ts>).

## Contexto

O vencimento de uma dívida depende da ordem das transferências. Um salário com um segundo de atraso pode criar uma tentativa recusada ainda que os saldos finais sejam os mesmos. Uma conversa também produz versões diferentes quando o autor corrige a fala ou uma urgência interrompe o intervalo. Precisamos observar os dois efeitos e conseguir separar, reabrir e continuar o mês sem delegar a decisão à CPU.

Durante o desenvolvimento, a unidade que reunia o calendário e todas as decisões de cena excedeu o limite de 1 MiB de PTX. Carregar todos os auxiliares também aumentaria o custo de um mês que termina antes do encontro. A referência histórica aceita uma separação precisa. Nenhuma ação posterior da rotina depende do desfecho da conversa.

## Decisão

1. Usar um [controlador de calendário](<../../../kernels/src/month/mod.rs>) e o controlador separado de cena. Ambos compartilham o formato de transporte e têm [listas fechadas](<../../../crates/schema/src/program.rs>) de módulos. A fila recusa uma fase de outro controlador antes do lançamento. O mesmo conjunto é conferido ao selecionar a função.
2. O calendário aplica as regras do domínio na GPU. A cada instante registra o resultado confirmado do livro e as decisões da rotina. A abertura social é gerada no instante do encontro. Se os moradores se reuniram, a GPU produz os dois pedidos de cena, um realizado e outro interrompido.
3. O host encaminha esses pedidos sem alterar o conteúdo e conserva a correspondência por posição. Uma recusa impede a publicação daquela linha. A perda do processo, do transporte ou do dispositivo invalida a chamada. A fronteira pública é o mês com todos os seus resultados ou o corte solicitado.
4. Conservar em HCM1 a receita, o calendário e os dois encontros. A recuperação de um corte verifica todo o prefixo na GPU antes de continuar. A recuperação de um mês completo exige também a equivalência das respostas finais. As consultas do proprietário leem dados privados de uma revisão imutável.

## Consequências e limites

O [ensaio de reabertura](<../../engineering/native-migration.md#teste-com-reabertura-e-leitores>) cobre as alternativas do calendário, leitores, falha, retomada e alteração de uma fala. Os módulos finais de calendário e cena mediram 705.846 e 985.964 bytes de PTX. O custo de transferir os pedidos e abrir outro contexto continua mensurável. Um cache de compilação pode ser habilitado para um cliente local conforme o [ADR 0092](<0092-private-jit-cache.md>).

A disposição em duas fases vale somente enquanto as rotinas posteriores forem independentes da conversa. Uma regra futura em que a retratação altere o trabalho do dia seguinte exigirá resolver e confirmar o encontro antes de continuar os eventos dependentes. O piloto anual possui outro contrato. Este experimento não certifica as tarefas de escala, persistência e desempenho do roteiro nativo.
