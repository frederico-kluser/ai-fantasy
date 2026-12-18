# Fontes históricas, licenças e lacunas

> **HIS-01 · 2026-12-18.** Catálogo das referências históricas candidatas vindas de R12,
> com versão, origem, cobertura, unidade de observação, denominador, incerteza, direito de uso,
> termos de redistribuição, populações omitidas e exclusões. O contrato observável está em
> [vila](<../architecture/village.md>); as hipóteses e os controles pré-registrados, em
> [validação histórica](<historical-validation.md>) (BASE-04, 2026-12-18); os dados harmonizados
> e as máscaras, em HIS-02. Este documento **não copia microdados pessoais**, não harmoniza
> séries, não calibra parâmetros e não altera regras ativas.

R04, R09, R10, R12 e R15 remetem às seções do [estudo da pesquisa](<../studies/AI-Fantasy-Pesquisa.md>).
A lista de fontes de R12 foi conferida em 2026-12-18; a conferência de termos, cobertura e versão
de cada uma está registrada em §3 e §4. Qualquer conclusão histórica e qualquer parâmetro
continuam fora das regras ativas até uma proposta separada de calibração (HIS-04, HIS-05 e
[PES-01](<../planning/prompts/PES-01.md>)).

## 1. Escopo, método e limites

### 1.1 O que este documento fixa

1. **Ficha de cada fonte** (S-01 a S-10): origem, versão, sociedade e época, cobertura, unidade de
   observação, variáveis, incerteza, direito de uso, termos de redistribuição, decisão e
   populações omitidas.
2. **Catálogo de variáveis** (§4): procedência, definição, unidade, denominador, cobertura,
   incerteza e uso permitido de cada variável ou família de variáveis.
3. **Regimes de licença e redistribuição** (§2): o que pode ser citado, usado como agregado,
   derivado, redistribuído ou apenas apontado.
4. **Lacunas e fronteiras** (§5): cobertura por sociedade e época, "ano sem censo", limite
   geográfico alterado e séries restritas ou sub-representadas.
5. **Populações omitidas, exclusões e alternativas** (§6).
6. **Casos da lista de testes** (§7), com a seção que resolve cada um.

### 1.2 O que não faz e o que preserva

- **Não copia dados**: nenhum microdado pessoal, arquivo bruto, tabela de fonte restrita ou
  registro individual entra no repositório. O que fica aqui são metadados, ponteiros
  documentais, agregados já publicados e exemplos sintéticos. O material de apoio está em
  [eval/history/README.md](<../../eval/history/README.md>).
- **Não harmoniza séries**: períodos, deflatores, faixas etárias, categorias e máscaras de
  observação pertencem a HIS-02.
- **Não constrói réplicas nem controles** (HIS-03), **não calibra** (HIS-04), **não abre
  reserva e não valida** (HIS-05).
- **Não usa narrador**: a comparação histórica trabalha com documentos, fatos e séries; não
  depende de Decision 2 nem de modelo de texto.
- **Não altera** as regras D-09 a D-21 da conversa, as decisões D-36 a D-43, os formatos
  versionados, os artefatos de `eval/` (cenas, ouro e coortes), as campanhas publicadas nem a
  rubrica humana.
- **Não transforma referência em parâmetro**: uma fonte catalogada não é uma calibração, uma
  hipótese sustentada não identifica um mecanismo e nenhuma conclusão deste documento entra nas
  regras ativas. O sinal de bloqueio e a retomada de HIS-01 são os de BASE-04 §4.4: sem base
  para redistribuir ou interpretar uma série, usa-se apontador documental ou referência
  permitida, registra-se a lacuna e mantém-se a hipótese inconclusiva.
- **Preserva a reserva**: as partições de ajuste, validação e reserva e a separação de dados de
  BASE-04 §2.1 permanecem intactas. Este catálogo não consultou resultado da vila, que ainda
  não existe.

### 1.3 Data, versões e releitura

A consulta às páginas e documentos externos ocorreu em **2026-12-18**. Onde a versão ou o
recurso não tem número fixo (páginas institucionais, API, amostras IPUMS, tabelas do IBGE e da
RAIS), o catálogo registra a data, o endereço ou o DOI e manda fixar a versão específica em
HIS-02. Termos de uso e páginas externas mudam: uma permissão verificada nesta data não é
permissão perpétua nem se estende a derivados, pesos ou recortes que a fonte não licenciou.
HIS-02 deve repetir a conferência no ponto de uso e registrar a resposta.

As páginas oficiais do IBGE responderam `HTTP 403` ao acesso automatizado em 2026-12-18; o
conteúdo do Registro Civil e da PNAD Contínua aqui catalogado vem de R12 e das publicações
oficiais citadas, com a conferência de termos marcada como pendente. O mesmo vale para
licenças por tabela ou recurso (Pop-72 via Base dos Dados, IBGE e RAIS): o catálogo registra o
que foi possível confirmar, não supõe permissão e mantém o status "a verificar" (§2.1).

### 1.4 Tipos de afirmação

A separação pedida pelo roteiro vale para todo o documento. Uma linha de metadados é uma
observação sobre a fonte; uma explicação do padrão é hipótese; um uso narrativo é ideia de jogo;
uma decisão de escopo é escolha do produto.

| Tipo | O que é | Exemplo neste documento |
| --- | --- | --- |
| **Observação histórica (OBS)** | O que a fonte consultada documenta ou registra, inclusive metadados de versão, cobertura e categoria. | A Pop-72 corrigida reproduz 9.930.478 pessoas, das quais 1.510.806 escravizadas; o quadro de amostras do IPUMS registra a exclusão de 11 estados do Norte em 1960; a UCDP exige 25 mortes relacionadas a batalha por ano civil em uma díade para classificar um conflito como ativo. |
| **Aproximação (APROX)** | Indicador derivado, estimado ou modelado que depende de método e pressupostos. | Estimativa de sub-registro do Registro Civil desde 2015; tábuas de vida e exposição da HMD; PIB por habitante da MPD; Gini normalizado para riqueza líquida negativa. |
| **Hipótese (HIP)** | Explicação plausível, ainda não testada; pode ter rivais compatíveis. | A diferença entre vínculos formais e pessoas ocupadas cresce com a informalidade; um crescimento aparente pode vir da cobertura do registro. Nenhuma delas é afirmada como resultado. |
| **Ideia de jogo (JOGO)** | Proposta de uso em cenário ou mecânica, sem implementação. | Reservar um período sem censo para uma campanha de HIS-05; usar a lacuna de um ano sem censo como restrição narrativa. Nada é implementado aqui. |
| **Escolha do produto (PROD)** | Decisão de escopo, licença ou uso já tomada pelo maintainer, pelo ROADMAP ou por BASE-04. | HIS-01 só cataloga; fontes nacionais servem a ordem de grandeza e não identificam mecanismo de vila; conclusões ficam fora das regras ativas até proposta separada de calibração. |

Nenhuma hipótese deste catálogo é tratada como observação. Onde uma linha mistura as duas
coisas, o tipo aparece no texto ("hipótese", "aproximação", "escolha"). O detalhamento de
explicações rivais e das medidas que as separam continua em BASE-04; HIS-01 não escolhe entre
elas.

### 1.5 Evidência, sobreajuste e reserva

O objetivo do roteiro inclui distinguir explicações plausíveis de resultados ajustados ao
próprio conjunto de exemplos. Este catálogo contribui de três formas:

1. **Fixa a fonte antes do resultado**: versão, cobertura, unidade, denominador e uso permitido
   são registrados sem consultar resultado da vila, que não existe. Trocar a fonte, a versão ou
   o recorte depois de ver o ajuste é uma mudança de desenho, não um detalhe de coleta.
2. **Impede confundir ajuste com confirmação**: as hipóteses já foram pré-registradas em BASE-04;
   HIS-04 fixa pesos e diferenças substantivas antes da reserva, e HIS-05 abre a reserva uma única
   vez. Um par fonte-hipótese que fecha bem no ajuste não se torna confirmação por isso. Se duas
   explicações compatíveis produzem a mesma previsão, o resultado é "mecanismo indeterminado".
3. **Impede tratar a mesma amostra como várias provas**: uma região, uma difusão de fonte, uma
   edição ou um derivado da mesma amostra ficam no mesmo bloco; o mesmo choque visto em duas
   séries é um único bloco. O número efetivo de casos não cresce com o número de linhas do
   arquivo (BASE-04 §2.1 e R12).

Uma fonte catalogada não garante que a hipótese seja testável: ela pode falhar em cobertura,
denominador, identificação ou licença. Nesses casos, a célula é **fora do universo** ou
**inconclusiva**; a falta não vira zero nem refutação (BASE-04 §4.2 e §4.3).

## 2. Direitos de uso e redistribuição

### 2.1 Rótulos de permissão

Os rótulos abaixo aparecem nas fichas de fonte e nas linhas do catálogo. Eles descrevem o que
foi confirmado em 2026-12-18; a coordenação de versão e a conferência final ficam com HIS-02.

| Rótulo | Fontes | O que permite | O que não permite |
| --- | --- | --- | --- |
| **P1 · CC BY 4.0 nos dados** | Maddison Project Database 2023; estimativas HMD; UCDP/PRIO 26.1 e demais bases UCDP | Compartilhar e adaptar, inclusive comercialmente, com atribuição, link da licença, indicação de mudanças e citação das obras exigidas. Registrar versão, data e recorte. | Omitir atribuição ou citação; atribuir à fonte licença que ela não deu; tratar dados de entrada ou itens sob outra licença como se fossem CC BY 4.0. |
| **P2 · CC BY-SA 4.0 nos dados públicos** | Seshat (Polaris-2026, Equinox-2020) | Compartilhar e adaptar os dados públicos, inclusive comercialmente, com atribuição, link, indicação de mudanças e **mesma licença** para derivados. Exige conta para baixar CSV/JSON. | Copiar dados privados; distribuir derivado com licença incompatível; supor que a licença MIT do repositório de código resolve os direitos da planilha; remover atribuição. |
| **P3 · Licença individual, sem redistribuição** | IPUMS International (amostras brasileiras 1960–2010) | Pesquisa acadêmica e ensino, com licença individual aprovada, ações de segurança, confidencialidade e citação; publicar resultados de pesquisa não identificáveis. | Redistribuir microdados, usar comercialmente, usar para genealogia, tentar identificar pessoas, guardar microdados sem segurança ou colocar extratos no repositório ou em treino sem autorização específica. |
| **P4 · Agregados e metadados públicos, termos por tabela ou recurso** | Pop-72 via Base dos Dados; IBGE (Registro Civil e PNAD Contínua); MTE (RAIS 2024) | Consultar metadados e agregados públicos, citar fonte e versão, guardar os metadados; usar agregados em tabelas permitidas, reexaminando os termos do recurso escolhido. | Redistribuir arquivos brutos ou microdados pessoais; presumir licença única para todo o portal; usar tabela sem verificar seus termos e sua versão; extrair microdados pessoais. |
| **P5 · Referência documental, sem dados redistribuíveis** | Inventários post mortem de Iguape e Xiririca; artigo de Valentin, Motta e Costa (2013) | Ler o artigo em acesso aberto, citar método, agregados e DOI; usar exemplos sintéticos para testar formato. O artigo está sob CC BY 4.0 segundo a política do periódico. | Tratar o artigo como conjunto de dados público; copiar registros individuais ou tabelas de inventários; usar dados individuais sem base documental própria e sem licença; generalizar a seleção de inventariados para a população viva. |
| **P6 · Dados de entrada restritos** | "Input data" da HMD (contagens e séries originais de provedores) | Consultar na página da HMD conforme registro e licença do provedor; citar a HMD e registrar a data. | Republicar, redistribuir ou usar comercialmente os dados de entrada sem permissão explícita do provedor; tratá-los como CC BY 4.0. |
| **P7 · Dados privados, não públicos** | Dados privados da Seshat (em revisão ou limpeza) | Nada além de visualização permitida na interface, se houver; não é fonte utilizável nesta tarefa. | Baixar, compartilhar, publicar ou usar em análise derivada; citar como dado público. |

