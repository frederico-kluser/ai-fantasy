# Orçamento e medições da vila

A [ficha de orçamento](<budget-sheet.json>) preserva as hipóteses de
[BASE-03](<../../../docs/engineering/village-performance.md>) e registra
nas 15 linhas o limite e a evidência de VIL-03. O
[relatório anual](<../../../docs/evaluation/2026-12-22-vil-03-village-pilot.md>)
distingue o perfil medido `m1-8c-16g-usb-v1` da referência `dev-8c-16g`
e do piso `portable-4c-8g`. Os dois últimos ainda dependem de verificação
em SSD identificado.

## Reproduzir o piloto

Na raiz, com Node 24 e o Chromium completo do Playwright, reservar um
diretório privado novo, limitar a concorrência a um trabalhador e usar
as [proteções de memória](<../../../docs/engineering/village-pilot.md>).
O controle usa uma fundação excluída. A captura completa inicia todas
as referências antes da cronometragem. Usar nomes novos a cada execução.

```bash
node scripts/eval/pilot-run.ts control
node scripts/eval/pilot-run.ts pilot > "$CAPTURA"
node scripts/eval/pilot-report.ts "$CAPTURA"
node scripts/eval/pilot-tables.ts "$CAPTURA"
```

O [plano registrado](<pilot-v1.json>) vincula a ordem, o perfil, a duração
e os limites. O relatório exige uma captura completa. Uma interrupção
exige preservar a saída parcial, seu custo e o restante do plano. A
[análise prévia](<../../../docs/engineering/village-pilot-analysis.md>)
fixou os pisos, tetos, multiplicadores e regras de parada.

O último comando emite a [distribuição](<pilot-distribution-v1.csv>) e os
[cortes](<pilot-cuts-v1.csv>) consecutivos. A primeira tabela usa ms,
exceto medidas com unidade no nome, `relative` em porcentagem,
`throughput` em MiB/s, `peak` e `deltaMiB` em MiB. A variância usa a
unidade ao quadrado. `off` e `plain` identificam o braço sem diagnóstico,
`on` e `traced` o braço com rastro. `june` acumula desde a fundação até
o dia 181 sem rastro. As duas publicações são incrementos. As duas
colunas de leitura da segunda tabela indicam bytes. A coluna `draw`
identifica o resultado obtido no endereço seguinte, sem consumir o sorteio.
As tabelas contêm somente agregados, contagens e compromissos sintéticos.

## Contratos e reserva de confirmação

- [village-performance.ts](<../../../scripts/eval/village-performance.ts>)
  mantém a ficha e os relatórios v1. Confere identidades, limites,
  datas civis e a inclusão de todas as tentativas, inclusive as censuradas.
- [pilot-evidence.ts](<../../../scripts/eval/pilot-evidence.ts>) confere
  as doze referências, aquecimentos, ordem, agenda, exposição, retomadas
  e custos antes de alimentar os cálculos.
- [pilot-reserve.ts](<../../../scripts/eval/pilot-reserve.ts>) gera
  somente os identificadores de VIL-05 e valida o registro temporal v2.
  A saída de `node scripts/eval/pilot-reserve.ts` tem a ordem completa
  e o SHA-256 indicado no [plano de reserva](<reservation-plan-v2.json>).
  Gerar as fundações correspondentes é acesso à reserva. Isso exige a
  revisão e o primeiro registro de abertura de VIL-05.

Os estados, rastros individuais e registros JSONL ficam fora do Git.
A reserva cobre duas fundações independentes e seis condições por
tamanho. Nenhuma execução do piloto conta como validação de 50 anos.

## Registro da revisão

A [ata de revisão](<reservation-review-v2.json>) registra o congelamento
às 09h33min57,727s UTC de 22/12/2026 e a conferência técnica independente
por outro agente às 09h38min16,062s UTC, antes de gerar qualquer população
reservada. O cálculo independente conferiu as 4.824 estatísticas das 804
séries, os 36 cortes em todas as repetições, 624 valores das tabelas,
os três orçamentos e os 60 identificadores públicos. A revisão abrange
a medição técnica de um ano. A avaliação humana continua separada.

Em VIL-05, primeiro confirmar a integração desses arquivos. Chamar
`verifyReservation` sobre a ata integrada. A função valida as três
assinaturas de documentos, os dias UTC da ficha e a ordem dos IDs.
O [protocolo](<../../../docs/engineering/village-performance.md#17-registro-de-vil-05>)
explica como registrar o acesso em via exclusiva e preservar qualquer
falha. A ata desta revisão nunca recebe o instante de abertura.

A [lista de assinaturas da coleta](<pilot-capture-v1.sha256>) corresponde à
revisão `5639048` da branch, anterior às melhorias no tratamento de falhas.
Na revisão final mudaram o documento de armazenamento, o coletor de pares,
a limpeza do arquivo e seu teste. A medição original permanece preservada.
A [nota sobre interrupções](<../../../docs/engineering/village-pilot-storage.md#interrupção-após-um-corte-publicado>)
explica o motivo e o tratamento dos índices já publicados.
