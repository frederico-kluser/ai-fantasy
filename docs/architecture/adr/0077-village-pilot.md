# ADR 0077 — Medir um ano em pares e congelar as metas antes da confirmação

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [VIL-03](<../../planning/prompts/VIL-03.md>),
  [BASE-03](<../../engineering/village-performance.md>),
  [plano](<../../engineering/village-pilot.md>) e
  [análise prévia](<../../engineering/village-pilot-analysis.md>)

## Contexto

O custo de um ano depende da fundação, dos turnos efetivamente vividos,
da agenda e das transações. A cena de conversa, a tela do observador e
o grupo fundador mantido por 50 anos deixam parte desse trabalho de fora.

## Decisão

1. Medir a carga anual com as regras de VIL-01, VIL-02, TEM-03, LAR-04,
   LAR-05, VID-06 e ECO-05. Usar perfis versionados, exposição real
   e a mesma chave nos dois braços de um par. Deixar relógio e inspeção
   fora do motor. Uma semente só vale para desenvolvimento ou confirmação.
2. Encerrar cada turno antes de publicar um estado. Comparar três cortes
   com a referência e os diários completos dos braços entre si. Guardar
   em [blocos de ARQ-03](<../../engineering/village-pilot-storage.md>) a
   entrada da fundação, o instantâneo e o incremento do diário. Uma cópia
   lida por outro processo deve reproduzir os 184 dias finais.
3. Usar quatro densidades, três tamanhos e cinco repetições. Preservar a
   contagem de falhas, os picos e os custos de diagnóstico, publicação,
   retomada e navegador em separado. Interromper o ensaio na primeira
   divergência. A segurança da máquina tem precedência sobre a coleta.
4. Registrar metas por perfil antes de abrir a reserva. O perfil USB do
   piloto identifica as limitações da máquina. Os prazos de R16 continuam
   hipóteses nos demais perfis até haver medições próprias.

## Consequências

Os turnos do piloto são dirigidos. A execução com crescimento, migração
e inovação cabe a [VIL-04](<../../planning/prompts/VIL-04.md>). A duração
da campanha e o custo de abrir uma revisão de dez anos exigem as medidas
de [VIL-05](<../../planning/prompts/VIL-05.md>). Não há inferência de cauda
com as cinco repetições. Preservar a versão e as evidências ao corrigir
um perfil. Um novo orçamento exige outro plano e outra reserva.

## Reversão

Suspender o coletor, preservar o último corte confirmado e abrir uma
correção com o menor caso divergente ou reverter o PR. Os arquivos de
campanhas existentes e os formatos de sessão permanecem intactos.
