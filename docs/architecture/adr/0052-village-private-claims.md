# ADR 0052 — Revisar crenças da vila por origem reconhecível

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [PSI-02](<../../planning/prompts/PSI-02.md>),
  [ADR 0028](<0028-private-claim-revision.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>) e
  [ADR 0051](<0051-village-private-episodes.md>)

## Contexto

Uma testemunha conta a dois irmãos que houve um pagamento. A notícia volta
por vários caminhos. Só um dos irmãos ouve a retratação. Para explicar
o que cada um acredita, precisamos distinguir quantas vezes ouviu a notícia,
quais origens reconheceu e o que ainda lembra. Até um identificador opaco da
raiz real poderia revelar que duas mensagens vieram da mesma testemunha.

## Decisão

1. O coordenador valida uma anotação versionada por recibo relevante de
   ARQ-01. Constrói o diagnóstico técnico com a raiz real, o autor e a
   classificação da declaração. Um equívoco, um rumor e uma mentira com
   as mesmas pistas produzem o mesmo apoio privado.
2. A memória de PSI-01 limita detalhes, reconhecimento do informante e
   atribuições que uma pessoa consegue transmitir. A decisão recebe
   apenas os votos, o resultado e o motivo da consulta ao próprio histórico.
3. A revisão dá um voto por origem reconhecível. Mantém o relato mais
   forte da mesma versão e registra quando outra versão a substitui.
   Ecos anônimos compatíveis formam no máximo um apoio incerto. Um morador
   conserva sua observação enquanto recorda os detalhes.
4. Aplicamos as correções no instante e na ordem dos recibos do destinatário.
   A retratação vinculada retira o apoio. Uma correção explícita também
   apresenta uma versão. A retirada da versão mais recente preserva a
   invalidação das anteriores. Um fato do arquivo nunca muda por essa via.
5. Usamos a calibração de apoio do ADR 0028 com o desgaste de PSI-01. O
   empate, a falta de apoio ou vantagem e o excesso de 16 blocos resultam
   em dúvida com motivo. A escolha de atos cabe aos consumidores.

## Consequências

Moradores podem discordar sem inconsistência no arquivo. O índice é
descartável. Reabrir o estado exige conservar o documento e as impressões
junto da revisão que contém os recibos. A reconstrução percorre o arquivo e
ordena as entregas. Cada consulta examina a proposição de um destinatário.
O agrupamento conservador pode subestimar testemunhos independentes quando
as pessoas desconhecem as origens. A confiança em pontos requer calibração
antes de qualquer interpretação probabilística.

## Alternativas consideradas

- Contar cada mensagem permitiria aumentar a confiança repetindo uma história.
- Usar a linhagem real na votação daria ao ouvinte uma pista que só o
  avaliador conhece.
- Trocar a versão original no arquivo alteraria a leitura de quem nunca
  recebeu a retratação e a reconstituição de instantes anteriores.

## Critérios de verificação e reversão

Os [testes da revisão](<../../engineering/village-claims.md>) cobrem a volta
da notícia, as fontes ocultas, o empate e a substituição de versões. O
[ensaio de E1](<../../evaluation/2026-12-22-psi-02-village-claims.md>) compara
os dois destinatários na execução contínua e na retomada. Para reverter,
preserve os documentos da revisão e retire a API e o índice derivados.
O formato do arquivo e os episódios anteriores continuam válidos.

## Referências

[Conhecimento privado](<../village.md#53-conhecimento-privado>) e
[estudos R07 e R14](<../../studies/AI-Fantasy-Pesquisa.md>).
