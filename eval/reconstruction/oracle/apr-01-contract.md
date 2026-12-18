# Contrato de âncoras, classes, suporte e proveniência para APR-01

> **Entrega de RET-00 · 2026-12-18.** Este contrato destila o oráculo finito de
> [RET-00](<README.md>) para [APR-01](<../../../docs/planning/prompts/APR-01.md>). Ele fixa o
> que uma janela de aprendizado deve reter, o que não pode virar exemplo e como distinguir
> existência, peso, esgotamento e erro de contrato. A especificação está em
> [oráculo finito de reconstrução](<../../../docs/engineering/reconstruction-oracle.md>).

## 1. Âncoras

**Definição.** Âncora é uma entrada pública, tipada e datada que fixa um fato, um total, uma
presença, uma posse ou uma mensagem antes da reconstrução. Ela não escolhe uma escolha interna
nem cria um efeito fora da fase declarada. Cada âncora guarda:

| Campo | Conteúdo |
| --- | --- |
| `id` | Identificador estável e único da operação. |
| `kind` | `identity-date`, `event`, `total`, `presence-absence`, `asset-custody`, `private-message` ou `prohibition`. |
| `subject` | Identidade estável da pessoa, do bem ou do par alcançado. |
| `place` | Localidade(s) implicada(s), quando o fato é local. |
| `effectiveTime` | Instante ou janela em que o fato vale, em ordem declarada. |
| `value` | Inteiro, razão, enumeração ou certificado tipado; nunca prosa. |
| `source` | Recibo, certificado ou registro externo que sustenta o valor. |
| `phase` | Fase ou autoridade que aplica a âncora; o recebimento pode ser anterior à ocorrência, mas o efeito não retroage. |
| `version` | Versão do esquema, das regras e do oráculo que interpretam a âncora. |

**Regras de uso.** Âncoras são idempotentes e validam-se por esquema antes de qualquer efeito.
Um conteúdo diferente com a mesma chave é conflito, não sobrescrita. A âncora de um boato fixa
a existência da mensagem e da data de recebimento; a verdade do conteúdo só é obrigatória
quando outra evidência a estabelece. A retratação é fato novo e não apaga o recebimento
anterior. Um total de janela, um certificado de união e uma certidão de óbito são âncoras
públicas; a escolha interna ainda livre não é. Uma premissa textual, uma legenda ou uma saída
de modelo não são âncoras e não podem fixar um resultado.

**Exemplos fixados pelo oráculo.**

- Década: certificados de união A–C e de óbito de D fixam CD; certificado de união A–B com
  B ausente no ano 5 é inconciliável com a separação presencial.
- F7: transferência de E para B no ano 4, em Porto, com o mesmo recibo da viagem; a posse
  acompanha B no retorno do ano 6; não há segunda transferência sem reaquisição.
- Reflexão: `r = 1.825` reflexões requeridas em `n = 3.650` dias permutáveis; a regra `r/n`
  depende da permutabilidade, que é uma premissa do modelo, não uma âncora livre.
- Trinta dias: total de cuidado 12, ao menos 8 dias de trabalho até o dia 20, viagem nos dias
  10 a 12, rumor recebido antes do dia 6 e, quando presente, retratação recebida antes do dia
  16. Essas são as únicas âncoras que variam entre as três variantes; as margens de viagem,
  trabalho e cuidado são as mesmas.

## 2. Classes

**Definição.** Classe é a partição das histórias admissíveis pelas âncoras e restrições
comuns. Para cada classe, APR-01 deve conservar o identificador, o suporte (quantas histórias
com massa positiva), a massa exata e a origem. Classes com contagens iguais não têm,
necessariamente, massas iguais.

| Controle | Classes | Suporte | Massa exata |
| --- | --- | ---: | --- |
| Década livre | CC, CD, DC, DD | 4 no total | 3/16, 9/16, 1/16, 3/16 |
| Década com A–C e óbito de D | CD | 1 | 1 |
| Década com união A–B fixada | nenhuma | 0 | — (impossível provado) |
| Reflexão de 1 a 9 dias | `(n, r)`, com `0 ≤ r ≤ n` | `C(n, r)` por classe; 1.022 caminhos e 54 classes | `1/C(n, r)` por caminho; soma 1 por classe |
| Trinta dias, cada variante | padrões aceitos pelas margens | 16.378.752 por variante | as tabelas de [thirty-day-bridge.json](<thirty-day-bridge.json>) |
| Trinta dias, cuidado no dia 16 | subclasse dos padrões aceitos | 7.126.912 por variante | numeradores condicionais em [thirty-day-bridge.json](<thirty-day-bridge.json>) |

**Uso no aprendizado.** Uma classe não se mistura com outra; um total igual não autoriza
colapsar classes. No caso de 30 dias, os três variantes têm exatamente os mesmos 16.378.752
padrões e a mesma margem, mas a probabilidade direta de aceite varia de 3,5305% a 22,8284% e
a chance condicionada de cuidado no dia 16 varia de 39,1405% a 63,3840% conforme a memória e
a retratação. A classe retida deve incluir a regra de peso e a sequência de informação, não
somente o total final.

## 3. Suporte

