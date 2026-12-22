# POP-01 — Distribuir os fundadores sem arredondar pessoas

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 033 de 136.
- **Pré-requisito** — [GEO-08](<GEO-08.md>) integrada e comprovada.
- **Branch** — `feat/pop-01-seed-founding-cohorts`.
- **Título do PR** — `feat(pop): seed founding cohorts`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — População solicitada, pesos de coorte, faixa etária, época e localidades elegíveis.
- **Entrega** — Cadastro individual e censo inicial reconstituível por localidade e grupo.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Converter proporções em contagens inteiras pelo método de maiores restos com desempate canônico. Atribuir idades, datas de nascimento, condições iniciais e localidade na GPU. Tratar 100 a 300 como faixas do ensaio, sem impor teto aos nascimentos futuros.

## Testes obrigatórios

1. Distribuir 101 pessoas por quatro grupos iguais e obter 26, 25, 25 e 25 na ordem definida.
2. Repetir a fundação de 300 com páginas menores e comparar cadastros.
3. Recusar pesos nulos em todos os grupos ou idade fora do perfil.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A soma de todos os grupos e localidades é a população pedida e cada pessoa tem um identificador estável.
- [ ] Datas, faixas e parâmetros iniciais satisfazem o catálogo de regras congelado.
- [ ] No vetor de 101 habitantes, a única unidade excedente vai para o grupo previsto pelo desempate publicado.

## Evidência e retomada

Anexar censo e resíduos por grupo. Em resto perdido, corrigir a distribuição antes de sortear atributos.

**Bloqueio.** Qualquer pendência em `POP-01` impede [POP-02](<POP-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
