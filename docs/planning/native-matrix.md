# Matriz de transição para o motor nativo

[Contrato e conferência](<../engineering/native-contract.md>) · [Vetores](<native-vectors.json>) · [Inventário da pausa](<archive/ROADMAP-legacy.md#trabalho-salvo>) · [Fila vigente](<../../ROADMAP.md#dag>)

Cada linha aponta para a especificação antiga. A coluna **PR antigo** registra a integração observada na pausa. Um traço indica que o ID ainda não havia entrado na base. Há 60 integrações históricas e 65 tarefas sem integração. Nenhuma linha vale como código nativo entregue.

| Decisão | Quantidade | Significado do destino |
| --- | --- | --- |
| Reaproveitar | 34 | Levar a pergunta, o vetor ou o método de avaliação à nova ficha. Repetir a medição quando aplicável. |
| Refazer | 81 | Reespecificar a operação no motor nativo. Toda regra de simulação executará na placa. |
| Retirar | 10 | Fora da biblioteca. A razão identifica o componente dispensado. |

O destino registra o primeiro responsável pelo aspecto indicado. Outros aspectos podem depender de fichas posteriores. As 83 fichas mencionadas recebem referências. Nenhuma herda o estado de conclusão do protótipo.

## Tarefas de origem

| Origem | PR antigo | Decisão | Destino | O que preservar ou retirar | Revisão histórica |
| --- | --- | --- | --- | --- | --- |
| [BASE-01](<archive/ROADMAP-legacy.md#base-01>) | #89 | Reaproveitar | [RIG-01](<prompts/RIG-01.md>) | Preservar a separação entre fato confirmado, versão privada e consequência. | `b5105b1372a61d9bfc3d495cd1d04054ce9f6784` |
| [BASE-02](<archive/ROADMAP-legacy.md#base-02>) | #93 | Reaproveitar | [LIB-06](<prompts/LIB-06.md>) | Identificar cenários de conversa a arquivar antes de retirar o protótipo. | `4410f74083e51cd39648ae2e9d8bc5e1ab322c43` |
| [BASE-03](<archive/ROADMAP-legacy.md#base-03>) | #92 | Reaproveitar | [VEL-01](<prompts/VEL-01.md>) | Fixar custos e receitas antes da otimização. Medir novamente na RTX. | `41dceed16b2a476751e8b6ba5c6b44bc5d29c1c4` |
| [BASE-04](<archive/ROADMAP-legacy.md#base-04>) | #91 | Reaproveitar | [VDA-03](<prompts/VDA-03.md>) | Reusar a separação entre hipótese, dado de ajuste e reserva fechada. | `18c76fd3fbdbde53c197e250621d827f63351392` |
| [BASE-05](<archive/ROADMAP-legacy.md#base-05>) | #96 | Reaproveitar | [RIG-02](<prompts/RIG-02.md>) | Impedir vinculação de serviços de linguagem ao grafo distribuído. | `a7fea85accfa2a5070923dc13a73991b40bded27` |
| [TEM-01](<archive/ROADMAP-legacy.md#tem-01>) | #99 | Refazer | [DET-01](<prompts/DET-01.md>) | Recriar as viradas civis em segundos inteiros. A identidade segue para DET-02. | `dab877e328bac00f3e1296a95e67c1e9dd05aa78` |
| [TEM-02](<archive/ROADMAP-legacy.md#tem-02>) | #100 | Refazer | [DET-03](<prompts/DET-03.md>) | Endereçar sorteios por entidade e propósito mesmo com blocos permutados. | `5dc7d136811fd42587f20c23f67b2e844b04b056` |
| [TEM-03](<archive/ROADMAP-legacy.md#tem-03>) | #101 | Refazer | [DET-05](<prompts/DET-05.md>) | Invalidar a geração antiga de um evento cancelado ou remarcado. | `15371de11e40e7c381b69360887167f328c1c605` |
| [TEM-04](<archive/ROADMAP-legacy.md#tem-04>) | #102 | Refazer | [DET-06](<prompts/DET-06.md>) | Arbitrar propostas por ordem explícita quando o recurso só atende uma. | `0ab5b3253ee4f8a18356fc5d8a38ae9c5f080e45` |
| [TEM-05](<archive/ROADMAP-legacy.md#tem-05>) | #103 | Refazer | [DET-05](<prompts/DET-05.md>) | Pular trechos vazios mantendo os restos de cada contador. | `15d6c9d9772c4627f61101054ef66308cb3e0921` |
| [ARQ-01](<archive/ROADMAP-legacy.md#arq-01>) | #104 | Refazer | [DET-07](<prompts/DET-07.md>) | Selar fatos e sua causa com o estado futuro. Manter projeções privadas separadas. | `f3bc2272800b91bf2277a652ca8bfa3f60377bf5` |
| [ARQ-02](<archive/ROADMAP-legacy.md#arq-02>) | #106 | Refazer | [SAV-04](<prompts/SAV-04.md>) | Restaurar agenda, restos e sorteios por checkpoint e cauda do diário. | `1ffd7308a5561b8001b1daaf7aff02ef1098cff7` |
| [ARQ-03](<archive/ROADMAP-legacy.md#arq-03>) | #110 | Refazer | [SAV-03](<prompts/SAV-03.md>) | Publicar páginas duráveis e um único manifesto apesar de escrita interrompida. | `2503b44fb095bb0f6e7fb9565fcf54e8aa572d61` |
| [ARQ-04](<archive/ROADMAP-legacy.md#arq-04>) | #121 | Refazer | [SAV-05](<prompts/SAV-05.md>) | Compartilhar passado imutável e isolar as gravações dos ramos. | `e5c7e4700f933a269fb9515b5e5b11b64836d444` |
| [LAR-01](<archive/ROADMAP-legacy.md#lar-01>) | #105 | Refazer | [POP-03](<prompts/POP-03.md>) | Ligar pessoas a endereços, funções e capacidade de cada local. | `c7c4ce9f7f79cb38c9d76c560bdc26ed98f77ad6` |
| [LAR-02](<archive/ROADMAP-legacy.md#lar-02>) | #107 | Refazer | [POP-06](<prompts/POP-06.md>) | Distinguir presença no destino e trânsito ao resolver encontros. | `614e2c97ffbc3e0898c7c2be0fcb7187f2be97ad` |
| [LAR-03](<archive/ROADMAP-legacy.md#lar-03>) | #111 | Refazer | [COG-06](<prompts/COG-06.md>) | Traduzir a janela do encontro em atos estruturados com custo temporal. | `223aded4d6c89928dba9d7d8af03c7d4fbf13927` |
| [LAR-04](<archive/ROADMAP-legacy.md#lar-04>) | #109 | Refazer | [POP-04](<prompts/POP-04.md>) | Abrir estoques e saldos com titulares e lançamentos de origem. | `a33f03fa4ee4cd2794e16f913f688f8e3ef759e1` |
| [LAR-05](<archive/ROADMAP-legacy.md#lar-05>) | #120 | Refazer | [TRC-06](<prompts/TRC-06.md>) | Transferir título sem apagar a ocupação ou o direito de uso. | `21fe272dc923926752b5a13a5b61e4dcd646b9ac` |
| [LAR-06](<archive/ROADMAP-legacy.md#lar-06>) | #119 | Refazer | [POP-07](<prompts/POP-07.md>) | Disputar os minutos disponíveis sem sobrepor turnos e repouso. | `7d8b6f2ac5c0a736e230b063593ec4ac1b65da86` |
| [LAR-07](<archive/ROADMAP-legacy.md#lar-07>) | #129 | Reaproveitar | [POP-08](<prompts/POP-08.md>) | Usar as duas casas e o primeiro mês como controle de autonomia. | `25d8bf9b4cef42823496ac9f420d2fb73c7ca111` |
| [VID-01](<archive/ROADMAP-legacy.md#vid-01>) | #108 | Refazer | [BIO-01](<prompts/BIO-01.md>) | Calcular idade e capacidade sem inventar precisão para nascimento incerto. | `81aa77af1c7d6075cf060677fbc38543c14f6f3a` |
| [VID-02](<archive/ROADMAP-legacy.md#vid-02>) | #122 | Refazer | [BIO-02](<prompts/BIO-02.md>) | Conservar consumos e intervalos de sono em avanços fracionados. | `c77f5429a1fab5504a100857f92bd31cce7442ae` |
| [VID-03](<archive/ROADMAP-legacy.md#vid-03>) | #128 | Refazer | [BIO-03](<prompts/BIO-03.md>) | Integrar lesão, restrição funcional e retorno ao posto. | `9c1f08132efed507e5346240e3cfc7a725703307` |
| [VID-04](<archive/ROADMAP-legacy.md#vid-04>) | #125 | Refazer | [POP-02](<prompts/POP-02.md>) | Separar ascendência, adoção, autoridade, cuidado e endereço. | `e9ee7dd5dcf1958d98c2c8403d6203b3648b38ec` |
| [VID-05](<archive/ROADMAP-legacy.md#vid-05>) | #133 | Refazer | [BIO-05](<prompts/BIO-05.md>) | Registrar nascimento uma vez e vincular o cuidado à rede disponível. | `66ab8709eede32b3190d5370a4d484ed05a9ad3b` |
| [VID-06](<archive/ROADMAP-legacy.md#vid-06>) | #134 | Refazer | [BIO-06](<prompts/BIO-06.md>) | Cancelar o futuro pessoal e encaminhar obrigações ao espólio. | `8f09b58637e63b68041606d4dfd3c23e5c2ffb3e` |
| [VID-07](<archive/ROADMAP-legacy.md#vid-07>) | #138 | Reaproveitar | [BIO-08](<prompts/BIO-08.md>) | Fechar coortes por entradas e saídas e conferir o tempo de cuidado. | `59476725eb22aba678a2e22679c0cebcf681bedf` |
| [PSI-01](<archive/ROADMAP-legacy.md#psi-01>) | #117 | Refazer | [COG-02](<prompts/COG-02.md>) | Distinguir eventos públicos das recordações acessíveis ao morador. | `7539ed6e7b86ac7607ee57ae8f0aa0349813cd67` |
| [PSI-02](<archive/ROADMAP-legacy.md#psi-02>) | #131 | Refazer | [COG-02](<prompts/COG-02.md>) | Evitar que cópias do mesmo rumor multipliquem fontes independentes. | `d88e5de401f98564c8fa3a0065949e4416c6d9c5` |
| [PSI-03](<archive/ROADMAP-legacy.md#psi-03>) | #127 | Refazer | [COG-03](<prompts/COG-03.md>) | Transportar recuperação emocional e estresse entre períodos. | `cbb584c8a30f564d5d88e4d996b490f8f8481777` |
| [PSI-04](<archive/ROADMAP-legacy.md#psi-04>) | #132 | Refazer | [COG-03](<prompts/COG-03.md>) | Distinguir predisposição de traço adquirido por episódios repetidos. | `f217a1c0dfcd2bb80215e7a24c46630d3b451af2` |
| [PSI-05](<archive/ROADMAP-legacy.md#psi-05>) | #135 | Refazer | [COG-04](<prompts/COG-04.md>) | Preservar apego quando um bem muda de dono. | `11441517adea0c118cc14a65b359202ec4ad6f0b` |
| [PSI-06](<archive/ROADMAP-legacy.md#psi-06>) | #141 | Refazer | [COG-04](<prompts/COG-04.md>) | Condicionar a prioridade da moradia ao histórico de necessidade. | `61761bd7150d0aab2da5395f93b460cef07e8495` |
| [PSI-07](<archive/ROADMAP-legacy.md#psi-07>) | #140 | Refazer | [COG-04](<prompts/COG-04.md>) | Considerar companhia, preço e tempo ao escolher lazer. | `079f61f6b747b5fda74ba0180732cec5bb7dbf85` |
| [PSI-08](<archive/ROADMAP-legacy.md#psi-08>) | #139 | Refazer | [COG-05](<prompts/COG-05.md>) | Limitar ruminação por episódio e impedir repetição imediata. | `e432bcf06e24b2a2f9b04d98958940f6f1dd296a` |
| [MEN-01](<archive/ROADMAP-legacy.md#men-01>) | #143 | Refazer | [COG-01](<prompts/COG-01.md>) | Impedir acesso a intenções alheias sem pista observável. | `0e86cc064c29fd22bf70d70ca2a7b6e378821263` |
| [MEN-02](<archive/ROADMAP-legacy.md#men-02>) | #144 | Refazer | [COG-05](<prompts/COG-05.md>) | Resolver prazos de projetos que concorrem pela mesma reserva. | `da75936ebf714d58f8ce75feb653f3f02f829e07` |
| [MEN-03](<archive/ROADMAP-legacy.md#men-03>) | #148 | Refazer | [COG-05](<prompts/COG-05.md>) | Comparar futuros com a informação disponível até o corte. | `06b9a30f48247674e0144174dc8ecdd1df70a97e` |
| [MEN-04](<archive/ROADMAP-legacy.md#men-04>) | #150 | Refazer | [COG-04](<prompts/COG-04.md>) | Incorporar risco percebido, coragem e estresse na escolha. | `1488becabea703ff0974692a17fab78958a32897` |
| [MEN-05](<archive/ROADMAP-legacy.md#men-05>) | #153 | Refazer | [COG-04](<prompts/COG-04.md>) | Exigir motivo registrado para uma exceção a princípio pessoal. | `01cbc9910d135a39c6eb3c35ed0ad1e7a31a275d` |
| [MEN-06](<archive/ROADMAP-legacy.md#men-06>) | #154 | Refazer | [COG-05](<prompts/COG-05.md>) | Invalidar o plano após nova pista sem desfazer o custo realizado. | `9513b8464dd859ed060ce732cbddcb012738b2de` |
| [MEN-07](<archive/ROADMAP-legacy.md#men-07>) | #156 | Refazer | [COG-07](<prompts/COG-07.md>) | Exigir exposição e prática para o ensino entre gerações. | `b37e88686f23044211225e7fa13d38a6ba554d7d` |
| [DIL-01](<archive/ROADMAP-legacy.md#dil-01>) | #149 | Refazer | [COG-06](<prompts/COG-06.md>) | Emitir ato, gesto e silêncio com destinatários e interpretação delimitados. | `30c6b7b29be7fe7325a46dedb3e3a6b52383f55d` |
| [DIL-02](<archive/ROADMAP-legacy.md#dil-02>) | #157 | Refazer | [COG-07](<prompts/COG-07.md>) | Separar reparação do dano, confiança e esquecimento. | `343c5bab44c84de7ee70eef28e1803d4936fb0b8` |
| [DIL-03](<archive/ROADMAP-legacy.md#dil-03>) | — | Reaproveitar | [COG-08](<prompts/COG-08.md>) | Comparar trajetórias pareadas e manter a igualdade no controle cego. | — |
| [ECO-01](<archive/ROADMAP-legacy.md#eco-01>) | #124 | Refazer | [TRC-01](<prompts/TRC-01.md>) | Manter origem de lotes e posse exclusiva de peças em trânsito. | `5811635d6f3a6ca5b5e0d1836c0d92673c06421a` |
| [ECO-02](<archive/ROADMAP-legacy.md#eco-02>) | #130 | Refazer | [TRC-02](<prompts/TRC-02.md>) | Reconciliar insumos, produção, desgaste e perda por jornada. | `1ef21812d82c8f7e6bfd2829149399bc386e279a` |
| [ECO-03](<archive/ROADMAP-legacy.md#eco-03>) | #136 | Refazer | [TRC-03](<prompts/TRC-03.md>) | Pagar o tempo trabalhado uma vez mesmo após interrupção. | `99c3e4bf6c61bd00a0063ed93d18599d6034e9f9` |
| [ECO-04](<archive/ROADMAP-legacy.md#eco-04>) | #137 | Refazer | [TRC-04](<prompts/TRC-04.md>) | Ordenar ofertas empatadas e liquidar caixa e mercadoria juntos. | `a56243ba1570a854af9b72d67aa1c5790559cbcb` |
| [ECO-05](<archive/ROADMAP-legacy.md#eco-05>) | #145 | Refazer | [TRC-05](<prompts/TRC-05.md>) | Preservar reservas de sustento quando a compra disputa o caixa da casa. | `ae9de1164529b4b61449ef71a746715de5e46b99` |
| [ECO-06](<archive/ROADMAP-legacy.md#eco-06>) | #155 | Refazer | [TRC-05](<prompts/TRC-05.md>) | Conciliar direito, obrigação e caixa após encargo, parcela e perdão. | `e7da73db89f29bda4a2f2d47ac83893852c75b7d` |
| [ECO-07](<archive/ROADMAP-legacy.md#eco-07>) | — | Reaproveitar | [TRC-06](<prompts/TRC-06.md>) | Testar venda com emprego preservado. A ponta local contém somente o plano. | — |
| [ECO-08](<archive/ROADMAP-legacy.md#eco-08>) | — | Refazer | [TRC-07](<prompts/TRC-07.md>) | Liquidar direitos e dívidas antes da transmissão entre gerações. | — |
| [ECO-09](<archive/ROADMAP-legacy.md#eco-09>) | — | Reaproveitar | [TRC-08](<prompts/TRC-08.md>) | Seguir bens e saldos de uma casa por dez anos de trocas. | — |
| [CUL-01](<archive/ROADMAP-legacy.md#cul-01>) | — | Reaproveitar | [ORG-01](<prompts/ORG-01.md>) | Levar contestação, experiência e controle de pressão do PR 158. | — |
| [CUL-02](<archive/ROADMAP-legacy.md#cul-02>) | — | Refazer | [ORG-02](<prompts/ORG-02.md>) | Dissolver a convivência sem apagar responsabilidades anteriores. | — |
| [POD-01](<archive/ROADMAP-legacy.md#pod-01>) | — | Refazer | [ORG-03](<prompts/ORG-03.md>) | Verificar mandato, validade e escopo em cada decisão delegada. | — |
| [POD-02](<archive/ROADMAP-legacy.md#pod-02>) | — | Refazer | [ORG-04](<prompts/ORG-04.md>) | Resolver vacância e preservar atos válidos da autoridade anterior. | — |
| [POD-03](<archive/ROADMAP-legacy.md#pod-03>) | — | Refazer | [ORG-05](<prompts/ORG-05.md>) | Vincular o tributo recebido ao gasto e à manutenção coletiva. | — |
| [TEC-01](<archive/ROADMAP-legacy.md#tec-01>) | — | Reaproveitar | [ORG-06](<prompts/ORG-06.md>) | Conservar os três pares do inventor com e sem grupo e a autoria pessoal. | — |
| [TEC-02](<archive/ROADMAP-legacy.md#tec-02>) | — | Refazer | [ORG-07](<prompts/ORG-07.md>) | Separar ganho material da difusão de conhecimento e da titularidade. | — |
| [VIL-01](<archive/ROADMAP-legacy.md#vil-01>) | #142 | Refazer | [POP-01](<prompts/POP-01.md>) | Distribuir indivíduos inteiros de acordo com a receita de fundação. | `cadd5e5b143b74d6cc98f6d744a356b67ddfcab7` |
| [VIL-02](<archive/ROADMAP-legacy.md#vil-02>) | #146 | Refazer | [POP-05](<prompts/POP-05.md>) | Consultar contatos e compromissos ativos sem perder prazos remotos. | `d3644debdaae243dcb13980537eb497cfe6b517c` |
| [VIL-03](<archive/ROADMAP-legacy.md#vil-03>) | #151 | Reaproveitar | [VDA-04](<prompts/VDA-04.md>) | Manter o desenho do piloto anual e medir tempos próprios na placa. | `2927764328da3ca9395e2b7b2575f865dae2d2b0` |
| [OBSERV-01](<archive/ROADMAP-legacy.md#observ-01>) | #147 | Retirar | Fora | Remover controles de navegador. A API expõe o ciclo de vida por dados. | `911754128abc817466c090727c407e5c4c385861` |
| [OBSERV-02](<archive/ROADMAP-legacy.md#observ-02>) | — | Refazer | [API-03](<prompts/API-03.md>) | Projetar uma vida e seus bens por data e perspectiva com paginação. | — |
| [OBSERV-03](<archive/ROADMAP-legacy.md#observ-03>) | — | Reaproveitar | [VDA-02](<prompts/VDA-02.md>) | Preservar lacunas e a reconciliação entre séries e fatos individuais. | — |
| [VIL-04](<archive/ROADMAP-legacy.md#vil-04>) | — | Refazer | [VDA-01](<prompts/VDA-01.md>) | Acoplar migração, crescimento e recursos no mesmo ciclo. | — |
| [VIL-05](<archive/ROADMAP-legacy.md#vil-05>) | — | Reaproveitar | [VDA-06](<prompts/VDA-06.md>) | Preservar o horizonte de cinquenta anos e ambos os extremos. Usar novas reservas. | — |
| [VIL-06](<archive/ROADMAP-legacy.md#vil-06>) | — | Reaproveitar | [VDA-07](<prompts/VDA-07.md>) | Manter comparações pareadas com e sem inovação. | — |
| [VIL-07](<archive/ROADMAP-legacy.md#vil-07>) | — | Reaproveitar | [VDA-08](<prompts/VDA-08.md>) | Exigir parecer de validade antes de usar a vila em outra escala. | — |
| [NAR-01](<archive/ROADMAP-legacy.md#nar-01>) | — | Refazer | [API-05](<prompts/API-05.md>) | Seguir causas autorizadas até a evidência de origem por época. | — |
| [NAR-02](<archive/ROADMAP-legacy.md#nar-02>) | — | Retirar | Fora | Retirar a classificação remota por modelo de linguagem. | — |
| [NAR-03](<archive/ROADMAP-legacy.md#nar-03>) | — | Retirar | Fora | Excluir o cache de interpretações textuais dependentes de fornecedor. | — |
| [NAR-04](<archive/ROADMAP-legacy.md#nar-04>) | — | Retirar | Fora | Deixar a verbalização dos atos para um consumidor futuro. | — |
| [NAR-05](<archive/ROADMAP-legacy.md#nar-05>) | — | Retirar | Fora | Transferir a redação de crônicas e biografias ao autor da aplicação. | — |
| [NAR-06](<archive/ROADMAP-legacy.md#nar-06>) | — | Retirar | Fora | Retirar a interface de leitura e a cobrança por texto gerado. | — |
| [NAR-07](<archive/ROADMAP-legacy.md#nar-07>) | — | Reaproveitar | [API-07](<prompts/API-07.md>) | Comparar o mesmo futuro com observador ausente, rápido e lento. | — |
| [PES-01](<archive/ROADMAP-legacy.md#pes-01>) | #90 | Reaproveitar | [RIG-01](<prompts/RIG-01.md>) | Manter a procedência e distinguir resultados medidos de hipóteses. | `e2cc3fc8a5739ac91402bf41daedac33a7cd01f3` |
| [HIS-01](<archive/ROADMAP-legacy.md#his-01>) | #94 | Reaproveitar | [VDA-03](<prompts/VDA-03.md>) | Conservar licenças e lacunas ao escolher referências. | `69d92346046ed8a3ebf96046d9178619a2595889` |
| [HIS-02](<archive/ROADMAP-legacy.md#his-02>) | #97 | Reaproveitar | [VDA-03](<prompts/VDA-03.md>) | Respeitar populações, períodos, censura e partições de origem. | `0eaea9f756ece757430944dfb3970b43220274e2` |
| [HIS-03](<archive/ROADMAP-legacy.md#his-03>) | — | Reaproveitar | [VDA-03](<prompts/VDA-03.md>) | Usar controles históricos compatíveis com cada hipótese declarada. | — |
| [HIS-04](<archive/ROADMAP-legacy.md#his-04>) | — | Reaproveitar | [VDA-03](<prompts/VDA-03.md>) | Separar sensibilidade exploratória de confirmação em amostra fechada. | — |
| [HIS-05](<archive/ROADMAP-legacy.md#his-05>) | — | Reaproveitar | [VDA-08](<prompts/VDA-08.md>) | Limitar o parecer ao domínio sustentado por observações externas. | — |
| [APR-01](<archive/ROADMAP-legacy.md#apr-01>) | — | Refazer | [LOC-02](<prompts/LOC-02.md>) | Parear cortes detalhados com perfis regionais e fatos fixos. | — |
| [APR-02](<archive/ROADMAP-legacy.md#apr-02>) | — | Refazer | [LOC-03](<prompts/LOC-03.md>) | Exigir suporte explícito para a transição entre agregados. | — |
| [APR-03](<archive/ROADMAP-legacy.md#apr-03>) | — | Retirar | Fora | Retirar a busca por modelos treinados. A qualificação usa regras e perfis declarados. | — |
| [APR-04](<archive/ROADMAP-legacy.md#apr-04>) | — | Refazer | [LOC-03](<prompts/LOC-03.md>) | Versionar o perfil de transição admitido e recusar extrapolação. | — |
| [APR-05](<archive/ROADMAP-legacy.md#apr-05>) | — | Refazer | [LOC-02](<prompts/LOC-02.md>) | Identificar versão e procedência dos pares para recuperar o perfil anterior. | — |
| [REG-01](<archive/ROADMAP-legacy.md#reg-01>) | — | Refazer | [LOC-04](<prompts/LOC-04.md>) | Contabilizar as duas pontas de cada fluxo entre localidades. | — |
| [REG-02](<archive/ROADMAP-legacy.md#reg-02>) | — | Refazer | [LOC-02](<prompts/LOC-02.md>) | Conservar âncoras e obrigações ao reduzir uma localidade fora de foco. | — |
| [REG-03](<archive/ROADMAP-legacy.md#reg-03>) | — | Refazer | [LOC-03](<prompts/LOC-03.md>) | Respeitar os totais e restrições do intervalo fora de foco. | — |
| [REG-04](<archive/ROADMAP-legacy.md#reg-04>) | — | Refazer | [LOC-04](<prompts/LOC-04.md>) | Unificar partida, trânsito e chegada na mesma decisão de fronteira. | — |
| [REG-05](<archive/ROADMAP-legacy.md#reg-05>) | — | Refazer | [ORG-03](<prompts/ORG-03.md>) | Condicionar decisões regionais à competência da instituição. | — |
| [REG-06](<archive/ROADMAP-legacy.md#reg-06>) | — | Reaproveitar | [LOC-08](<prompts/LOC-08.md>) | Comparar custo e fidelidade com a região em detalhe integral na GPU. | — |
| [RET-00](<archive/ROADMAP-legacy.md#ret-00>) | #95 | Reaproveitar | [LOC-01](<prompts/LOC-01.md>) | Verificar suporte, massa e titulares nas duas extremidades da junção. | `56622327a8b95ed1ec351aa11b3a8328bef70dfb` |
| [RET-01](<archive/ROADMAP-legacy.md#ret-01>) | — | Refazer | [LOC-02](<prompts/LOC-02.md>) | Fixar fatos expostos e identificar as escolhas ainda livres. | — |
| [RET-02](<archive/ROADMAP-legacy.md#ret-02>) | — | Refazer | [LOC-05](<prompts/LOC-05.md>) | Alocar eventos de vida somente a indivíduos elegíveis na data. | — |
| [RET-03](<archive/ROADMAP-legacy.md#ret-03>) | — | Refazer | [LOC-06](<prompts/LOC-06.md>) | Reconstruir emprego, residência e posse sem duplicar uma peça. | — |
| [RET-04](<archive/ROADMAP-legacy.md#ret-04>) | — | Refazer | [LOC-06](<prompts/LOC-06.md>) | Reconciliar rotina e memória com a evidência acessível no período. | — |
| [RET-05](<archive/ROADMAP-legacy.md#ret-05>) | — | Refazer | [LOC-07](<prompts/LOC-07.md>) | Reexecutar o intervalo e publicar somente o corte certificado. | — |
| [RET-06](<archive/ROADMAP-legacy.md#ret-06>) | — | Refazer | [ESC-06](<prompts/ESC-06.md>) | Trocar o foco da consulta com data e relógio globais consistentes. | — |
| [RET-07](<archive/ROADMAP-legacy.md#ret-07>) | — | Reaproveitar | [LOC-08](<prompts/LOC-08.md>) | Medir o retorno contra histórias reservadas antes da reconstrução. | — |
| [PAI-01](<archive/ROADMAP-legacy.md#pai-01>) | — | Refazer | [ESC-01](<prompts/ESC-01.md>) | Compor territórios e competências com jurisdições sobrepostas. | — |
| [PAI-02](<archive/ROADMAP-legacy.md#pai-02>) | — | Refazer | [ESC-02](<prompts/ESC-02.md>) | Representar coerção, direitos, saída e seus efeitos históricos. | — |
| [PAI-03](<archive/ROADMAP-legacy.md#pai-03>) | — | Refazer | [ESC-03](<prompts/ESC-03.md>) | Resolver acordos e consequências materiais dos conflitos. | — |
| [PAI-04](<archive/ROADMAP-legacy.md#pai-04>) | — | Reaproveitar | [ORG-08](<prompts/ORG-08.md>) | Confrontar trajetórias institucionais sob alteração de recursos. | — |
| [PAI-05](<archive/ROADMAP-legacy.md#pai-05>) | — | Reaproveitar | [ESC-04](<prompts/ESC-04.md>) | Exigir validade nacional antes da agregação mundial. | — |
| [MUN-01](<archive/ROADMAP-legacy.md#mun-01>) | — | Refazer | [ESC-05](<prompts/ESC-05.md>) | Usar somente perfis regionais qualificados para transições globais. | — |
| [MUN-02](<archive/ROADMAP-legacy.md#mun-02>) | — | Refazer | [ESC-05](<prompts/ESC-05.md>) | Fechar fluxos entre países e aplicar choques comuns uma única vez. | — |
| [MUN-03](<archive/ROADMAP-legacy.md#mun-03>) | — | Refazer | [ESC-06](<prompts/ESC-06.md>) | Sincronizar as escalas no mesmo instante lógico. | — |
| [MUN-04](<archive/ROADMAP-legacy.md#mun-04>) | — | Refazer | [ESC-06](<prompts/ESC-06.md>) | Preservar a identidade na mudança de foco até uma pessoa. | — |
| [MUN-05](<archive/ROADMAP-legacy.md#mun-05>) | — | Reaproveitar | [ESC-08](<prompts/ESC-08.md>) | Observar múltiplas histórias com controle de troca de escala. | — |
| [USO-01](<archive/ROADMAP-legacy.md#uso-01>) | — | Refazer | [LIB-01](<prompts/LIB-01.md>) | Estabilizar a API Rust e as garantias de compatibilidade. | — |
| [USO-02](<archive/ROADMAP-legacy.md#uso-02>) | — | Retirar | Fora | Deixar a integração com uma cena ou jogo para o consumidor. | — |
| [USO-03](<archive/ROADMAP-legacy.md#uso-03>) | — | Refazer | [LIB-02](<prompts/LIB-02.md>) | Admitir dados validados de regras sem execução de código externo. | — |
| [USO-04](<archive/ROADMAP-legacy.md#uso-04>) | — | Retirar | Fora | Deixar autoria e edição de histórias para ferramentas externas. | — |
| [USO-05](<archive/ROADMAP-legacy.md#uso-05>) | — | Reaproveitar | [LIB-03](<prompts/LIB-03.md>) | Comparar as projeções da mesma história em consumidores mínimos. | — |
| [ENT-01](<archive/ROADMAP-legacy.md#ent-01>) | #152 | Reaproveitar | [SAV-07](<prompts/SAV-07.md>) | Ensaiar cópia, isolamento e recuperação após migração recusada. | `40d48aa4061ae35634dd08783cafa0cc8bf596dc` |
| [ENT-02](<archive/ROADMAP-legacy.md#ent-02>) | — | Refazer | [LIB-04](<prompts/LIB-04.md>) | Delimitar acesso a arquivos, comandos e projeções privadas. | — |
| [ENT-03](<archive/ROADMAP-legacy.md#ent-03>) | — | Retirar | Fora | Transferir testes de interface e acessibilidade ao produto que a apresentar. | — |
| [ENT-04](<archive/ROADMAP-legacy.md#ent-04>) | — | Reaproveitar | [VEL-07](<prompts/VEL-07.md>) | Medir a resistência durante criação, consulta e recuperação repetidas. | — |
| [ENT-05](<archive/ROADMAP-legacy.md#ent-05>) | — | Refazer | [LIB-05](<prompts/LIB-05.md>) | Identificar a distribuição, as versões, licenças e os componentes exigidos. | — |
| [ENT-06](<archive/ROADMAP-legacy.md#ent-06>) | — | Reaproveitar | [LIB-08](<prompts/LIB-08.md>) | Conferir o parecer do artefato instalado contra a qualificação completa. | — |