### 2.2 Regras para o repositório

1. **Nenhum microdado pessoal** entra no repositório, em `docs/`, `eval/history/`, em fixtures,
   em treino ou em relatório. O que entra é metadata, ponteiro documental, agregado já publicado
   e exemplo sintético.
2. **Licença de documentação não licencia dados.** A licença MIT do AI Fantasy cobre o código do
   projeto; não relicense dados de terceiros. A licença MIT do repositório que hospeda a planilha
   da Seshat não resolve sozinha os direitos dos dados (R12), e a HMD distingue suas estimativas
   dos dados de entrada de cada provedor.
3. **Preferir o ponteiro ao arquivo.** Mesmo quando a licença permite redistribuir (P1, P2), o
   padrão do repositório é guardar versão, data, URL/DOI, citação e o recorte descrito, e não uma
   cópia do arquivo. Um agregado só é incorporado quando for necessário, tiver licença
   compatível e trouxer origem, versão e citação.
4. **CC BY-SA 4.0**: se um derivado da Seshat for incorporado ou adaptado, ele precisa ser
   distribuído na mesma licença, com atribuição, link e indicação de mudanças. O catálogo não
   copia a planilha; HIS-02 decide se um derivado precisa ficar em área com licença própria.
5. **Licenças individuais**: IPUMS e dados de entrada HMD não são reproduzidos no repositório.
   Quem tem licença individual pode gerar resultados agregados conforme os termos e citá-los;
   isso não autoriza colocar o microdado no git nem redistribuir o extrato.
6. **Termos por tabela/recurso**: Pop-72 (via Base dos Dados), IBGE e RAIS ficam com status
   "a verificar" até HIS-02 confirmar a licença do recurso concreto. Até lá, só metadados,
   citações e agregados públicos; nenhum arquivo bruto é copiado.
7. **Mudança de termos**: registro datado e motivação; a versão anterior do catálogo permanece no
   histórico. Se a nova condição impedir um uso anterior, a linha ganha uma nota que restringe o
   uso e aponta a alternativa; não se reescreve a fonte em silêncio.

## 3. Fontes catalogadas

As fichas seguem a ordem pedida pelo roteiro: inventário, população e trabalho primeiro; depois
economia, política e instituições. A ordem não é uma hierarquia de qualidade. Cada ficha aponta
as variáveis do §4.

