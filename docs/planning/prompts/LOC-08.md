# LOC-08 — Medir ganho e fidelidade na troca de escala

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 104 de 136.
- **Pré-requisito** — [LOC-07](<LOC-07.md>) integrada e comprovada.
- **Branch** — `test/loc-08-qualify-regional-return`.
- **Título do PR** — `test(loc): qualify regional return`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Histórias detalhadas ocultadas, previsões congeladas, amostras cegas e limites por estrato.
- **Entrega** — Matriz de validade, suporte, qualidade e custo por faixa de utilização.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Ocultar dez anos de trajetórias detalhadas reservadas. Comparar previsões antes de revelar totais, reconstruções condicionadas e referência simples. Somar preparação, certificação, tentativas rejeitadas, leitura fria e retorno. Separar igualdade de fatos conhecidos da distribuição de escolhas ainda livres.

## Testes obrigatórios

1. Contrastar cidade isolada, fronteira intensiva e migração líquida.
2. Verificar uma falha proposital de custo que desapareceria ao excluir tentativas rejeitadas.
3. Repetir a volta na ordem oposta e confrontar fatos obrigatórios.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O domínio mínimo regional definido no protocolo passa os limites de suporte, erro e custo total com zero quebra contábil.
- [ ] Toda faixa reprovada fica excluída e a falta de aprovação do domínio mínimo bloqueia a expansão.
- [ ] A análise rejeita a variante que só cumpre o custo ao remover tentativas de certificação sem êxito.

## Evidência e retomada

Anexar parecer cego por estrato, tentativas e custo ponta a ponta. Reabrir o primeiro mecanismo que perdeu suporte ou vantagem.

**Bloqueio.** Qualquer pendência em `LOC-08` impede [ESC-01](<ESC-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