Uma história tem suporte positivo apenas se todas as âncoras, regras diretas, elegibilidade,
calendário, saldos, perspectiva e eventos obrigatórios passarem e sua massa direta for maior
que zero. O suporte é um conjunto enumerado ou provado por esgotamento, não uma amostra:

- **Candidato válido:** existe uma história completa que passa nas verificações. Ela prova
  existência e pode ser publicada se for a escolhida; não prova que a distribuição foi
  amostrada corretamente.
- **Impossibilidade provada:** o domínio inteiro foi esgotado com massa zero. O resultado é o
  suporte vazio e o núcleo mínimo do conflito; não se completa a lacuna com prosa, nem se
  ajusta o último estado para fechar a conta.
- **Esgotamento inconclusivo:** o orçamento terminou antes de esgotar o domínio e sem
  candidato. O suporte permanece desconhecido e não há publicação.
- **Erro de contrato:** a entrada viola o esquema ou uma regra de posse/identidade/modelo (por
  exemplo, segunda venda de F7 ou `r/n` com dias não permutáveis). Não é conflito de âncoras
  nem exemplo negativo de história; a operação é recusada antes de entrar no domínio.

Suporte vazio provado, suporte não esgotado e contrato inválido são estados distintos e nunca
se convertem em exemplo negativo de aprendizado. Nenhuma tentativa publica fração do intervalo:
ou o candidato é inteiro, ou não há candidato.

## 4. Proveniência

Cada janela de APR-01 deve conservar, no mínimo:

| Campo | Regra |
| --- | --- |
| `origin` | `direct` ou `reconstructed`; uma história reconstruída nunca é marcada como direta. |
| `oracleVersion` | `reconstruction-oracle-v1` e versão das regras/esquemas; versão desconhecida não ganha leitura permissiva. |
| `anchors` | Lista completa de âncoras com `id`, `kind`, valor, fonte, fase e versão; cada restrição ligada à janela é recuperável. |
| `classes` / `support` | Identificador das classes, suporte e massa exata ou intervalo declarado; sem converter incerteza em taxa. |
| `seedFamily` | Semente, ramo e família de derivados; irmãos de ramo não cruzam treino e reserva. |
| `direction` | Frente e reverso concordam; o verificador independente é parte da proveniência quando aplicável. |
| `decision` | `valid-candidate`, `proved-impossible`, `inconclusive` ou `contract-error`; só os válidos entram como exemplo positivo. |
| `hash` | Hash canônico do registro de artefato e das versões; o hash muda com conteúdo ou versão. |

Somente histórias diretas independentes e suas agregações verificadas entram no treino de
transições; histórias reconstruídas são identificáveis e ficam fora do treino direto. Um
candidato rejeitado ou uma testemunha privada não escolhe a distribuição nem a biografia
pública. Repetições de consulta sucessiva em ordens diferentes (Vale/Porto) devem devolver a
mesma projeção e o mesmo hash; a ordem de leitura não desempata escolhas.

## 5. Exemplos impossíveis e não exemplos

| Caso | Classificação | Evidência e uso por APR-01 |
| --- | --- | --- |
| União A–B fixada com B ausente no ano 5 e separação presencial no Vale | impossibilidade provada | Suporte 0; núcleo de cinco restrições em [minimal-restrictions.json](<minimal-restrictions.json>). Pode ilustrar restrição, nunca transição. |
| Segunda venda de F7 por E sem reaquisição | erro de contrato | `ASSET_NOT_HELD`; o balanço populacional permanece fechado, mostrando que saldo não substitui posse. Não é exemplo negativo de história. |
| Janelas com F7 em C no fim e F7 em D no começo | impossibilidade provada | Núcleo `window-1-end:F7=C`, `window-2-start:F7=D`, `single-holder-at-instant`; certificados locais isolados não bastam para unir janelas. |
| Ponte com total de cuidado 20 e ao menos 8 dias de trabalho até o dia 20 | impossibilidade provada | Núcleo `care-total:20` e `min-work-through-day-20:8`; margens iguais às da referência, mas sem padrão viável. |
| `r/n` com dias não permutáveis | erro de contrato | `NON_PERMUTABLE_DAYS`; o modelo de permutabilidade não se aplica e não se publica probabilidade. |
| Orçamento curto antes de esgotar o domínio | inconclusivo | Não é impossibilidade nem exemplo negativo; registrar o custo e manter o domínio em avaliação. |
| Consulta Porto–Vale em vez de Vale–Porto | não é impossibilidade | As duas ordens produzem a mesma projeção e o mesmo hash; divergência seria erro de observador. |
| `bool` do rumor ou da retratação | âncora de mensagem, não de verdade | Fixar só a existência e a data de recebimento; não impor o conteúdo sem outra evidência. |

## 6. O que cada janela retém

Para cada janela de APR-01, o mínimo é: âncoras e restrições completas; classes e suporte com
ações; massa exata ou origem da massa condicionada; proveniência e versão; famílias de seeds e
partições; distinção entre direto e reconstruído; e o registro dos casos impossíveis ou
inconclusivos separado do conjunto de exemplos. Nenhum derivado de reserva entra em treino,
nenhum candidato parcial é publicado e nenhuma lacuna é preenchida com prosa, emoção,
parentesco ou transação de conveniência.
