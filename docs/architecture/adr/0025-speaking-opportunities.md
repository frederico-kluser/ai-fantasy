# ADR 0025 — Pesar oportunidades observadas de falar

- **Status** — Proposto em GRP-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, S04, PR #73

## Contexto

Um personagem presente pode deixar de falar antes de concorrer ao turno.
Os rastros registravam a pontuação final e o resultado do sorteio. Para observar
a causa, é necessário registrar o que cada pessoa ouviu, a oportunidade que
reconheceu e seus próprios riscos percebidos.

## Decisão

O motor soma os seguintes ajustes inteiros antes de verificar o limiar do turno.

| Fator | Contribuição |
| --- | --- |
| Abertura | +550 após uma pergunta pública percebida diretamente nos últimos 12 ticks |
| Pausa | +250 a partir de quatro ticks de silêncio consecutivo |
| Familiaridade | +350 para o tópico de interesse da última pista direta recente |
| Risco | −1 a cada 12 pontos-base da maior ameaça entre presenças percebidas |
| Hierarquia conhecida | −1 a cada 20 pontos-base de dependência e medo somados, para a relação de autoridade de maior efeito |

O motor considera uma pessoa percebida quando está à vista ou ao alcance da voz
normal. Os rótulos `BOSS` e `MENTOR` vêm do vínculo da própria pessoa. Uma pergunta
sussurrada ou sobre segredo fica fora da abertura pública. A percepção parcial
permite reconhecer a presença e limita o acesso ao tópico e à pergunta.

O rastro registra a pontuação e os fatores individuais. A elegibilidade continua
sujeita ao limiar e à saída em curso. A escolha depende do sorteio existente.
A seleção do autor e o ato efetivamente realizado podem ser consultados separadamente.

Quando uma intervenção atravessa o turno de um devedor, o efeito social pressupõe
percepção direta. Se a intervenção é um relato que menciona alguém que o devedor
já reconhece como ameaçador em pelo menos 6.000 pontos-base, o efeito fica limitado
à vontade de reconhecimento. Outros ouvintes podem perceber a mesma intervenção
como uma interrupção comum.

## Consequências

- A hierarquia depende de um vínculo conhecido. Um superior ainda desconhecido
  pode deixar de inibir a fala até que o próprio personagem reconheça essa relação.
- A inspeção de presença acrescenta trabalho proporcional ao quadrado do elenco
  em cada decisão. O benchmark e o rastro da coorte acompanham esse custo.
- O prazo de resposta continua em 12 ticks. Encerramentos `ALONE` e `SILENCE`
  mantêm seus critérios. O cálculo de oportunidade influencia a chance de alcançar
  cada desfecho.

## Alternativas consideradas

- **Distribuir a palavra em cotas** — produz equilíbrio de turnos mesmo quando
  timidez ou necessidade de calar são relevantes.
- **Usar a posição no grupo e o tom global** — mostra reações imediatas ao estado
  do mundo sem distinguir a perspectiva de quem ouviu.

## Verificação

Compare a mesma pergunta com e sem uma autoridade percebida. Troque a pergunta
oculta sob uma perspectiva fragmentária e verifique igualdade da oportunidade.
Aplique a mesma intervenção a quem percebe e a quem desconhece o risco indicado.
Use o replay remoto para verificar a execução das obrigações e os desfechos.

## Referências

- [Modelo de simulação](<../simulation-model.md#11-vontade-de-agir-turnos-silêncio-e-saída>)
- [Cenário S04 e GRP-01](<../../../ROADMAP.md#grp-01>)
