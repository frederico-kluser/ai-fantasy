# Referências históricas e exemplos sintéticos

> **HIS-01 e HIS-02 · 2026-12-18.** Pasta de apoio ao catálogo de
> [fontes históricas](<../../docs/engineering/historical-sources.md>), às hipóteses de
> [validação histórica](<../../docs/engineering/historical-validation.md>) (BASE-04) e à
> [harmonização histórica](<../../docs/engineering/historical-harmonization.md>) (HIS-02).
> Não há dados reais nesta pasta: só ponteiros documentais, metadados e exemplos **sintéticos**.
> Nenhuma conclusão daqui vira regra ativa, parâmetro ou reserva.

## 1. Regras da pasta

1. **Sem microdados pessoais.** Nenhum registro individual, extrato licenciado, tabela restrita
   ou arquivo bruto de fonte histórica é versionado aqui. O catálogo registra metadados, licenças
   e limites; ele não redistribui dados de terceiros.
2. **Só exemplos sintéticos até o direito de uso estar confirmado.** Um artefato com números de
   fonte real só entra depois que HIS-02 confirmar licença, versão e forma de redistribuição no
   catálogo. Enquanto isso, o exemplo abaixo é inventado e serve apenas para testar formato.
3. **Procedência obrigatória.** Todo artefato futuro cita o ID da fonte (S-01 a S-10), a versão,
   a data de consulta, o rótulo de permissão (P1 a P7) e a transformação aplicada, como no
   catálogo.
4. **Origem e unidade preservadas.** Unidade de observação, denominador, cobertura, tipo de
   ausência e motivo de exclusão acompanham qualquer recorte, mesmo agregado.
5. **Conclusões fora das regras ativas.** Ajuste, validação e abertura de reserva seguem BASE-04
   e só existem depois de suas tarefas próprias; este diretório não calibra nem valida. O
   manifesto de HIS-02 declara partições e mantém as reservas lacradas.

## 2. Ponteiros por fonte

O catálogo completo, com definições, licenças e lacunas, está em
[docs/engineering/historical-sources.md](<../../docs/engineering/historical-sources.md>). Esta
tabela é um índice rápido; ela não autoriza mais do que o catálogo.

| ID | Fonte e versão | Permissão | O que pode ficar nesta pasta |
| --- | --- | --- | --- |
| **S-01** | Inventários de Iguape e Xiririca, 1800–1880 (artigo de 2013) | P5 | Método, citação e exemplos sintéticos; nenhum registro individual |
| **S-02** | Pop-72, censo de 1872 (NPHED/UFMG via Base dos Dados) | P4 | Metadados, ponteiro e agregado público; licença por tabela a verificar |
| **S-03** | IPUMS International, amostras brasileiras 1960–2010 | P3 | Ponteiro e agregados licenciados; nenhum microdado |
| **S-04** | Human Mortality Database, Suécia 1751–2025 e Chile 1992–2024 | P1/P6 | Ponteiro, estimativas com atribuição e data; dados de entrada não |
| **S-05** | IBGE, Estatísticas do Registro Civil | P4 | Metadados e agregados públicos; termos por tabela a verificar |
| **S-06** | IBGE, PNAD Contínua, Outras formas de trabalho 2022 | P4 | Metadados e agregados públicos; sem microdados |
| **S-07** | MTE, RAIS 2024 | P4 | Metadados e agregados públicos; licença por recurso a verificar |
| **S-08** | Maddison Project Database 2023 | P1 | Ponteiro e agregados citados; CC BY 4.0 com atribuição |
| **S-09** | UCDP/PRIO 26.1 e demais bases UCDP | P1 | Ponteiro, versão e agregados citados; CC BY 4.0 |
| **S-10** | Seshat Polaris-2026 e Equinox-2020 | P2/P7 | Metadados e ponteiro do release; derivado só na mesma licença; privados não |

## 3. Exemplo sintético

