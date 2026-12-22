# LOC-06 — Reconstruir obrigações, cotidiano e vida mental

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 102 de 136.
- **Pré-requisito** — [LOC-05](<LOC-05.md>) integrada e comprovada.
- **Branch** — `feat/loc-06-reconstruct-private-routines`.
- **Título do PR** — `feat(loc): reconstruct private routines`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — História demográfica candidata, obrigações, agenda e projeções privadas por data.
- **Entrega** — Sequência completa de atividades e decisões compatível com todas as janelas.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Reunir horários, contratos, moradias e posses em janelas conjuntas. Reaplicar as regras pessoais na ordem de conhecimento de cada pessoa. Usar fatos posteriores apenas para restringir a reconstrução. Conservar rumores como relatos, incluindo quando o relato for falso. Conferir exposição e uso do tempo.

## Testes obrigatórios

1. Forçar dois empregos simultâneos incompatíveis e excluir a combinação.
2. Preservar a ignorância sobre uma cláusula até a data da notícia.
3. Reconstruir uma década com 1.825 reflexões em 3.650 dias do controle permutável.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O intervalo reexecutado respeita compromissos e restrições pessoais e chega aos mesmos totais externos.
- [ ] Nenhuma decisão local usa dados futuros, inventa parentesco ou corrige saldo por efeito sem causa.
- [ ] O controle permutável produz exatamente 1.825 reflexões em 3.650 dias, sem violar o suporte do último dia.

## Evidência e retomada

Anexar uma rotina completa, linha de informações e contas. Em contradição, retroceder até a primeira janela aberta, preservando fatos já fixados.

**Bloqueio.** Qualquer pendência em `LOC-06` impede [LOC-07](<LOC-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
