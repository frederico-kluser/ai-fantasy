# ADR 0031 — Pesar intervenções por testemunhas

- **Status** — Proposto em MED-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0025, ADR 0029, S03

## Contexto

Uma testemunha pode apoiar alguém ou tentar esclarecer um conflito. A
conveniência de intervir depende do que ela observou, da relação com as
pessoas envolvidas e da oportunidade de falar.

## Decisão

O motor busca até 12 atos recentes da fatia. Uma ameaça ou acusação
diretamente percebida nos últimos 18 ticks pode dar motivo de intervenção
quando os dois envolvidos ainda estão presentes. O observador deve ser uma
terceira pessoa. A leitura usa a perspectiva da sua cópia e o tipo de ato que
ela ouviu.

A nota da MAT-01 combina tensão, relação, oportunidade, segurança percebida
e autocontrole, com pesos 3, 2, 2, 2 e 1. As forças iniciais de tensão de
ameaça e acusação são 7500 e 5500. Relação usa o maior afeto, confiança ou
respeito dirigido a uma das partes. Oportunidade usa o alcance normal e
considera a obrigação própria de responder. Segurança vem da ameaça
percebida pela testemunha e autocontrole vem do próprio traço efetivo.

| Estratégia do observador | Ato existente | Parcela na utilidade |
| --- | --- | --- |
| Apoiar a pessoa afetada | `OFFER HELP` dirigido a ela | Termo da MAT-01, acrescido de 1200 quando positivo |
| Esclarecer | `ASK` ou `CHAT` sobre o episódio, sem agressão | 850 mais metade do termo da MAT-01 quando positivo |
| Preservar distância | `WITHDRAW` com o autor da ameaça como alvo | O oposto do termo da MAT-01 quando negativo |
| Aguardar | Escolha ordinária do motor | Zero |

Uma nota positiva habilita propor ajuda ou mencionar o episódio. Cada
intervenção precisa ser candidata válida e concorre no sorteio.
Nos 12 ticks seguintes a uma pergunta ou oferta dirigida às mesmas partes,
o termo de nova intervenção é zero. O intervalo protege a oportunidade de
resposta dos demais. O diagnóstico da própria testemunha conserva a pista e
o valor de cada fator.

## Consequências

- O apoio pode favorecer o lado da pessoa com quem a testemunha tem laços.
  A leitura e a resposta de cada participante continuam autônomas.
- A política usa os atos existentes e interpreta pouca informação. Gestos
  ambíguos e conflitos velados exigem outros controles de avaliação.
- O intervalo também limita tentativas que teriam ajudado. A janela
  pós-intervenção mede recusas, escalada, iniciativa e saída, além de silêncio.
