# VIL-02 — Varredura integral e contatos indexados

O [plano de desenvolvimento](<../../eval/village/contacts/plan.json>) usa 100
fundadores de VIL-01, chave 2474 e 74 e cinco cortes. As 500 leituras produziram
a mesma lista de opções, descarte, ordem, peso, data futura, sorteio e intenção
nos dois métodos. A restauração do plano em JSON com listas invertidas deu o
mesmo resultado. Cada rodada cronometrada repetiu a assinatura da referência.

## Controles

A ocupação inicial se encerra em 1. A partir de 2, parentes diretos recebem
divulgações individuais. A pessoa 1 recebe uma notícia com a fonte 0 no segundo
100. Há 40 compromissos e o evento 701 reagendado na revisão 2 nos quatro
últimos cortes. No corte de cancelamentos, 20 das 40 primeiras entradas saem.
No corte denso, duas pessoas já estão em reunião. O último corte reúne um
familiar e seu descendente com outra pessoa após 630.720.000 segundos.
São leituras preparadas de estados. O relógio não executou 20 anos de atividade.

Cada par presente conta uma vez. Opções ativas e descartadas contam por
observador, sem a espera. As colunas de leitura contam linhas lógicas conforme
a [especificação](<../engineering/village-contacts.md>). A assinatura de entrada
inclui fundação, agenda, visitas, arquivo de notícias, impressões, plano, chave
e cena. A saída contém apenas as decisões, sem o custo da consulta.

| Corte | Pares | Ativas | Descartadas | Linhas integrais | Linhas do índice | Entrada | Saída |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| QUIET | 0 | 0 | 0 | 0 | 0 | `faf66789c46195f8` | `77c57bf875470e36` |
| FAIR | 1770 | 3542 | 50 | 21200 | 3692 | `3f17c5848cf0511b` | `7dc9820d173b29b1` |
| DENSE | 4950 | 9702 | 198 | 29200 | 10092 | `a8ac6ca546d73cca` | `84d866e67ad67590` |
| CANCELLED | 1 | 3 | 50 | 7600 | 76 | `70601cb4997deabc` | `a46ba21c1943e34e` |
| RETURN | 3 | 7 | 49 | 9700 | 100 | `4a9d22891e4dcc54` | `3728bd82d2999cb0` |

A varredura tem a mesma validação e a mesma regra de escolha. Os testes de
unidade conferem resultados específicos que a comparação sozinha não detecta.
No caso de dois prazos no mesmo segundo, o teste encontrou a ordem 501, 502.
A correção percorre a agenda em ordem de fase e registra 502, 501, com peso 5
para o único contato. O primeiro ensaio do verificador também distinguiu zero
de zero negativo no controle vazio. A fórmula de pares foi corrigida antes dos tempos.

## Custo

Mac mini M1 com oito núcleos e 16 GiB, Node 24.22.3, fila serial, pressão normal.
Um par de aquecimento descartado por corte, depois dez pares em ordem alternada.
Abertura inclui validação e construção. Consultas incluem as 100 decisões. A
assinatura é calculada depois do intervalo. Cada célula em ms traz a média
e o p95 empírico por posto superior, o máximo de dez observações. A última
coluna divide a média das consultas pelas opções ativas e converte em µs.

| Corte | Busca | Abertura, ms | Consultas, ms | Total, ms | µs por contato |
| --- | --- | ---: | ---: | ---: | ---: |
| QUIET | Integral | 0,488 / 1,041 | 0,344 / 0,684 | 0,832 / 1,682 | — |
| QUIET | Índice | 0,367 / 0,903 | 0,249 / 0,604 | 0,616 / 1,507 | — |
| FAIR | Integral | 1,270 / 3,610 | 1,178 / 2,386 | 2,448 / 5,368 | 0,333 |
| FAIR | Índice | 0,963 / 2,173 | 2,053 / 4,842 | 3,016 / 6,378 | 0,580 |
| DENSE | Integral | 1,026 / 2,272 | 4,107 / 10,814 | 5,133 / 12,691 | 0,423 |
| DENSE | Índice | 1,920 / 8,405 | 3,960 / 8,216 | 5,880 / 12,593 | 0,408 |
| CANCELLED | Integral | 0,628 / 1,073 | 0,508 / 0,952 | 1,136 / 2,000 | 169,456 |
| CANCELLED | Índice | 0,688 / 2,855 | 0,679 / 3,591 | 1,367 / 4,002 | 226,197 |
| RETURN | Integral | 0,965 / 4,419 | 0,590 / 1,497 | 1,555 / 5,286 | 84,282 |
| RETURN | Índice | 0,698 / 1,627 | 0,346 / 0,667 | 1,044 / 1,842 | 49,477 |

O índice leu menos linhas nos quatro cenários com atividade. O total médio
foi menor no dia tranquilo e no reencontro. Na feira, na concentração máxima
e nos cancelamentos, a abertura e as consultas juntas custaram mais com o índice.
Esta amostra pequena em máquina compartilhada não estabelece ganho geral de tempo.
Em particular, a lista de alternativas continua extensa quando todos estão presentes.

## Memória

Em outro processo, após descartar um lote, foram medidos cinco lotes de 24
índices vivos por corte. A variação de heap entre coletas explícitas, dividida
por 24, estima bytes retidos por índice. Os extremos mostram o ruído, mais visível
no controle vazio. Os bytes de origem medem apenas parentes divulgados, tarefas,
visitas e agenda em representação canônica. Não incluem arquivo e fundação.
Os picos RSS informados pelo Node foram 312160 KiB para tempos e 201264 KiB para memória.

| Corte | Origem em bytes | Mínimo | Mediana | Máximo |
| --- | ---: | ---: | ---: | ---: |
| QUIET | 2064 | 120 | 5964 | 6925 |
| FAIR | 13416 | 21777 | 22173 | 23602 |
| DENSE | 16803 | 23562 | 24128 | 25914 |
| CANCELLED | 7389 | 18053 | 18419 | 21784 |
| RETURN | 8976 | 18367 | 19029 | 20448 |

## Reprodução e limites

Com a raiz preparada para Node 24, execute em sequência, sem chave.

```sh
node scripts/eval/village-contacts.ts
node --expose-gc scripts/eval/village-contacts.ts --memory
```

As duas linhas de [observações](<../../eval/village/contacts/observations.jsonl>)
preservam as respectivas saídas. Tempos e memória variam. A comparação exige os
mesmos controles, as assinaturas e as contagens. Não há amostras confirmatórias,
chamadas a modelos, custo de navegador ou projeção anual nesta entrega.

- Base `cadd5e5b143b74d6cc98f6d744a356b67ddfcab7`, regras 0.12.0, presets 0.1.0.
- SHA-256 do plano `db0cc078b4838485bc289ee387525e578275d77463b43bc330155b9c8039d064`.
- SHA-256 das duas observações `24f3d93ee865663371a926c75f067ca22ac93ad4038a52dcdc5b2e6c81f772c6`.
- SHA-256 das fontes concatenadas `72951801dbc73862c61648aeddcf9fe33354e8d6d059c005396c999b8e37df9c`.
  Ordem em `packages/engine/src/village/` de `contact-frame.ts`, `contact-lookup.ts`,
  `contact-types.ts` e `contacts.ts`, seguida de `scripts/eval/village-contacts-fixture.ts`
  e `scripts/eval/village-contacts.ts`.

Para investigar uma divergência, conservar a entrada, usar a varredura e
registrar a primeira opção diferente antes de repetir o caso. As duas leituras
são descartáveis e não mudam a campanha. Ver [ADR 0074](<../architecture/adr/0074-village-contacts.md>).
