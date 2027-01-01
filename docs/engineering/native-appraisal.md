# Avaliação privada na GPU

## Plano de testes anterior à implementação

1. Receber a mesma recusa com leituras de perda, culpa própria, injustiça e ameaça. Conferir o produto 6.000 × 8.000 e a raiva de 3.600. Variar confiança, exposição e novidade. Cobrir os dez canais.
2. Comparar o corte direto a uma restauração em outro ponto da curva. Somar influências simultâneas antes de saturar. Conferir base, meia-vida e retorno.
3. Recusar repetição e outro destinatário sem publicar mudança. Comparar exercícios em um e em dois dias, consultar um ouvinte direto e uma pessoa alheia. Testar integridade do arquivo e da resposta.

## O que entra no diário

O programa 6 de [HCS1](<../architecture/adr/0100-society-pages.md>) reavalia até 64 percepções de uma pessoa. O coordenador mantém um [Mind](<../../crates/engine/src/appraisal.rs>) por pessoa e ramo. Ele registra em cada `Reading` o ato que o morador entendeu, a [cópia recebida](<native-recall.md>), o canal e a interpretação do morador no instante da entrega. Não há campo para o verdadeiro autor de uma mentira. Só o coordenador manipula o diário.

O número de recepção deve ser positivo e único nesse diário. Com uma única memória use o número do episódio. Ao juntar fontes, o coordenador mantém a correspondência estável de origem, instante e número local com o número de recepção. O reenvio usa o mesmo número. A GPU rejeita números repetidos, outra pessoa, campos inválidos e linhas fora de ordem. A ordem é por segundo e depois por número. O transporte rejeita recuo do corte e inserção retroativa. Uma nova linha no mesmo segundo reabre a soma inteira desse instante.

## Reação e recuperação

O [kernel](<../../kernels/src/society/appraisal.rs>) aplica a fidelidade ao módulo do impacto na meta e depois a confiança ao produto, com truncamento em cada escala de 10.000 pontos. Assim, perder 6.000 com fidelidade 8.000 e confiança plena dá força de 4.800. Atribuir 7.500 a outra pessoa explica 3.600 pontos de raiva. O restante da responsabilidade pode ser próprio ou desconhecido. A soma das duas parcelas conhecidas não ultrapassa 10.000.

| Canal | Contribuição da matriz v1 |
| --- | --- |
| Alegria | Força do ganho, salvo segurança ou reparação |
| Tristeza | Força da perda |
| Medo | Força ponderada pelo risco. Ameaça usa força plena e segurança a inverte. |
| Raiva | Perda atribuída a terceiros. Ofensa usa força plena e reparação a inverte. |
| Nojo, ciúme e tédio | Força da repulsa, exclusão ou inatividade respectiva |
| Surpresa e vergonha | Força ponderada por novidade e exposição. Sinal explícito do próprio canal usa força plena. |
| Culpa | Perda atribuída a si. Remorso explícito usa força plena. |

O diagnóstico privado registra a força e dez contribuições assinadas por recepção. Cada canal soma as linhas do segundo antes de limitar o nível a 0…10.000. Uma leitura ou uma soma sem mudança preserva a origem da curva. A recuperação segue os oito segmentos de [PSI-03](<village-emotions.md#acúmulo-e-recuperação>) em ritmo civil neutro. As meias-vidas são de 15 minutos para surpresa, duas horas para tédio e seis para os demais canais. Após 14 meias-vidas o desvio desaparece. As dez bases permanecem em 0…3.000.

## Autocontrole e próxima escolha

O ensaio restringe a [formação](<village-traits.md#calibração-sintética-e-janela-de-formação>) ao eixo de autocontrole, sensibilidade neutra e experiência direta de fidelidade plena. O coordenador registra o exercício e o canal com a percepção. A GPU exige identificador de exercício inédito, sinal de ±5.000 ou ±10.000 e taxa positiva, igual à parte inteira da importância dividida por dez. Um relato de fidelidade plena continua inelegível. A tendência se aproxima do sinal por essa taxa em pontos-base. A janela conta práticas alinhadas a partir de 6.000 em módulo e zera abaixo do limiar ou com sinal oposto.

Ao fechar o dia, pelo menos 30 práticas qualificadas e 86.400 segundos entre a primeira e a última movem o traço 500 pontos na direção da tendência e reiniciam a janela. A tendência perde 10% ao dia, ao menos um ponto até zerar. O autocontrole efetivo soma ao traço 30% da tendência, limitado a ±10.000.

Os pesos v1 dividem por dez, truncam em direção a zero e limitam o resultado a ±1.000. O peso de prudência usa medo mais tristeza menos alegria. O de hostilidade usa raiva menos culpa e menos autocontrole efetivo. São entradas privadas para a escolha posterior.

## Perspectiva e continuação

`Mind::observe` recebe o encontro confirmado no ramo e o ouvinte. O transporte confere o falante e o instante e obtém o canal do registro desse ouvinte. A GPU só libera uma pista quando houve escuta direta com tom percebido. A pista indica tensão se tristeza, medo, raiva, nojo, vergonha, culpa ou ciúme atingiu 5.000. Nos demais casos de escuta com tom indica calma. O observador não recebe o nome da emoção, a intensidade ou as causas.

HCA1 contém a assinatura ASCII, 16 palavras de cabeçalho e 21 por percepção, em `u32` little-endian, e a soma de verificação de 64 bits do [diário](<native-journal.md>). O limite de entrada é de 1.360 palavras e o de resposta é de 853. O arquivo guarda os parâmetros iniciais e as leituras privadas. A restauração valida o formato e reexecuta o diário na GPU. A soma detecta dano acidental. A origem e o isolamento entre ramos dependem do armazenamento de confiança.

## Reprodução

O [exemplo](<../../crates/engine/examples/check_appraisal.rs>) segue o [plano de despachos](<../../scripts/metal/plans/appraisal.py>) nas larguras 64, 128 e 256. Na revisão limpa, com o [perfil Metal](<native-metal.md#execução-local>), execute `bash scripts/metal/qualify.sh appraisal DIRETORIO_NOVO SHA_BASE` fora das demais provas físicas, indicando uma pasta externa à árvore. Confira o anexo com `python3 -B scripts/metal/record.py appraisal DIRETORIO_NOVO`.