O exemplo abaixo foi inventado para HIS-01. Nenhuma pessoa, vila, domicílio, número ou licença
corresponde a uma fonte real. Ele testa apenas os campos que um artefato futuro deve declarar.

| Campo | Valor sintético |
| --- | --- |
| **Fonte e versão** | `S-99 · Fonte sintética HIS-01`, versão `0` (exemplo) |
| **Permissão** | `P-EXEMPLO` — domínio público sintético, criado para este documento |
| **Sociedade e época** | Vila fictícia de Nenhures, ano fictício de 1900 |
| **Unidade de observação** | Pessoa fictícia |
| **Denominador** | 20 pessoas fictícias |
| **Variável** | `SINT-01 · Ocupação declarada`, em categoria fictícia |
| **Valor** | 7 pessoas na categoria "ofício inventado" (dado sintético) |
| **Cobertura e ausência** | Duas ruas fictícias; três pessoas sem ocupação declarada, tratadas como lacuna, não como zero |
| **Incerteza** | Exemplo ilustrativo; não é estimativa nem observação |
| **Uso permitido** | Testar o formato do manifesto de HIS-02; não usar como evidência, não calibrar, não citar como história |

## 4. Manifesto de harmonização (HIS-02)

O [manifesto de harmonização](<harmonization.json>) é a forma legível por máquina da
[especificação HIS-02](<../../docs/engineering/historical-harmonization.md>): períodos, faixas
etárias, categorias de trabalho, uma máscara para cada uma das 43 variáveis, partições de três
blocos de escala e exemplos marcados `synthetic: true`. Ele declara `activeRules: false` e
`calibration: "not-run"`; cada bloco tem a própria reserva selada.

Os conversores versionados vivem em
[scripts/eval/history-convert.ts](<../../scripts/eval/history-convert.ts>), os esquemas em
[history-model.ts](<../../scripts/eval/history-model.ts>) e a validação de partições em
[history-validate.ts](<../../scripts/eval/history-validate.ts>). Nenhum deles usa rede, relógio,
chave ou IA. Para repetir os testes sintéticos na raiz do projeto:

```bash
npx vitest run scripts/eval/history-harmonization.test.ts
```

Os exemplos do manifesto são inventados e servem para testar recusa e proveniência: lacuna
contra zero observado, moedas incomparáveis, deflator sintético, dois nomes da mesma região e
categoria incompatível. A verificação da rodada está em
[2026-12-18-historical-harmonization.md](<../../docs/evaluation/2026-12-18-historical-harmonization.md>).

## 5. Pendências de licença e versão

- A licença do recurso concreto de Pop-72, IBGE e RAIS, repetindo os termos da fonte na data do
  uso; o status atual é "a verificar".
- A versão e a data do extrato IPUMS, das tabelas HMD, do release UCDP, do arquivo Maddison e do
  commit ou hash do release Seshat.
- A disponibilidade, o corte etário e a definição de cada variável por amostra ou release, em
  especial tenencia, horas e variáveis da Seshat.
- A conformidade de qualquer derivado CC BY-SA 4.0 da Seshat com a licença e com a separação
  entre código MIT e dados.
- Que nenhum microdado pessoal, tabela restrita ou dado privado entrou no repositório ou em
  treino sem autorização específica.

Em HIS-02 nenhum recurso real foi baixado nem usado: os status "a verificar" de Pop-72, IBGE e
RAIS e as versões a fixar de IPUMS, HMD, UCDP e Seshat continuam pendentes no ponto de uso. O
manifesto registra os rótulos P1 a P7 e as restrições de HIS-01, sem afirmar permissão nova.

O catálogo principal, os rótulos de permissão e a lista de exclusões com alternativas estão em
[fontes históricas](<../../docs/engineering/historical-sources.md>). As regras de partição e
reserva permanecem em [validação histórica](<../../docs/engineering/historical-validation.md>) e
em [harmonização histórica](<../../docs/engineering/historical-harmonization.md>).