### 3.1 S-01 · Inventários post mortem de Iguape e Xiririca

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Valentin, Motta e Costa (2013), "Distribuição e concentração da riqueza com base em inventários post mortem na presença de casos de riqueza líquida negativa", *História (São Paulo)* 32(2): 139–162, DOI [10.1590/S0101-90742013000200008](<https://doi.org/10.1590/S0101-90742013000200008>). Acesso aberto; a política do periódico declara CC BY 4.0. Não há conjunto de dados público anunciado no artigo. |
| **Sociedade e época** | Iguape e Xiririca, Vale do Ribeira paulista, 1800–1880. |
| **Cobertura** | 678 inventários abertos entre 1800 e 1880 nas duas localidades; a unidade de observação é o espólio do falecido inventariado, não a população viva nem todos os falecidos. O artigo relata que a dedução de dívidas passivas reposiciona 64% dos patrimônios e que cerca de 10% ficam com riqueza líquida negativa. |
| **Unidade de observação** | Espólio ou indivíduo inventariado; bens e dívidas como itens do espólio. |
| **Variáveis catalogadas** | INV-01 a INV-05 e a categoria excluída INV-EX1. |
| **Incerteza e limites** | Seleção de falecidos com inventário e bens; valores em libras da época, sem deflator; avaliações e dívidas conforme o processo; pessoas escravizadas arroladas como bens, categoria incompatível com riqueza; a seleção é documental e não representa a população viva. O artigo propõe um Gini normalizado para incluir valores negativos (Chen et al., 1982); excluir os casos negativos mudaria a distribuição. |
| **Direitos e redistribuição** | P5. Artigo em acesso aberto CC BY 4.0 conforme o periódico; os inventários originais não são um conjunto de dados aberto. Usar citação, agregados publicados e método; não copiar registros individuais. |
| **Decisão** | Incluir como referência documental para H-A1 e H-A2; não usar como denominador populacional nem para trajetórias; excluir a categoria de pessoas escravizadas do patrimônio e reportá-la à parte; usar exemplo sintético até haver base documental própria para qualquer dado individual. |
| **Populações omitidas** | Falecidos sem bens ou sem inventário; pessoas sem título ou terra; mulheres fora da titularidade; pessoas escravizadas registradas como propriedade; ver §6.1. |

### 3.2 S-02 · Pop-72 — Recenseamento Geral do Império do Brasil de 1872

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Núcleo de Pesquisa em História Econômica e Demográfica (NPHED) do Cedeplar/UFMG; base Pop-72, distribuída via [Base dos Dados](<https://basedosdados.org/dataset/1eeb071e-cfe0-4a32-a664-8e86fcb49971>). Arquivo de referência `Pop-1872-Brasil_versao1_0` (Access; última modificação na origem em 2017-06-18, segundo o [README do pacote](<https://github.com/basedosdados/pipelines/blob/main/models/br_ufmg_censo_demografico_1872/README.md>)); 58 tabelas em três níveis geográficos (paróquia, município e província) mais tabelas de consulta. |
| **Sociedade e época** | Império do Brasil; censo com data de referência em **1 de agosto de 1872**; 21 províncias, 1.440 paróquias com dados entre 1.473 listadas e 636 municípios com dados entre 642. |
| **Cobertura** | População por sexo, condição (livre/escravizada), cor, estado civil, nacionalidade, religião, alfabetização e deficiência; população presente, ausente e transitória; faixas etárias; origem por província para nascidos no Brasil e por nacionalidade para estrangeiros; ocupação; fogos, domicílios habitados e não habitados. É uma fotografia censitária, sem séries anuais e sem ligação de indivíduos. |
| **Unidade de observação** | Pessoa, fogo/domicílio e tabela agregada por geografia, conforme o quadro; os dados distribuídos são tabulações, não microdados individuais. |
| **Variáveis catalogadas** | POP-01 a POP-07. Outras dimensões disponíveis na base (religião, alfabetização, deficiência, trânsito) entram apenas como cobertura documental; não são catalogadas como variáveis de hipótese nesta tarefa. |
| **Versões e incerteza** | Cada quadro existe em `_original` (como impresso em 1872) e `_corrigido` (correções aritméticas do NPHED). A versão corrigida reproduz 9.930.478 pessoas, das quais 1.510.806 escravizadas; a original soma 9.952.948 e contém 367 linhas paroquiais em que `total_livres + total_escravizados` diverge do total, conforme o relatório crítico do NPHED citado pelo pacote. Duas tabelas só existem na forma corrigida (`populacao_total_idade` e `resumo_geral`). As categorias são as da época; os códigos geográficos são Pop-72, sem ponte para a malha municipal atual. |
| **Direitos e redistribuição** | P4. A Base dos Dados declara que os direitos dos dados são de terceiros e ficam sujeitos às políticas de cada fonte; a licença por tabela na origem não foi confirmada em 2026-12-18. Até a confirmação, usar metadados, citação e agregados públicos; não redistribuir arquivos ou tabelas; não copiar microdados. |
| **Decisão** | Incluir para população, domicílios, origem e ocupação de 1872, com as versões original e corrigida tratadas como versões distintas e explicitadas. Não usar como trajetória, não preencher anos sem censo e não ligar os códigos de 1872 à malha atual sem tabela de correspondência documentada. |
| **Populações omitidas** | As 33 paróquias listadas sem dados e os 6 municípios sem paróquia; moradores fora das paróquias cobertas; ausentes e transitórios têm tabelas próprias e não se confundem com residentes; ver §6.1. |

### 3.3 S-03 · IPUMS International — amostras brasileiras (1960–2010)

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | IPUMS International, University of Minnesota, em acordo com o IBGE; [quadro de amostras](<https://international.ipums.org/international-action/sample_details>) consultado em 2026-12-18. Amostras brasileiras: 1960, 1970, 1980, 1991, 2000 e 2010; não há amostra de 2022 no quadro consultado. Fixar em HIS-02 a versão e a data do extrato individualmente licenciado. |
| **Sociedade e época** | Brasil; datas de referência: 1/9/1960, 1/9/1970, 1/9/1980, 1/9/1991, 1/8/2000 e 1/8/2010. Frações amostrais: 20% (1960), 25% (1970 e 1980) e 10% (1991, 2000 e 2010). 1960 não tem pesos; as rodadas de 1970 em diante têm pesos; 1960 e 1970 usam os dois conceitos (de jure e de facto), as rodadas de 1980–2010 são de jure. A menor geografia passa de estado (1960 e 1970) a município (1980–2010). |
| **Cobertura** | Pessoas, domicílios e unidades domésticas; estrutura domiciliar, idade, sexo, estado civil, ocupação, tenencia e naturalidade/residência conforme a pergunta de cada censo. A amostra de 1960 exclui **11 estados do Norte**; a de 1970 não traz essa exclusão. |
| **Unidade de observação** | Pessoa, domicílio e unidade domiciliar, conforme a tabela; a amostra observa domicílios no dia do censo. |
| **Variáveis catalogadas** | POP-08 a POP-12. Disponibilidade exata de cada variável em cada rodada, cortes etários e mudança de categorias devem ser confirmados no catálogo de variáveis da amostra antes do uso em HIS-02; "horas" só existe se a pergunta daquele censo existir e for confirmada. |
| **Incerteza e limites** | Amostragem com pesos a partir de 1970; 1960 sem pesos e com 11 estados excluídos; a menor geografia e as categorias mudam entre rodadas; o questionário não garante a variável em todos os anos; é uma fotografia censitária, sem painel. A licença limita o uso a pesquisa e ensino e proíbe redistribuição e uso comercial ordinário. |
| **Direitos e redistribuição** | P3. Licença individual aprovada; cada membro da equipe precisa de licença; microdados não podem ser redistribuídos, usados comercialmente, usados para genealogia nem tentar identificar pessoas; devem ter segurança e ser destruídos se não houver garantia. O repositório guarda apenas ponteiros; resultados agregados publicados devem citar IPUMS e o IBGE. |
| **Decisão** | Incluir como candidata para estrutura domiciliar, tenencia, ocupação, migração e composição etária; nenhum microdado entra no repositório ou em treino. Usar 1960 apenas no universo comum; não comparar o Norte em 1960; não chamar ausência de pergunta de horas de "zero". |
| **Populações omitidas** | 11 estados do Norte em 1960; amostras de década em década, não anuais; pessoas fora do universo de cada pergunta; temporários e outras categorias conforme a documentação da amostra; ver §6.1. |

### 3.4 S-04 · Human Mortality Database (HMD)

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Human Mortality Database (HMD), projeto do Max Planck Institute for Demographic Research, University of California, Berkeley e Institut national d'études démographiques; [disponibilidade de dados](<https://mortality.org/Data/DataAvailability>) e [acordo de uso](<https://mortality.org/Data/UserAgreement>) consultados em 2026-12-18. A base é atualizada periodicamente; registrar a data de download. |
| **Sociedade e época** | Suécia: tábuas de período de 1751 a 2025 e de coorte de 1751 a 1934; Chile: tábuas de período de 1992 a 2024 e sem tábuas de coorte no quadro consultado; **Brasil ausente** da tabela de disponibilidade. |
| **Cobertura** | Exposição ao risco, taxas de mortalidade por idade/sexo (todas as causas e por causa quando disponível) e tábuas de vida (período e coorte onde disponível); lacunas de período são declaradas na fonte (por exemplo, Bélgica 1914–1918). |
| **Unidade de observação** | Pessoa-ano de exposição, óbito (quando a fonte o publica), taxa por pessoa-ano e tábua por idade/sexo/ano ou coorte. |
| **Variáveis catalogadas** | POP-13 a POP-15. Dados de entrada originais de cada provedor são tratados em §6.2 (P6), não como variáveis CC BY 4.0. |
| **Incerteza e limites** | Exposição, taxas e tábuas são estimativas da HMD (APROX), revisadas periodicamente; a cobertura por país e período é desigual; a qualidade do registro depende do provedor; tabelas de causa e de coorte não existem para todos os países. A HMD é referência de método e cálculo, não nível a transferir ao Brasil (R12). |
| **Direitos e redistribuição** | P1 para as estimativas da HMD: CC BY 4.0, com atribuição e citação da HMD, registro da data; a HMD pede preferir o link e não passar cópias. P6 para os dados de entrada: ficam sob a licença de distribuição de cada provedor e não podem ser republicados nem usados comercialmente sem permissão. |
| **Decisão** | Incluir como referência de cálculo e método (Suécia e Chile); usar o Brasil como fora do universo de nível; não transferir nível estrangeiro para a vila nem para o Brasil; não redistribuir dados de entrada. |
| **Populações omitidas** | Brasil ausente; anos e países fora da tabela; populações não cobertas pelo registro dos provedores; ver §6.1. |

### 3.5 S-05 · IBGE — Estatísticas do Registro Civil

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Instituto Brasileiro de Geografia e Estatística (IBGE), [Estatísticas do Registro Civil](<https://www.ibge.gov.br/estatisticas/sociais/populacao/9110-estatisticas-do-registro-civil.html>). A página oficial não respondeu ao acesso automatizado em 2026-12-18; o catálogo se apoia em R12 e nas publicações oficiais citadas, em especial o modelo de sub-registro dos eventos vitais desde 2015. Fixar em HIS-02 a edição, a tabela e os termos. |
| **Sociedade e época** | Brasil; série anual de eventos vitais, com registros por município e unidade da federação; a data de ocorrência e a data de registro são distintas. |
| **Cobertura** | Nascidos vivos, óbitos e casamentos registrados, com totais por ano e geografia e características das tabelas publicadas; estimativas de sub-registro/cobertura desde 2015. A fonte não observa domicílio, renda, ocupação ou tenencia. |
| **Unidade de observação** | Evento (nascimento vivo, óbito, casamento) e pessoa-ano denormalizada na taxa; o registro é contado no cartório e atribuído à data de ocorrência. |
| **Variáveis catalogadas** | POP-16 a POP-19. |
| **Incerteza e limites** | Sub-registro concentrado em anos, regiões e grupos; registro tardio; data de registro diferente da data de ocorrência; revisões e modelos de correção; as estimativas de sub-registro são aproximações, não contagens observadas. A cobertura anual não substitui o censo para população, domicílio ou ocupação. |
| **Direitos e redistribuição** | P4. Agregados públicos e metadados; os termos de cada tabela devem ser revistos; não extrair nem redistribuir microdados pessoais; guardar metadados e versão. |
| **Decisão** | Incluir para eventos vitais anuais; não projetar taxas de 2015–2024 em 1872 (BASE-04 §3.7); separar ocorrência de registro; não usar como fonte de domicílio ou de horas. |
| **Populações omitidas** | Nascimentos e óbitos não registrados, sobretudo em áreas rurais, pobres e de parto tardio; mortes fora do domicílio; eventos de pessoas não alcançadas pelo registro; ver §6.1. |

### 3.6 S-06 · IBGE — PNAD Contínua, Outras formas de trabalho 2022

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | IBGE, Pesquisa Nacional por Amostra de Domicílios Contínua, módulo "Outras formas de trabalho", edição de 2022 (edição 37526, quinta visita); página oficial não respondeu ao acesso automatizado em 2026-12-18. O IBGE informa que o módulo foi realizado em 2016–2019 e em 2022; este catálogo foca a edição de 2022 citada em R12 e registra as demais como candidatas a verificar em HIS-02. |
| **Sociedade e época** | Brasil, região e unidades da federação; pessoas de 14 anos ou mais; semana de referência de 2022. |
| **Cobertura** | Realização e horas semanais de afazeres domésticos, cuidado de pessoas, produção para o próprio consumo e trabalho voluntário; a divulgação de 2022 também apresenta horas efetivamente trabalhadas em todos os trabalhos, por sexo e situação de ocupação. Atividades não são classificadas como ocupação pela pesquisa, conforme a 19ª CIET/OIT citada pelo IBGE. |
| **Unidade de observação** | Pessoa de 14 anos ou mais e domicílio; horas por semana de referência. |
| **Variáveis catalogadas** | WORK-01 a WORK-05. |
| **Incerteza e limites** | Declaração das pessoas, com proxy frequente; módulo anual em 2016–2019 e 2022, não série contínua; universo de 14 anos ou mais; a classificação de atividades exclui cuidado e autoconsumo da ocupação; sem choque documentado, a comparação é transversal; não há horas de trabalho doméstico em 1872 ou 1960 na base. |
| **Direitos e redistribuição** | P4. Agregados públicos e metadados; verificar termos de cada tabela; não extrair microdados pessoais; guardar edição, tabela e versão. |
| **Decisão** | Incluir para a distribuição de trabalho pago e não pago em 2022 e para as horas semanais; usar apenas em células com sobreposição e a mesma máscara; não projetar em 1872; não usar como resposta causal sem choque documentado em janela pré/pós. |
| **Populações omitidas** | Pessoas abaixo de 14 anos; não residentes em domicílios particulares, quando a documentação os excluir (verificar); respondente proxy; ver §6.1. |

### 3.7 S-07 · MTE — RAIS 2024

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Ministério do Trabalho e Emprego (MTE), Relação Anual de Informações Sociais, ano-base 2024; [guia de divulgação](<https://www.gov.br/trabalho-e-emprego/pt-br/assuntos/estatisticas-trabalho/rais/rais-2024/rais-2024-1/apresentacao-rais-2024-complementar.pdf>) consultado em 2026-12-18. As tabelas trazem dados de 2023 e 2024; a declaração é obrigatória para estabelecimentos públicos e privados, conforme o sumário executivo da RAIS 2024. A RAIS usa vínculo, e a mesma pessoa pode ter vários vínculos (R12 cita o guia p. 3 e o apêndice A, p. 174). |
| **Sociedade e época** | Brasil; ano-base 2024, com tabelas comparativas de 2023; desagregação por setor, grandes regiões, unidades da federação, municípios e características individuais. |
| **Cobertura** | Estoque de vínculos formais e remuneração; trabalho formal, inclusive setor público, conforme a declaração; não cobre trabalho informal, cuidado, autoconsumo, cuidado doméstico ou desocupação. |
| **Unidade de observação** | Vínculo empregatício (não pessoa) e estabelecimento; a remuneração é por vínculo. |
| **Variáveis catalogadas** | WORK-06 e WORK-07. Horas semanais constam do manual de declaração por contrato, mas a disponibilidade nas tabelas públicas consultadas não foi confirmada; ficam fora do catálogo até verificação. |
| **Incerteza e limites** | Vários vínculos por pessoa; cobertura apenas formal; remuneração nominal sem deflator; classificações ocupacionais e de setor da RAIS; as tabelas de 2023 e 2024 não autorizam afirmar mudança sem interseção declarada. |
| **Direitos e redistribuição** | P4. Tabelas públicas e microdados anuais divulgados pelo MTE; verificar a licença do recurso selecionado antes de usar; não copiar microdados pessoais; usar agregados e metadados. |
| **Decisão** | Incluir para estoque de vínculos formais e remuneração nominal; nunca tratar vínculo como pessoa; não usar para informalidade, cuidado ou horas; não usar a diferença 2022–2024 como mudança sem a interseção exigida por BASE-04. |
| **Populações omitidas** | Trabalhadores informais, cuidadores, autoconsumo, desempregados e pessoas sem vínculo formal; pessoas com vários vínculos contadas várias vezes; ver §6.1. |

### 3.8 S-08 · Maddison Project Database 2023

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Groningen Growth and Development Centre (GGDC), University of Groningen; Maddison Project Database 2023, de Bolt e Van Zanden (2024), DOI [10.34894/INZBF2](<https://doi.org/10.34894/INZBF2>); [página da versão](<https://www.rug.nl/ggdc/historicaldevelopment/maddison/releases/maddison-project-database-2023?lang=en>) consultada em 2026-12-18. A base cobre 169 países e regiões agregadas, com dados de PIB por habitante e população de 1 d.C. até 2022. |
| **Sociedade e época** | Países e regiões agregadas; séries anuais de longo prazo; não há observação de vila, domicílio ou pessoa. |
| **Cobertura** | PIB por habitante e população por país/região-ano; unidades declaradas na documentação da versão: PIB por habitante em dólares internacionais de 2011 (PPP) e população em milhares (meio do ano); conferir o cabeçalho da planilha antes do uso. Cobertura desigual por país e ano. |
| **Unidade de observação** | País ou região agregada por ano. |
| **Variáveis catalogadas** | ECON-01 e ECON-02. |
| **Incerteza e limites** | Estimativas históricas reconstruídas (APROX), revisadas entre versões; cobertura irregular; agregado nacional não identifica distribuição, informalidade, trabalho não pago, gênero, idade ou escala de vila; não serve para concentração, tecnologia ou jornada de vila (R12). |
| **Direitos e redistribuição** | P1, CC BY 4.0. Citar a versão de Bolt e Van Zanden (2024) com DOI; para gráficos e subconjuntos com menos de 12 países, citar também os trabalhos originais indicados na planilha; quando nenhuma das duas condições se aplicar, citar a MPD como um todo. Registrar versão e data. |
| **Decisão** | Incluir apenas para ordem de grandeza e crescimento agregado; não usar como meta de vila, concentração, tecnologia ou horas; nenhum valor vira parâmetro aqui. |
| **Populações omitidas** | Distribuição interna, trabalho informal e não pago, grupos por sexo/idade e unidades subnacionais não são observados; ver §6.1. |

### 3.9 S-09 · UCDP/PRIO e demais bases UCDP 26.1

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Uppsala Conflict Data Program (UCDP), Uppsala University, com PRIO para a base UCDP/PRIO; [central de downloads](<https://ucdp.uu.se/downloads/>) e [definições](<https://www.uu.se/en/department/peace-and-conflict-research/research/ucdp/ucdp-definitions>) consultadas em 2026-12-18. Versões do quadro consultado: UCDP/PRIO Armed Conflict Dataset 26.1 (1946–2025); UCDP Dyadic 26.1; UCDP GED 26.1; UCDP One-sided, Non-State e Battle-Related Deaths 26.1. A cobertura do Battle-Related Deaths no quadro consultado é 1989–2023; one-sided e non-state cobrem 1989–2025. |
| **Sociedade e época** | Sistema de estados e atores armados; conflitos estatais em anos civis de 1946–2025; demais bases de 1989–2025; eventos do GED geocodificados e datados. Brasil imperial não é coberto. |
| **Cobertura** | Conflito armado estatal por díade-ano, episódios e duração, mortes relacionadas a batalha; violência unilateral contra civis por ator-ano; conflito não estatal; eventos georreferenciados. Conflito ativo: pelo menos 25 mortes relacionadas a batalha por ano civil em uma díade, com ao menos um governo; violência unilateral ativa: pelo menos 25 mortes deliberadas de civis por ano por ator organizado. |
| **Unidade de observação** | Díade-ano, conflito-ano, episódio de conflito, ator-ano e evento (data e lugar). |
| **Variáveis catalogadas** | POL-01 a POL-06. |
| **Incerteza e limites** | Codificação a partir de fontes e escolhas do observador; limiar de 25 mortes por ano; bases diferentes têm coberturas iniciais diferentes; dados de eventos têm geolocalização e mortes estimadas; o limiar não deve ser imposto à vila nem usado para apagar danos menores (R12); a base mede conflito organizado, não escravidão nem coerção cotidiana. |
| **Direitos e redistribuição** | P1, CC BY 4.0; citar as publicações indicadas para cada base e registrar versão e data. É permitido usar e redistribuir com atribuição; o catálogo guarda apenas metadados e ponteiros. |
| **Decisão** | Incluir para séries de conflito e instituições políticas em escalas superiores; usar o limiar como regra de observação do observador estatístico, não como regra da vila; não usar para validar coerção ou escravidão; não usar antes de 1946 no Brasil. |
| **Populações omitidas** | Eventos abaixo do limiar de conflito ativo; anos anteriores a 1946; violências não cobertas por cada base; vítimas civis fora de violência unilateral; coerção e escravidão não medidas; ver §6.1. |

### 3.10 S-10 · Seshat — Polaris-2026 e Equinox-2020

| Campo | Conteúdo |
| --- | --- |
| **Origem e versão** | Seshat: Global History Databank; a [página de dados](<https://seshatdatabank.info/data>) consultada em 2026-12-18 indica **Polaris-2026** como instantâneo atual e Equinox-2020 como versão de replicação; [termos atuais](<https://seshat-db.com/terms/current/>) e [repositório de construção](<https://github.com/Seshat-Global-History-Databank/build_polaris_dataset>) consultados. O repositório de código tem licença MIT; isso não resolve os direitos dos dados (R12). Fixar em HIS-02 o commit ou hash da planilha e a data. |
| **Sociedade e época** | Polidades e períodos variáveis segundo a variável e a versão; cobertura histórica ampla, sem periodicidade anual homogênea; não é uma série de vila nem de pessoas. |
| **Cobertura** | Planilhas com coleções de variáveis (gerais, complexidade social, tecnologia militar, religião, economia etc.); os dados públicos são liberados por versão; dados privados não são baixáveis; a API pode mudar. |
| **Unidade de observação** | Polidade-período (ou polidade-variável com intervalo de datas), conforme o codebook da versão congelada. |
| **Variáveis catalogadas** | POL-07 a POL-09, em nível de família de variáveis; a definição operacional, o código e o intervalo de cada variável vêm do codebook da versão congelada e são extraídos em HIS-02. |
| **Incerteza e limites** | Códigos especialistas, com divergência entre especialistas e intervalos; códigos ausentes não são zero; a primeira menção de uma instituição fixa que ela já existia naquela data, não a data de criação (R12); versões mudam; a retratação de Whitehouse et al. (2021) e a crítica de Beheim et al. (2021) mostram o efeito de converter ausência em zero. |
| **Direitos e redistribuição** | P2. Dados públicos CC BY-SA 4.0, com atribuição, link, indicação de mudanças e compartilhamento de derivados na mesma licença; conta gratuita para CSV/JSON; dados privados sujeitos a P7. A licença MIT do repositório de código não altera a licença dos dados. |
| **Decisão** | Incluir como contexto descritivo de instituições e política em HIS-02/PAI/POD e em escalas superiores; não tratar código ausente como zero; não usar para inferir indivíduos, domicílios ou preços de vila; não copiar dados para o repositório sem cumprir a licença. |
| **Populações omitidas** | Dados privados não públicos; códigos ausentes; variáveis que não cobrem pessoas comuns, domicílios ou grupos sem registro; cobertura desigual por variável e período; ver §6.1. |

## 4. Catálogo de variáveis

### 4.1 Convenções

- **Procedência** é o par fonte/versão e a data de consulta das fichas do §3.
- Os IDs S-xx remetem às fichas do §3, que fixam versão, data de consulta, URL ou DOI; a coluna
  "Fonte e versão" das tabelas repete o ID e o recorte temporal da variável.
- **Unidade** é o que se conta uma vez; **denominador** é a exposição ou o total usado na
  proporção. Para contagens puras, o denominador é "não se aplica" e a linha diz isso.
- **Uso permitido** segue os rótulos P1 a P7 do §2.1. Nenhuma linha autoriza microdado pessoal no
  repositório.
- **APROX** indica estimativa, modelo ou indicador derivado; os demais valores são observações
  da fonte, com a incerteza de cobertura indicada.
- "Conferir" significa que a disponibilidade ou a definição exata da variável na versão
  específica ainda não foi confirmada; HIS-02 deve confirmar antes de usar.

### 4.2 Inventário — S-01

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **INV-01** | S-01, artigo de 2013 | Riqueza bruta: soma dos bens e haveres na primeira avaliação do inventário | Espólio/inventariado | Espólios elegíveis (678 inventários) | Iguape e Xiririca, 1800–1880 | Seleção de inventariados; libras da época sem deflator; sem microdados | P5: artigo CC BY 4.0; usar agregado e método com citação; sem registros individuais |
| **INV-02** | S-01, artigo de 2013 | Dívidas passivas reconhecidas | Espólio | Espólios elegíveis | Iguape e Xiririca, 1800–1880 | Dívida pode faltar ou ser declarada de forma heterogênea; 36% sem dívidas no artigo | P5: agregado e método com citação; sem registros individuais |
| **INV-03** | S-01, artigo de 2013 | Riqueza líquida = riqueza bruta − dívidas passivas | Espólio | Espólios elegíveis | Iguape e Xiririca, 1800–1880 | Pode ser negativa; não excluir; libras da época | P5: agregado e método com citação; sem registros individuais |
| **INV-04** | S-01, artigo de 2013 | Fração de espólios com riqueza líquida negativa | Espólio | Espólios elegíveis | Iguape e Xiririca, 1800–1880 | Cerca de 10% no artigo; seleção; não é taxa da população viva | P5: agregado com citação; não generalizar à população |
| **INV-05** | S-01, artigo de 2013 | Indicadores de distribuição (média, mediana, quantis, Gini bruto/líquido e Gini normalizado para valores negativos por Chen et al., 1982) | Indicador derivado | Espólios elegíveis | Iguape e Xiririca, 1800–1880 | APROX; excluir negativos altera o Gini; reportar as duas medidas | P5: método e agregados com citação; sem registros individuais |
| **INV-EX1** | S-01, artigo de 2013 | Categoria "pessoas escravizadas" arrolada como bem ou ativo no inventário | Item de inventário | Espólios elegíveis em que a categoria existe | Iguape e Xiririca, 1800–1880 | Categoria incompatível: pessoas não são ativos; não usar como riqueza; reportar à parte | Excluído do patrimônio; relato à parte; usar POP-01 para contagem de pessoas |

### 4.3 População — S-02 (Pop-72)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **POP-01** | S-02, Pop-72 | População por sexo e condição (livre/escravizada), presente e ausente | Pessoa | População do mesmo quadro e geografia (para proporções); contagem pura: não se aplica | 1872; 21 províncias; 1.440 paróquias com dados de 1.473 listadas; corrigido: 9.930.478 pessoas, das quais 1.510.806 escravizadas | Versões original e corrigida; 367 linhas paroquiais divergentes no original; fotografia; categorias da época | P4: metadados e agregados; licença por tabela a verificar; sem redistribuição de tabelas; citar versão |
| **POP-02** | S-02, Pop-72 | População por cor nas categorias da época (branco, pardo, preto, caboclo) | Pessoa | População do mesmo quadro | 1872; 21 províncias | Categorias da época; sem microdados; categorias não comparáveis diretamente com censos posteriores | P4: metadados e agregados; citar versão; sem microdados |
| **POP-03** | S-02, Pop-72 | Faixas etárias da população presente, ausente e total (total só na versão corrigida) | Pessoa | População do mesmo quadro de idade | 1872; 21 províncias | Faixas, não idade individual; ausentes e presentes em tabelas distintas; versão corrigida | P4: metadados e agregados; citar versão; sem microdados |
| **POP-04** | S-02, Pop-72 | Estado civil, religião, nacionalidade, alfabetização e deficiência | Pessoa | População do mesmo quadro | 1872; 21 províncias | Categorias da época; cobertura por tabela a conferir | P4: metadados e agregados; citar versão; sem microdados |
| **POP-05** | S-02, Pop-72 | Fogos, domicílios habitados e não habitados | Fogo/domicílio | Total de fogos ou domicílios do quadro | 1872; 1.440 paróquias; 636 de 642 municípios com dados | Agregado por paróquia; sem relação entre moradores; sem tenencia | P4: metadados e agregados; citar versão; sem microdados |
| **POP-06** | S-02, Pop-72 | Ocupação (profissão), por sexo, estado civil e nacionalidade | Pessoa | População do quadro de profissão | 1872; 21 províncias | Categorias da época; corte etário e universo a conferir; sem horas | P4: metadados e agregados; citar versão; sem microdados |
| **POP-07** | S-02, Pop-72 | Origem: nascidos no Brasil por província de nascimento e estrangeiros por nacionalidade | Pessoa | População do quadro de origem | 1872; 21 províncias | Estoque/lembrança, não fluxo; sem trânsito individual; origem por província | P4: metadados e agregados; citar versão; sem microdados |

### 4.4 População — S-03 (IPUMS International)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **POP-08** | S-03, IPUMS, amostras 1960–2010 | Composição do domicílio: tamanho, parentesco/relação com a chefia e arranjo | Domicílio/pessoa | Domicílios ou pessoas observados (com pesos onde disponíveis) | 1960–2010; 1960 exclui 11 estados do Norte; 1960 sem pesos | Amostragem; pesos a partir de 1970; categorias mudam entre rodadas; licença individual | P3: só agregados licenciados; sem microdados no repositório ou treino; atribuição |
| **POP-09** | S-03, IPUMS, amostras 1960–2010 | Tenencia do domicílio (próprio, alugado, cedido, outro) | Domicílio | Domicílios observados | 1960–2010; disponibilidade por rodada a conferir | Definição e categorias mudam; sem aluguel imputado; amostragem | P3: só agregados licenciados; sem redistribuição; citar versão |
| **POP-10** | S-03, IPUMS, amostras 1960–2010 | Idade, sexo e estado civil | Pessoa | Pessoas observadas | 1960–2010 | Cortes e agrupamentos de idade variam; amostragem; pesos | P3: só agregados licenciados; sem microdados |
| **POP-11** | S-03, IPUMS, amostras 1960–2010 | Ocupação e posição no trabalho | Pessoa | Pessoas no universo de trabalho/idade de cada censo (corte a conferir) | 1960–2010 | Categorias ocupacionais variam entre rodadas; horas só se perguntadas; amostragem | P3: só agregados licenciados; sem microdados |
| **POP-12** | S-03, IPUMS, amostras 1960–2010 | Migração: naturalidade e residência anterior | Pessoa | Pessoas no universo da pergunta em cada amostra | 1960–2010; disponibilidade da pergunta por rodada a conferir | Estoque/recordação, não fluxo; sem painel; amostragem | P3: só agregados licenciados; sem microdados |

### 4.5 População — S-04 (HMD)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **POP-13** | S-04, HMD, consulta de 2026-12-18 | Exposição ao risco (pessoa-ano) estimada pela HMD | Pessoa-ano | A própria exposição (é o denominador) | Suécia 1751–2025; Chile 1992–2024; Brasil ausente | APROX: estimativa da HMD; revisões; cobertura e lacunas por país | P1: CC BY 4.0; atribuir e citar a HMD; registrar data; preferir link; não redistribuir dados de entrada (P6) |
| **POP-14** | S-04, HMD, consulta de 2026-12-18 | Taxas de mortalidade por idade e sexo (todas as causas e por causa quando disponível) | Taxa por pessoa-ano | Exposição ao risco (pessoa-ano) | Suécia 1751–2025; Chile 1992–2024; Brasil ausente | APROX: estimativa da HMD; revisões; cause-specific disponível só para parte dos países/anos | P1: CC BY 4.0; atribuir e citar a HMD; registrar data; preferir link |
| **POP-15** | S-04, HMD, consulta de 2026-12-18 | Tábuas de vida de período e de coorte onde disponível | Tábua por idade/sexo/ano ou coorte | Raiz ou exposição da tábua, conforme a tabela | Suécia período 1751–2025 e coorte 1751–1934; Chile período 1992–2024 | APROX: estimativa da HMD; revisões; coorte não disponível em todos os países | P1: CC BY 4.0; atribuir e citar a HMD; registrar data; preferir link |

### 4.6 População — S-05 (IBGE Registro Civil)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **POP-16** | S-05, IBGE, série anual | Nascidos vivos registrados, com data de ocorrência e data de registro distintas | Nascimento vivo | População residente do ano e geografia, para taxas; contagem pura: não se aplica | Brasil, anual, nacional e municipal | Sub-registro e registro tardio; revisões; termos por tabela a verificar | P4: agregados e metadados; sem microdados; citar edição e tabela |
| **POP-17** | S-05, IBGE, série anual | Óbitos registrados, com data de ocorrência e data de registro distintas | Óbito | População residente do ano e geografia, para taxas; contagem pura: não se aplica | Brasil, anual, nacional e municipal | Sub-registro; mortes fora do domicílio; revisões; termos por tabela a verificar | P4: agregados e metadados; sem microdados; citar edição e tabela |
| **POP-18** | S-05, IBGE, série anual | Casamentos registrados | Casamento | População residente do ano e geografia (ou subgrupo da tabela, quando houver) | Brasil, anual, nacional e municipal | Sub-registro; definições e categorias; revisões | P4: agregados e metadados; sem microdados; citar edição e tabela |
| **POP-19** | S-05, IBGE, modelo desde 2015 | Estimativa de sub-registro/cobertura dos eventos vitais | Fração ou razão | Eventos esperados ou registrados, conforme o modelo da fonte | Brasil; desde 2015, conforme R12 | APROX: modelo; método e incerteza da fonte; não é contagem observada | P4: usar com método e limite declarados; não substituir a contagem; sem microdados |

### 4.7 Trabalho e tempo — S-06 (PNAD Contínua 2022) e S-07 (RAIS 2024)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **WORK-01** | S-06, PNAD Contínua, Outras formas de trabalho 2022 | Realização e horas semanais de afazeres domésticos | Pessoa de 14 anos ou mais | Pessoas de 14+ (para realização); pessoas que realizaram (para horas) | Brasil, 2022; módulo também em 2016–2019 e 2022 (edição de 2022 aqui) | Declaração das pessoas, proxy; semana de referência; sem causalidade | P4: agregados e metadados; sem microdados; citar edição e tabela |
| **WORK-02** | S-06, PNAD Contínua, Outras formas de trabalho 2022 | Realização e horas semanais de cuidado de pessoas | Pessoa de 14 anos ou mais | Pessoas de 14+ (para realização); pessoas que realizaram (para horas) | Brasil, 2022 | Declaração e proxy; cuidado frequentemente combinado com afazeres; sem causalidade | P4: agregados e metadados; sem microdados |
| **WORK-03** | S-06, PNAD Contínua, Outras formas de trabalho 2022 | Realização e horas semanais de produção para o próprio consumo | Pessoa de 14 anos ou mais | Pessoas de 14+ (para realização); pessoas que realizaram (para horas) | Brasil, 2022 | Declaração e proxy; atividades não são ocupação pela pesquisa; semana de referência | P4: agregados e metadados; sem microdados |
| **WORK-04** | S-06, PNAD Contínua, Outras formas de trabalho 2022 | Realização e horas semanais de trabalho voluntário | Pessoa de 14 anos ou mais | Pessoas de 14+ (para realização); pessoas que realizaram (para horas) | Brasil, 2022 | Declaração e proxy; cobertura por atividade; semana de referência | P4: agregados e metadados; sem microdados |
| **WORK-05** | S-06, PNAD Contínua 2022 | Horas efetivamente trabalhadas em todos os trabalhos na semana de referência | Pessoa ocupada | Pessoas ocupadas no universo da tabela (confirmar a tabela) | Brasil, 2022; tabela e edição exatas a conferir | Autodeclaração; semana de referência; categoria ocupacional; pesos amostrais | P4: agregados e metadados; sem microdados; conferir tabela |
| **WORK-06** | S-07, RAIS 2024 | Estoque de vínculos formais | Vínculo | Vínculos (não pessoas); para proporções, total de vínculos da geografia/setor que a tabela usar | Brasil, ano-base 2024; tabelas de 2023 e 2024 | Vários vínculos por pessoa; apenas formal; classificação e cobertura; licença por recurso | P4: agregados e metadados; verificar licença do recurso; sem microdados |
| **WORK-07** | S-07, RAIS 2024 | Remuneração média por vínculo | Moeda nominal por vínculo, conforme a tabela (confirmar unidade e período) | Vínculo | Brasil, ano-base 2024; tabelas de 2023 e 2024 | Nominal, sem deflator; vários vínculos por pessoa; formal apenas | P4: agregados nominais; sem deflator implícito; verificar licença; sem microdados |

### 4.8 Economia — S-08 (Maddison Project Database 2023)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **ECON-01** | S-08, MPD 2023 | PIB por habitante por país ou região agregada | Dólares internacionais de 2011 (PPP) por pessoa e ano; conferir o cabeçalho da planilha | População do país/região (ECON-02) | 169 países e regiões agregadas; anos de 1 a 2022; cobertura desigual | APROX: reconstrução histórica; revisões entre versões; agregado nacional | P1: CC BY 4.0, com citação da versão e dos trabalhos originais nas condições da fonte; ordem de grandeza apenas |
| **ECON-02** | S-08, MPD 2023 | População por país ou região agregada | Milhares de pessoas (meio do ano); conferir o cabeçalho da planilha | Não se aplica (contagem) | 169 países e regiões agregadas; anos de 1 a 2022; cobertura desigual | APROX: reconstrução histórica; revisões; sem idade, sexo ou escala subnacional | P1: CC BY 4.0 com citação; usar como denominador ou ordem de grandeza; não substituir censo |

### 4.9 Política, conflito e instituições — S-09 (UCDP/PRIO) e S-10 (Seshat)

| ID | Fonte e versão | Variável e definição | Unidade | Denominador | Cobertura | Incerteza | Uso permitido e redistribuição |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **POL-01** | S-09, UCDP/PRIO ACD 26.1 | Conflito armado estatal ativo (incidência por díade-ano) | Díade-ano | Díades-ano do sistema de estados coberto | 1946–2025 | Codificação; limiar de 25 mortes relacionadas a batalha por ano civil por díade; fontes | P1: CC BY 4.0; citar as publicações da UCDP; não impor o limiar à vila |
| **POL-02** | S-09, UCDP/PRIO ACD 26.1 | Episódios de conflito, datas de início e fim e duração | Episódio de conflito | Não se aplica (duração) | 1946–2025 | Datas e episódios codificados; versões de término podem diferir; conferir a base usada | P1: CC BY 4.0; citar; registrar versão |
| **POL-03** | S-09, UCDP Battle-Related Deaths 26.1 | Mortes relacionadas a batalha | Óbito | Díade-ano ou conflito-ano, conforme a tabela | 1989–2023 no quadro consultado | Estimativas e verificação das fontes; limiar; cobertura menor que a ACD | P1: CC BY 4.0; citar; não usar como medida sem limiar |
| **POL-04** | S-09, UCDP One-sided Violence 26.1 | Violência unilateral contra civis por ator-ano | Ator-ano | Ator-ano | 1989–2025 | Atividade exige 25 mortes deliberadas de civis por ano; codificação e fontes | P1: CC BY 4.0; citar; série separada de conflito estatal |
| **POL-05** | S-09, UCDP Non-State Conflict 26.1 | Conflito não estatal por conflito-ano | Conflito-ano | Conflito-ano | 1989–2025 | Limiar de 25 mortes por ano por díade; codificação | P1: CC BY 4.0; citar; série separada |
| **POL-06** | S-09, UCDP GED 26.1 | Eventos de violência organizada com data e lugar | Evento (data e local) | Não se aplica (evento) | 1989–2025 | Geocodificação, estimativas de mortes e seleção de fontes; evento não é pessoa | P1: CC BY 4.0; citar; usar em máscara de observação, sem microdados pessoais |
| **POL-07** | S-10, Seshat Polaris-2026/Equinox-2020 | Família de variáveis de complexidade social definida no codebook da versão congelada | Polidade-período | Polidades-período com valor observado | Conforme a variável e o release | Códigos especialistas, divergência e intervalos; ausente não é zero; versão móvel | P2: CC BY-SA 4.0 nos dados públicos; atribuição, link, mudanças e derivados na mesma licença; sem dados privados |
| **POL-08** | S-10, Seshat Polaris-2026/Equinox-2020 | Família de variáveis de instituições políticas definida no codebook | Polidade-período | Polidades-período com valor observado | Conforme a variável e o release | Códigos especialistas e intervalos; primeira menção não é criação; versão móvel | P2: CC BY-SA 4.0; atribuição, link, mudanças e derivados na mesma licença |
| **POL-09** | S-10, Seshat Polaris-2026/Equinox-2020 | Família de variáveis de guerra e tecnologia militar definida no codebook | Polidade-período | Polidades-período com valor observado | Conforme a variável e o release | Códigos especialistas; cobertura desigual; versão móvel | P2: CC BY-SA 4.0; atribuição, link, mudanças e derivados na mesma licença |

Para a Seshat, as linhas POL-07 a POL-09 são famílias de variáveis, não indicadores únicos: a
definição operacional, o código, o intervalo e a unidade interna de cada variável constam do
codebook da versão congelada e devem ser extraídos e versionados em HIS-02. Nenhuma variável da
família pode ser usada antes dessa extração e da confirmação de que o código não é ausente.

## 5. Cobertura, fronteiras, lacunas e casos

### 5.1 Fronteiras de tempo e "ano sem censo"

Cada fonte tem sua própria fronteira temporal; não existe um corte único para todas as séries
(BASE-04 §2.4). As datas abaixo foram conferidas em 2026-12-18 e são limites da fonte, não
datas de calendário intercambiáveis.

| Fonte | Fronteira temporal | O que isso significa |
| --- | --- | --- |
| S-01 | Inventários abertos entre 1800 e 1880 | Janela de eventos de morte e inventário; não é série anual contínua e não cobre a população viva |
| S-02 | Data de referência 1/8/1872 | Fotografia censitária; não há anos intermediários; presente, ausente e transitório são categorias distintas |
| S-03 | Datas de referência 1/9/1960, 1/9/1970, 1/9/1980, 1/9/1991, 1/8/2000 e 1/8/2010 | Seis observações censitárias; não há 2022 no quadro consultado; 1960 exclui 11 estados do Norte |
| S-04 | Suécia: período 1751–2025, coorte 1751–1934; Chile: período 1992–2024 | Série anual por país, com lacunas declaradas; Brasil ausente |
| S-05 | Série anual do Registro Civil; modelo de sub-registro desde 2015 | Eventos vitais por ano de ocorrência e ano de registro; não há atributos de domicílio ou ocupação |
| S-06 | Módulo de 2022; outras edições em 2016–2019 | Semana de referência; série não contínua; pessoas de 14 anos ou mais |
| S-07 | Ano-base 2024; tabelas de 2023 e 2024 | Estoque de vínculos; não é série anual contínua no catálogo |
| S-08 | Anos de 1 a 2022, por país/região | Cobertura desigual; estimativas revisáveis; sem escala de vila |
| S-09 | ACD 1946–2025; demais bases 1989–2025; Battle-Related Deaths 1989–2023 | Anos civis; conflito ativo por limiar; sem Brasil imperial |
| S-10 | Polidade-período variável; release Polaris-2026 ou Equinox-2020 | Sem calendário anual homogêneo; intervalo por variável no codebook |

**Regra para ano sem censo.** Um ano sem observação da fonte é **lacuna** ou **fora do universo**,
nunca zero. Em particular:

1. **Pop-72** só existe em 1872; não há como preencher 1873–1959 com essa fonte. População,
   domicílio, ocupação e origem de anos sem censo são fora do universo do catálogo; não se
   interpola para fabricar observação.
2. **IPUMS** tem seis censos (1960–2010); os anos entre eles não são observados. Se HIS-02
   interpolar alguma série, o valor é **inferido**, com método, intervalo e incerteza declarados
   (BASE-04 §2.4 e §2.2); não é "observado" nem comprova mudança.
3. **Registro Civil** pode ter evento anual em ano sem censo, mas isso vale só para eventos
   vitais; não fornece domicílio, tenencia, ocupação ou idade/sexo do censo. Não se projeta a
   taxa de 2015–2024 em 1872 (BASE-04 §3.7).
4. **Fronteiras distintas não se alinham por conveniência**: censo, ocorrência e registro são
   datas diferentes; a comparação entre fontes usa a interseção temporal e geográfica declarada e
   a sensibilidade a deslocamentos (BASE-04 §2.4). Sem interseção, não há comparação.
5. **Um choque** é registrado na série que o observa; na série que não o registra, a exposição é
   não observada, não zero (BASE-04 §2.7).

### 5.2 Limite geográfico alterado

As fontes usam geografias que mudam e não são sinônimas:

1. **Pop-72**: códigos de paróquia, município de 1872 e província são códigos Pop-72, não
   códigos atuais do IBGE; a fonte não publica ponte para a malha municipal atual. O pacote cobre
   636 municípios de 642 e 1.440 paróquias de 1.473; a hierarquia paróquia → município → província
   é a própria regra de agregação. Ligar `id_municipio_1872` a um diretório atual produziria
   associação inválida.
2. **IPUMS**: a menor geografia é estado em 1960 e 1970 e município em 1980–2010; a amostra de
   1960 exclui 11 estados do Norte. Não há observação do Norte em 1960 para comparar com 1970; a
   comparação nordestina/nortista só existe de 1970 em diante, e ainda assim com a definição e a
   geografia de cada rodada.
3. **HMD**: a unidade é o país; fronteiras e cobertura mudam no tempo; a cobertura não é
   subnacional e o Brasil está ausente. Não se transfere nível de um país para outro nem para a
   vila.
4. **Registro Civil e RAIS**: municípios e unidades da federação seguem a divisão da tabela e a
   versão; quando o limite muda, a comparação só vale no universo comum, com correspondência
   documentada.
5. **UCDP**: a unidade é o sistema de estados e as díades de conflito; não é município nem vila.
   O nome e o limite do Estado mudam no período; usar a codificação da versão.
6. **Seshat**: a unidade é a polidade-período; a extensão territorial é codificada no release e
   não deve ser convertida em fronteira moderna sem o codebook.

**Regra para limite alterado.** A comparação usa a **interseção temporal e geográfica declarada**;
qualquer correspondência entre unidades exige tabela documentada em HIS-02. Sem tabela, a série é
**quebrada** ou a célula fica **fora do universo**; agregar unidades remotas em silêncio não é
harmonização (BASE-04 §2.5). O que não é observado não é zero nem ausência de efeito.

### 5.3 Séries restritas ou sub-representadas

**Série restrita** é a que só pode ser usada sob condição de licença ou recurso. O catálogo
registra a restrição em vez de contorná-la:

- **IPUMS**: licença individual, sem redistribuição e sem uso comercial ordinário; só agregados
  licenciados publicáveis, sem microdados no repositório ou em treino.
- **HMD**: dados de entrada restritos ao provedor; estimativas HMD sob CC BY 4.0 com atribuição;
  pedir link em vez de cópia.
- **Seshat**: dados públicos sob CC BY-SA 4.0, com registro; dados privados são P7 e não entram.
- **Pop-72 via Base dos Dados, IBGE e RAIS**: agregados e metadados públicos, licença por tabela
  ou recurso a verificar; sem redistribuição de arquivo bruto antes da confirmação.
- **Inventários**: artigo em acesso aberto, mas os registros não são conjunto de dados público;
  só método e agregados com citação.

**Série sub-representada** é a que cobre apenas parte da população ou do fenômeno. O catálogo
identifica a omissão, registra que a ausência não é zero e encaminha a alternativa (§6). Os
principais casos são a seleção de espólios, a exclusão de 11 estados em 1960, o corte de 14 anos
da PNAD, o universo formal da RAIS, a ausência do Brasil na HMD, o limiar de 25 mortes da UCDP,
os códigos ausentes e os dados privados da Seshat. Nenhuma estatística dessas séries é tratada
como representativa da população inteira sem a máscara e o limite correspondentes (BASE-04 §2.5).

### 5.4 Cobertura por domínio, sociedade e época

| Domínio | Sociedade e época | Série ou fonte | O que a fonte observa | Lacuna principal |
| --- | --- | --- | --- | --- |
| População censitária | Brasil, 1872 | Pop-72 (S-02) | Pessoas por sexo, condição, cor, idade, estado civil, nacionalidade, religião, alfabetização e deficiência; fogos; ocupação; origem | Fotografia única; 1.440/1.473 paróquias; sem indivíduos ligados; sem ano intermediário |
| População amostral | Brasil, 1960–2010 | IPUMS (S-03) | Domicílio, chefia, tenencia, idade, sexo, estado civil, ocupação, migração | Licença individual; 1960 exclui 11 estados do Norte; só seis censos; sem 2022 no quadro |
| População vital | Brasil, anual | Registro Civil (S-05) | Nascidos vivos, óbitos, casamentos; sub-registro desde 2015 | Sub-registro; registro ≠ ocorrência; sem domicílio, ocupação ou renda |
| População e mortalidade | Suécia, 1751–2025; Chile, 1992–2024 | HMD (S-04) | Exposição, taxas, tábuas de vida | Brasil ausente; sem nível subnacional; dados de entrada restritos |
| Riqueza local | Iguape e Xiririca, 1800–1880 | Inventários (S-01) | Riqueza bruta, dívidas, riqueza líquida, negativa e distribuição | Seletivo (falecidos com bens); sem população viva; sem deflator; pessoas escravizadas como bens |
| Renda agregada | 169 países/regiões, 1–2022 | MPD 2023 (S-08) | PIB por habitante e população | Agregado nacional; sem distribuição, informalidade ou trabalho não pago; estimativas |
| Trabalho e tempo | Brasil, 2016–2019 e 2022 | PNAD Contínua (S-06) | Afazeres, cuidado, autoconsumo, trabalho voluntário; horas semanais | Só 14+; autodeclaração e proxy; sem série histórica de horas; sem ocupação como trabalho não pago |
| Trabalho formal | Brasil, 2023–2024 | RAIS 2024 (S-07) | Vínculos formais e remuneração | Vínculo, não pessoa; sem informalidade, cuidado ou horas confirmadas; nominal |
| Política e conflito | Global, 1946–2025 e 1989–2025 | UCDP 26.1 (S-09) | Conflito, duração, mortes, violência unilateral, não estatal, eventos | Limiar de 25 mortes; sem Brasil imperial; sem coerção ou escravidão |
| Instituições | Polidades e períodos variáveis | Seshat (S-10) | Complexidade, instituições, guerra e outras variáveis | Códigos especialistas, ausentes e versão móvel; sem indivíduos, domicílios ou vila |

### 5.5 Lacunas de série que limitam as hipóteses

| Domínio ou hipótese | O que falta no catálogo | Efeito para BASE-04 | Alternativa permitida |
| --- | --- | --- | --- |
| Tecnologia (H-T1, H-T2) | Nenhuma série histórica de oferta, adoção, uso e produção por hora foi catalogada; R12 não a cataloga | A parte histórica de H-T1 e H-T2 fica sem fonte; não se declara inconclusiva por ausência como se fosse refutação | Manter o teste no ensaio E2/VIL-06; registrar a lacuna como fora do universo ou inconclusiva; não inventar série |
| Tempo de trabalho não pago antes de 2022 | Não há série de horas de cuidado/autoconsumo para 1872 ou 1960–2010; Pop-72 e IPUMS têm ocupação, não horas | H-W2 só tem comparação transversal em 2022; não afirma tendência histórica de horas | Usar ocupação, sexo, idade e arranjo; marcar horas como fora do universo onde a fonte não pergunta; não imputar zero |
| Escravidão e coerção | O catálogo tem a contagem de pessoas escravizadas em 1872 e a categoria incompatível nos inventários; não há série nacional de coerção ou escravidão | PAI-02/PAI-03 e a reserva de coerção não são validados por estas fontes; HIS-02/PAI-04 precisam de fonte própria | Reportar pessoas escravizadas à parte; não usar como patrimônio; abrir reserva própria de coerção em HIS-02/PAI-04, sem transferir conclusão de vila |
| Riqueza da população viva | Não há distribuição nacional de riqueza; inventários são selecionados e censos não medem dívida | H-A1 não pode estimar Gini da população viva com essas fontes | Publicar distribuição de espólios com seleção replicada; usar proxy de tenencia e bens; declarar limite; não extrapolar |
| Preços e deflatores | Nenhuma série de preços ou deflator foi catalogada; as fontes monetárias estão em sua unidade nominal | H-T2 e outras hipóteses com canal de preço não testam esse canal | Usar quantidades, horas, patrimônio e direitos; preço fora do universo quando não observado; registrar moeda e preço de referência só onde a fonte tiver |
| Fluxo migratório anual | Pop-72 e IPUMS fornecem estoque de naturalidade/residência, não fluxo anual; HMD não cobre o Brasil | H-P2 testa seletividade e estoque, não fluxo contínuo | Reportar estoque; resíduo entre censos com intervalo, não ponto; registrar trânsito na máscara do simulador |
| Painel de domicílios | Sem ligação individual entre censos; sem painel no catálogo | H-H2 não observa transição individual; transição fica fora do universo | Comparar apenas dois censos comparáveis quando existirem; usar coortes sintéticas como diagnóstico, não trajetória |

## 6. Populações omitidas, exclusões e alternativas

### 6.1 Populações omitidas ou sub-representadas

A tabela registra o que a fonte ou o contrato documenta; onde a documentação consultada não
permite afirmar a cobertura de um grupo, isso é dito como **cobertura não verificada**, não como
ausência comprovada.

| Fonte | Populações omitidas ou sub-representadas | Tratamento |
| --- | --- | --- |
| S-01 | Falecidos sem bens ou sem inventário; pessoas sem título ou terra; mulheres fora da titularidade; pessoas escravizadas registradas como bens (R12; BASE-04 §3.3) | Não generalizar a população viva; reportar seleção; excluir pessoas escravizadas do ativo e contá-las à parte (POP-01) |
| S-02 | 33 das 1.473 paróquias listadas sem dados; 6 dos 642 municípios sem paróquia; moradores fora das paróquias cobertas; presentes, ausentes e transitórios em quadros distintos | Marcar cobertura; não preencher lacuna; não tratar presente como residente; não juntar categorias sem tabela |
| S-03 | 11 estados do Norte em 1960; cortes e universos de cada pergunta; população fora do universo da pergunta (temporários, arranjos e outras categorias conforme a amostra) | Restringir 1960 ao universo comum; não comparar o Norte em 1960; usar 1970+ com a restrição declarada; confirmar no catálogo de variáveis |
| S-04 | Brasil ausente; países e anos fora da tabela; população não coberta pelo registro dos provedores | Brasil fora do universo de nível; HMD só como método; não preencher com país vizinho |
| S-05 | Nascimentos e óbitos não registrados, sobretudo rurais, pobres e tardios; mortes fora do domicílio; eventos não alcançados pelo registro | Usar modelo/limites de sub-registro; não converter ausência em zero; confrontar com censos e fontes independentes |
| S-06 | Pessoas abaixo de 14 anos; não residentes em domicílios particulares, se a documentação os excluir (cobertura não verificada); respondente proxy | Declarar o universo de 14+; não generalizar a crianças; separar autorresposta de proxy; confirmar exclusões na documentação |
| S-07 | Trabalhadores informais, cuidadores, autoconsumo, desempregados; pessoas com vários vínculos contadas várias vezes | Publicar vínculos, não pessoas; não usar RAIS para trabalho não formal; usar PNAD e censos para pessoas |
| S-08 | Distribuição interna, trabalho informal e não pago, grupos por sexo/idade, unidades subnacionais | Usar só para ordem de grandeza; não inferir concentração, tecnologia ou jornada de vila; não tratar como microdado |
| S-09 | Eventos abaixo do limiar de conflito ativo; anos anteriores a 1946; violências fora de cada base; coerção e escravidão | Aplicar o limiar só como observação; não apagar danos menores na vila; usar outro conjunto/hipótese para coerção e escravidão |
| S-10 | Dados privados não públicos; códigos ausentes; variáveis que não cobrem pessoas comuns, domicílios ou grupos sem registro; cobertura variável | Não converter ausente em zero; preservar divergências; versionar; não usar para indivíduo ou vila |

**Cobertura não verificada.** A documentação consultada não permite afirmar se povos indígenas,
comunidades tradicionais e quilombolas, pessoas em instituições ou pessoas em situação de rua
estão integralmente cobertas por Pop-72, IPUMS ou PNAD, nem se as amostras permitem
desagregá-los. O 1872 usa categorias de cor da época (incluindo "caboclo") e Pop-72/IPUMS/PNAD
têm categorias de cor/raça, mas isso não equivale a cobertura populacional. Até que HIS-02
confirme a definição e a cobertura na documentação de cada amostra, esses grupos ficam como
**lacuna de verificação**, não como zero e não como omissão comprovada. O mesmo vale para
população em trânsito, temporários e moradores de domicílios coletivos quando a documentação da
amostra não permitir distingui-los.

### 6.2 Dados e usos inadequados excluídos, com motivo e alternativa

| Dado ou uso | Por que é inadequado | Alternativa permitida |
| --- | --- | --- |
| Microdados IPUMS no repositório, em treino ou redistribuídos | A licença é individual, sem redistribuição, uso comercial ou identificação | Manter só ponteiro; usar agregados licenciados; usar agregados públicos do IBGE e da Pop-72 quando a licença for confirmada |
| Dados de entrada da HMD redistribuídos como CC BY 4.0 | As estimativas HMD são CC BY 4.0; os dados de entrada ficam sob licença de cada provedor | Usar as estimativas HMD com atribuição; para o Brasil, usar IBGE/Registro Civil; para o provedor, seguir a licença dele |
| HMD como nível de mortalidade brasileira | Brasil ausente da base; a HMD é referência de método, não de nível (R12) | Usar HMD para testar cálculo e exposição; usar Registro Civil e censos para o Brasil; não transferir nível |
| Dados privados da Seshat | Não são públicos nem baixáveis; contrato exige não compartilhar (P7) | Usar apenas dados públicos do release congelado, com CC BY-SA 4.0; registrar commit/hash |
| Redistribuir Pop-72, IBGE ou RAIS sem licença confirmada | Licença por tabela ou recurso não foi confirmada em 2026-12-18 | Guardar metadados e agregados públicos; HIS-02 confirma a licença do recurso antes de qualquer uso; enquanto isso, só citação e ponteiro |
| Copiar inventários individuais de Iguape e Xiririca | Não há conjunto de dados licenciado; os registros são documentais e pessoais; seleção forte | Usar agregados e método do artigo com citação; exemplos sintéticos; obter base documental própria e licença se for o caso |
| Pessoas escravizadas como ativo de riqueza | Pessoas não são ativos; a categoria é incompatível (BASE-04 §2.5; R12) | Excluir do patrimônio, reportar à parte; usar POP-01 para a contagem de pessoas escravizadas; não dar valor de ativo a pessoas |
| Inventários como população viva ou trajetória | Só incluem falecidos com inventário e bens; não há painel | Usar Pop-72/IPUMS para população; usar inventários apenas para espólios e distribuição de riqueza com seleção replicada |
| Pop-72 original e corrigido misturados sem versão | O original tem 367 linhas paroquiais com soma divergente; as versões não são idênticas | Tratar `_original` e `_corrigido` como versões distintas; reportar a diferença; usar a corrigida para totais canônicos e preservar a original para reprodução da publicação |
| Aplicar IPUMS 1960 ao Norte | A amostra de 1960 exclui 11 estados do Norte | Restringir 1960 ao universo comum; para o Norte, usar 1970 em diante e declarar que não há linha de base de 1960 |
| Ligar Pop-72 à malha municipal atual | Códigos Pop-72 não são códigos IBGE; não há ponte publicado | Usar a hierarquia de 1872; só mapear com tabela de correspondência documentada em HIS-02; sem tabela, quebrar a série |
| Vínculo RAIS como pessoa ou como trabalho total | Vários vínculos por pessoa; só formal; sem informalidade, cuidado ou desocupação | Contar vínculos separadamente; usar PNAD e censos para pessoas; não usar RAIS como trabalho total |
| PNAD 2022 projetada em 1872 ou tratada como choque causal | É corte transversal de 2022; não há choque documentado; a pesquisa mede outras formas de trabalho | Cruzar 2022 com dependentes e renda; usar 1872 e IPUMS para ocupação histórica; causalidade só com janela de choque documentada |
| Maddison para desigualdade, tecnologia ou jornada de vila | É PIB por habitante e população agregados por país; não observa distribuição, técnica, horas ou vila (R12) | Usar só para ordem de grandeza e crescimento; usar inventários, censos, PNAD, RAIS e Seshat para os demais observáveis |
| Limiar de 25 mortes da UCDP imposto à vila | É uma regra de observação de conflito interestatal; apagaria danos menores e não mede a vila (R12) | Manter o limiar apenas na máscara do observador estatístico; a vila registra todos os eventos; UCDP não serve de regra do motor |
| UCDP para validar escravidão ou coerção | As bases medem violência organizada e não categorias de escravidão ou coerção cotidiana (R12; escolha 07) | Não usar; reservar coerção e escravidão para PAI-04 e fonte própria; não transferir conclusão de conflito para vila |
| Código ausente da Seshat como zero ou versão móvel | Whitehouse et al. retratou a conversão de ausentes em zero; a API e o release mudam | Preservar ausente/desconhecido; confrontar codificações; usar release congelado; registrar data e hash |
| Valor nominal de inventário ou RAIS como real entre sociedades/períodos | Não há deflator ou preço de referência documentado no catálogo | Usar a unidade nominal da fonte; comparar quantidades, bens, direitos e horas; não imputar preço nem deflator (BASE-04 §2.6) |
| Diferença 2023–2024 da RAIS como mudança sem interseção | BASE-04 H-W1 exige ano/região/universo com sobreposição; sem interseção, não há mudança | Usar cada ano como corte transversal; afirmar mudança só com interseção declarada; não chamar 2023 e 2024 de interseção |

## 7. Casos da lista de testes

Os três casos são de revisão documental. A tabela aponta a seção que os resolve; a implementação
de máscaras e dados pertence a HIS-02 e às tarefas seguintes.

| Caso | Seção que resolve | Como fica |
| --- | --- | --- |
| **Ano sem censo** | §5.1; §4.3–§4.6 (cobertura e incerteza); S-02, S-03, S-05 | Só os anos observados pela fonte existem como observação; Pop-72 é de 1872 e IPUMS tem seis censos (1960–2010). Um ano sem censo é lacuna ou fora do universo, nunca zero. O Registro Civil pode ter eventos no ano, mas não substitui o censo. Se HIS-02 interpolar, o valor é inferido, com método e incerteza declarados; não se projeta 2022 em 1872 e não se alinha censo a registro por conveniência. |
| **Limite geográfico alterado** | §5.2; §3.1–§3.3; §6.2 (linhas de IPUMS e Pop-72) | Pop-72 usa códigos de 1872 sem ponte para a malha atual (1.440/1.473 paróquias; 636/642 municípios); IPUMS 1960 exclui 11 estados do Norte e muda a menor geografia de estado para município entre rodadas. A comparação usa a interseção comum; correspondência só com tabela documentada em HIS-02; sem tabela, a série é quebrada ou a célula é fora do universo. Não se agrega unidade remota em silêncio. |
| **Série restrita ou sub-representada** | §5.3; §6.1; §6.2; §2.1–§2.2 | IPUMS (licença individual), HMD (dados de entrada), Seshat (privados e CC BY-SA) e Pop-72/IBGE/RAIS (termos por recurso) têm uso condicionado; inventários, 1960 do Norte, RAIS formal, PNAD 14+, HMD sem Brasil e UCDP com limiar são sub-representados. O catálogo registra a restrição ou a omissão, usa só a forma permitida e não conclui sobre a população inteira; usos inadequados estão excluídos com alternativa em §6.2. |

## 8. Evidência dos critérios, limites e reversão

### 8.1 Evidência dos critérios de aceite

| Critério ou exigência | Onde está |
| --- | --- |
| Cada variável tem procedência, unidade, denominador e uso permitido | §4: as tabelas têm colunas "Fonte e versão", "Unidade", "Denominador" e "Uso permitido e redistribuição" em todas as linhas (INV, POP, WORK, ECON e POL); §2.1 define os rótulos de uso |
| Dados inadequados são excluídos com justificativa e alternativa | §6.2, tabela com motivo e alternativa para cada uso excluído; §2.1 e §2.2 explicam a origem da restrição |
| Origem, cobertura, incerteza, direitos de uso e termos de redistribuição | §3, fichas S-01 a S-10 (campos "Origem e versão", "Cobertura", "Incerteza e limites", "Direitos e redistribuição"); §2.1 e §2.2; colunas "Cobertura", "Incerteza" e "Uso permitido" do §4 |
| Populações omitidas identificadas | §6.1; campo "Populações omitidas" de cada ficha do §3; §5.3 |
| Versões, unidade de observação, omissões e restrições por fonte | §3 e §4; §5 (cobertura e fronteiras); §6.1 |
| Catálogo de variáveis, licenças, definições e lacunas sem microdados pessoais | §3, §4, §5 e §6; §1.2 e §2.2; [eval/history/README.md](<../../eval/history/README.md>) |
| Separação entre observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto | §1.4 (tabela de tipos); §1.5; marcação "APROX" e "hipótese" no texto; §6.2 separa o que é observação do que é exclusão de uso |
| Lista de testes revisada com a seção que resolve cada caso | §7, com "Ano sem censo", "Limite geográfico alterado" e "Série restrita ou sub-representada" |
| Conclusões fora das regras ativas até proposta separada de calibração | §1.2, §1.5 e §8.3; nenhuma regra, formato, campanha ou artefato de `eval/` foi alterado |
| Fontes conferidas e coerentes com as decisões | §3, §9; links em [docs/README.md](<../README.md>), [ADR 0033](<../architecture/adr/0033-village-and-world.md>) e [validação histórica](<historical-validation.md>) |

### 8.2 Limites e riscos

- **Catálogo de metadados, não de dados.** Nenhum arquivo bruto, microdado ou tabela restrita foi
  baixado para o repositório. Os agregados citados vêm de R12 e do artigo; os exemplos são
  sintéticos.
- **Termos são datados.** As conferências foram em 2026-12-18; algumas páginas oficiais
  responderam `HTTP 403` ao acesso automatizado e termos por tabela (Pop-72, IBGE, RAIS) ficaram
  pendentes. HIS-02 deve reabrir cada termo no ponto de uso; o status "a verificar" não é
  permissão.
- **Incerteza de disponibilidade por rodada.** Para IPUMS e Seshat, a disponibilidade e a
  definição exata de cada variável por amostra/release devem ser confirmadas no catálogo de
  variáveis e no codebook. "Horas" e "tenencia" só existem onde a pergunta ou o código de fato
  existirem.
- **Fontes podem mudar ou sair do ar.** A HMD e o UCDP publicam versões e revisões; a Seshat
  atualiza a API; Pop-72 tem versões original e corrigida. O catálogo registra versão/data e
  manda fixar; não supõe estabilidade nem silencia revisão.
- **Sem conclusão empírica.** Este documento não mede a vila, não testa hipótese, não escolhe
  entre explicações rivais e não autoriza parâmetro. A ausência de uma fonte (por exemplo,
  tecnologia, tempo de trabalho histórico, coerção) é fora do universo ou inconclusiva, não
  refutação.
- **Licença de dados e licença de código são distintas.** A licença MIT do repositório não
  alcança textos, pesos ou bases de terceiros; a autoria do artigo não transforma inventários
  individuais em dataset aberto; CC BY-SA da Seshat impõe obrigações a derivados.
- **Omissões não quantificadas.** Sub-registro, seleção de inventários, informalidade e eventos
  abaixo do limiar não têm um número único no catálogo; HIS-02 deve tratá-los com limites e
  máscaras, não com zero.
- **Custos e decisões futuras.** Licenças, pedidos de acesso, extrações e eventual aquisição de
  microdados licenciados não foram executados; dependem de HIS-02 e de decisão própria.

### 8.3 Reversão

Reverter este PR remove o catálogo, o arquivo de
[eval/history/README.md](<../../eval/history/README.md>) e os links acrescentados em
[docs/README.md](<../README.md>), [ADR 0033](<../architecture/adr/0033-village-and-world.md>),
[validação histórica](<historical-validation.md>), [ROADMAP](<../../ROADMAP.md>) e
[diário](<../planning/build-log.md>); não restaura nem migra regra, formato, dado, campanha ou
artefato de avaliação, que não foram tocados. Nenhuma fonte foi baixada para o repositório, de
modo que a reversão não depende de apagar dados. Se uma fonte se mostrar inadequada depois, a
correção é uma nota datada que restringe o uso e indica a alternativa, preservando a versão
anterior; a condição de bloqueio de HIS-01 continua sendo a de BASE-04 §4.4.

## 9. Referências

- [Produto](<../product.md>), [direção da vila](<../product.md#9-direção-de-produto-para-a-vila>) e
  [contrato observável da vila](<../architecture/village.md>); [ADR 0033](<../architecture/adr/0033-village-and-world.md>).
- [Validação histórica](<historical-validation.md>) (BASE-04) e [avaliação](<evaluation.md>).
- [Prompt HIS-01](<../planning/prompts/HIS-01.md>), [HIS-02](<../planning/prompts/HIS-02.md>),
  [HIS-03](<../planning/prompts/HIS-03.md>), [HIS-04](<../planning/prompts/HIS-04.md>) e
  [HIS-05](<../planning/prompts/HIS-05.md>).
- [Pesquisa incorporada](<../planning/research-findings.md>), [revisão independente](<../planning/research-audit-2026-12-18.md>)
  e [pedido de pesquisa](<../planning/deep-research.md>).
- R12 do [estudo](<../studies/AI-Fantasy-Pesquisa.md#r12--o-que-a-história-consegue-testar>).
- Fontes externas consultadas em 2026-12-18:
  - [Maddison Project Database 2023](<https://www.rug.nl/ggdc/historicaldevelopment/maddison/releases/maddison-project-database-2023?lang=en>) e
    [DOI 10.34894/INZBF2](<https://doi.org/10.34894/INZBF2>).
  - HMD, [disponibilidade](<https://mortality.org/Data/DataAvailability>) e [acordo de uso](<https://mortality.org/Data/UserAgreement>).
  - IPUMS International, [termos](<https://international.ipums.org/international/terms.shtml>) e
    [amostras](<https://international.ipums.org/international-action/sample_details>).
  - [Pop-72 na Base dos Dados](<https://basedosdados.org/dataset/1eeb071e-cfe0-4a32-a664-8e86fcb49971>),
    [pacote de pipelines](<https://github.com/basedosdados/pipelines/blob/main/models/br_ufmg_censo_demografico_1872/README.md>)
    e [termos da Base dos Dados](<https://basedosdados.org/terms?section=terms>).
  - IBGE, [Registro Civil](<https://www.ibge.gov.br/estatisticas/sociais/populacao/9110-estatisticas-do-registro-civil.html>)
    e [PNAD Contínua, edição 37526](<https://www.ibge.gov.br/estatisticas/sociais/trabalho/2511-np-pnadcontinua/17270-pnad-continua.html?edicao=37526>).
  - MTE, [RAIS 2024](<https://www.gov.br/trabalho-e-emprego/pt-br/assuntos/estatisticas-trabalho/rais/rais-2024/rais-2024-1/apresentacao-rais-2024-complementar.pdf>).
  - UCDP, [downloads](<https://ucdp.uu.se/downloads/>) e [definições](<https://www.uu.se/en/department/peace-and-conflict-research/research/ucdp/ucdp-definitions>).
  - Seshat, [dados](<https://seshatdatabank.info/data>), [termos](<https://seshat-db.com/terms/current/>) e
    [repositório Polaris](<https://github.com/Seshat-Global-History-Databank/build_polaris_dataset>).
  - Valentin, Motta e Costa (2013), [DOI 10.1590/S0101-90742013000200008](<https://doi.org/10.1590/S0101-90742013000200008>).
  - [Beheim et al. (2021)](<https://doi.org/10.1038/s41586-021-03655-4>) e
    [retratação de Whitehouse et al. (2021)](<https://doi.org/10.1038/s41586-021-03656-3>),
    referidas em R12 como advertência sobre códigos ausentes.
