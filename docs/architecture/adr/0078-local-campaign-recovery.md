# ADR 0078 — Restaurar campanhas em um destino local novo

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** [ENT-01](<../../planning/prompts/ENT-01.md>),
  [ARQ-03](<0045-village-chunked-storage.md>),
  [ARQ-04](<0047-independent-village-branches.md>) e
  [OBSERV-01](<0073-village-observatory.md>)

## Contexto

Conversas e vilas guardam arquivos e regras diferentes sob a mesma pasta de
dados. Uma cópia de bytes pode estar completa e ainda exigir uma versão ausente
do motor. Uma publicação interrompida pode deixar peças sem revisão confirmada.

## Decisão

Adotar um utilitário local de inspeção, cópia, migração e restauração fora do
servidor. O servidor fica parado durante a operação. O inventário segue apenas
os caminhos validados de campanha e a história confirmada pelo índice.
Os caminhos dos arquivos são obtidos dos leitores e dos IDs válidos. Cada
leitor confere os próprios formatos, versões, estados e sorteios.

A mídia de referência 1 guarda um inventário de bytes com dependências. A mídia
2 acrescenta provas de história e de continuação. Migrar constrói uma segunda
mídia que preserva os arquivos e identifica sua origem. A cópia só fica visível
depois da conferência do conteúdo preparado, seguida da troca do manifesto e da
publicação do diretório. O destino precisa ser novo e independente da origem.
A reabertura da conversa e a da vila mantêm os mesmos contratos anteriores.

## Consequências

O operador precisa de espaço para duas versões durante a migração. Uma revisão
sem leitor ou perfil disponível permanece intocada e exige o leitor compatível.
A conferência de integridade pressupõe um compromisso guardado separadamente.
O utilitário trabalha no disco local e exclui configurações, modelos e dependências.
Para reverter, seguir o [procedimento de recuperação](<../../engineering/campaign-recovery.md>)
na cópia anterior e conservar ambas as mídias.
