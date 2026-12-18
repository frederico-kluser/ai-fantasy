# Referências históricas e exemplos sintéticos

> **HIS-01 · 2026-12-18.** Pasta de apoio ao catálogo de
> [fontes históricas](<../../docs/engineering/historical-sources.md>), às hipóteses de
> [validação histórica](<../../docs/engineering/historical-validation.md>) (BASE-04) e à
> harmonização de HIS-02. Não há dados reais nesta pasta: só ponteiros documentais e um exemplo
> **sintético**. Nenhuma conclusão daqui vira regra ativa, parâmetro ou reserva.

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
5. **Conclusões fora das regras ativas.** Ajuste, validação e reserva seguem BASE-04 e só
   existem depois de suas tarefas próprias; este diretório não calibra, não valida e não fecha
   partições.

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

## 4. O que HIS-02 deve confirmar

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

O catálogo principal, os rótulos de permissão e a lista de exclusões com alternativas estão em
[fontes históricas](<../../docs/engineering/historical-sources.md>). As regras de partição e
reserva permanecem em [validação histórica](<../../docs/engineering/historical-validation.md>).
