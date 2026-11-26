# Currículo dos 120 dias

Cada dia é uma pasta em `days/` com um crate que roda sozinho, testes escritos antes do código e uma ferramenta útil no dia a dia. A CLI `trilha` lê o arquivo `trilha.toml` e mantém este progresso.


## Fundamentos

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 001 | dupfind: listar e agrupar por tamanho | Ownership, borrow, Result e ? |
| 002 | dupfind: hash SHA-256 em streaming | I/O em blocos, buffers, crates |
| 003 | dupfind: CLI final com relatório | Argumentos, exit codes, stderr |
| 004 | diskdu: tamanho por pasta | Recursão, structs, métodos |
| 005 | diskdu: top N e tamanhos legíveis | Traits (Display), ordenação |
| 006 | diskdu: CLI com clap e erros tipados | clap, thiserror vs anyhow |
| 007 | tarefas: to-do que grava em JSON | serde, leitura e escrita de arquivo |
| 008 | tarefas: estados com enum | Enums com dados, match exaustivo |
| 009 | renomeia-fotos: nome pela data | Metadata, chrono, operações em lote |
| 010 | logscan: filtro de stdin linha a linha | BufRead, streaming de texto |
| 011 | logscan: parsing sem cópia | Lifetimes, &str, iteradores |
| 012 | revisão: refatorar os dias 1–11 | Generics, traits, drill de leitura |

## Terminal e teclado

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 013 | pomodoro: timer no terminal | std::time, loops, Duration |
| 014 | pomodoro: atalhos de teclado | crossterm, raw mode, eventos |
| 015 | pomodoro: interface TUI | ratatui, layout, estado da tela |
| 016 | gitdash: status de todos os repos | std::process::Command, saída de processos |
| 017 | gitdash: TUI navegável | Máquina de estados, eventos |
| 018 | clipboard: histórico da área de transferência | arboard, polling, persistência |
| 019 | sinais: encerramento limpo com Ctrl+C | signal-hook, Drop, RAII |
| 020 | trilha v2: melhorar a própria CLI | Testes de CLI (assert_cmd), refatoração |

## Concorrência e paralelismo

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 021 | hash paralelo com threads | std::thread, join, move |
| 022 | pipeline produtor e consumidor | mpsc, channels |
| 023 | estado compartilhado e deadlock proposital | Arc, Mutex, RwLock, Send e Sync |
| 024 | dupfind com rayon + benchmark | rayon, hyperfine, medir antes de otimizar |
| 025 | healthcheck dos teus sites em paralelo | tokio, reqwest, join_all |
| 026 | timeouts e retry com backoff | tokio::time, backoff exponencial |
| 027 | backup automático ao salvar | notify, eventos de arquivo |
| 028 | cancelamento e shutdown gracioso | select!, CancellationToken |

## Banco de dados

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 029 | estudo-db: horas de estudo no SQLite | rusqlite, SQL |
| 030 | migrações e transações | Migrations, ACID na prática |
| 031 | sqlx async com queries checadas | sqlx, pool de conexões |
| 032 | índices: medir uma consulta lenta | EXPLAIN, índices |
| 033 | importar e exportar CSV em streaming | csv, memória constante |
| 034 | estatísticas dos 120 dias pelo git log | Processos + banco + relatório |

## Protocolos

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 035 | TCP: servidor echo | std::net, sockets |
| 036 | TCP: chat com vários clientes | tokio, broadcast, desconexão |
| 037 | framing: protocolo binário com tamanho | Length-prefix, bytes |
| 038 | UDP: cliente DNS montando o pacote | Bytes na mão, big-endian |
| 039 | UDP: ler a resposta DNS | Parsing binário, compressão de nomes |
| 040 | scanner das portas da tua máquina | TCP connect, concorrência limitada |
| 041 | HTTP/1.1 na mão: parser de request | Parsing de protocolo texto |
| 042 | HTTP/1.1: respostas e keep-alive | Content-Length, chunked, limites |
| 043 | HTTP: servidor de arquivos estáticos | MIME, caminhos seguros |
| 044 | WebSocket do zero: handshake | SHA-1, base64, upgrade |
| 045 | WebSocket: frames, máscara e ping | Bits e bytes de um frame |
| 046 | WebSocket: live-reload das tuas notas | Juntando notify + WebSocket |
| 047 | HTTPS com rustls | TLS na prática, certificados |
| 048 | revisão: code review de protocolo | Drill cronometrado |

## APIs e backend

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 049 | API REST do rastreador de estudo | axum, rotas, extractors |
| 050 | validação e erros → status HTTP | thiserror, IntoResponse |
| 051 | autenticação com JWT | jsonwebtoken, middleware |
| 052 | request id e tracing | tower, tracing, spans |
| 053 | rate limit com token bucket | Middleware próprio, 429 |
| 054 | cache com TTL e LRU | moka, invalidação |
| 055 | pricesvc: o Drill B corrigido | Timeouts, join_all, sem lock em I/O |
| 056 | ingestão de 1 GB com backpressure | Canal limitado, memória constante |
| 057 | SSE e WebSocket com axum | Streaming para o cliente |
| 058 | testes de integração e carga | reqwest em testes, oha |
| 059 | Docker multi-stage e CI | Imagem pequena, pipeline |
| 060 | métricas e P99 | Prometheus, histogramas |

## Blockchain backend

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 061 | assinatura ed25519 | Hash, chave pública, assinar e verificar |
| 062 | base58 do zero e endereços Solana | Codificação, checksums |
| 063 | carteira de linha de comando | Gerar e guardar chave com segurança |
| 064 | cliente JSON-RPC na mão | getBalance, getSlot, serde |
| 065 | RPC confiável: retry e fallback | Vários provedores, rate limit |
| 066 | montar e assinar uma transferência | solana-sdk, blockhash |
| 067 | confirmação e finalidade | processed, confirmed, finalized |
| 068 | eventos on-chain em streaming | WebSocket do RPC, logsSubscribe |
| 069 | indexador v1: eventos no banco | Decodificar eventos, sqlx |
| 070 | indexador: reconexão e backfill | Idempotência, checkpoint |
| 071 | indexador: forks e reorg | Reprocessar sem duplicar |
| 072 | API sobre o indexador | axum + cache |
| 073 | Ethereum: logs e nonce | alloy, JSON-RPC, eventos |
| 074 | depósitos de exchange | Confirmações, crédito idempotente |
| 075 | saques: fila e taxas | Nonce, priority fees, retentativa |
| 076 | gateway de RPC | Cache, balanceamento, failover |
| 077 | gestão de chaves | KMS e HSM em conceito, separar quem assina |
| 078 | monitor de carteiras com alertas | Streaming + regras + notificação |
| 079 | revisão: system design de indexador | Desenho + defesa oral |
| 080 | revisão: code review de serviço Web3 | Drill cronometrado |

## Programas Anchor

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 081 | Anchor: programa contador | Setup, IDL, testes |
| 082 | contas e espaço | Discriminator, InitSpace |
| 083 | PDAs e seeds | Endereços derivados, bump |
| 084 | cofre: o Drill C corrigido | has_one, seeds por usuário |
| 085 | cofre: um teste por ataque | Testes de segurança |
| 086 | erros próprios e eventos | error_code, emit! |
| 087 | CPI com o System Program | CpiContext, invoke |
| 088 | tokens SPL e ATA | Mint, contas de token |
| 089 | escrow: criar o acordo | PDA dono do cofre |
| 090 | escrow: troca e cancelamento | new_with_signer, close |
| 091 | leilão: lances em token | Estado, validações |
| 092 | leilão: prazos e encerramento | Clock, close, casos de borda |
| 093 | indexar o leilão | Liga Anchor ao indexador |
| 094 | guarded wallet: política on-chain | Limites por período, allowlist |
| 095 | guarded wallet: agente que respeita a política | IA + Web3 |
| 096 | checklist de auditoria nos teus programas | Revisão de segurança |

## Sistemas

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 097 | log append-only (WAL) | fsync, escrita durável |
| 098 | KV store: índice em memória | Modelo Bitcask |
| 099 | KV store: sobreviver ao kill -9 | Recuperação após crash |
| 100 | KV store: compactação | Reescrita segura |
| 101 | cache LRU do zero | Lista + mapa, slab de índices |
| 102 | fila estilo Kafka: segmentos | Log particionado |
| 103 | fila: offsets e consumer groups | At-least-once |
| 104 | gRPC com tonic | Protobuf, streaming |
| 105 | profiling com flamegraph | Achar o gargalo |
| 106 | menos alocação, zero-copy | Bytes, criterion |
| 107 | unsafe e FFI básico | Chamar C, invariantes |
| 108 | revisão: system design de sistemas | Desenho + defesa oral |

## Capstone e open source

| Dia | Projeto | Conceitos |
| --- | --- | --- |
| 109 | capstone: arquitetura e escopo | Diagrama, decisões |
| 110 | capstone: programa do leilão final | Anchor |
| 111 | capstone: indexador final | Streaming + banco |
| 112 | capstone: API final | axum, cache, rate limit |
| 113 | capstone: front simples | Integração ponta a ponta |
| 114 | capstone: deploy na devnet | Docker, CI, link público |
| 115 | open source: compilar o Zed e achar a issue | Ler codebase grande |
| 116 | open source: o fix | Reproduzir, corrigir, testar |
| 117 | open source: abrir o PR | Descrição, review, ajustes |
| 118 | mock: code review de entrevista | Cronometrado, em inglês |
| 119 | mock: system design de entrevista | Cronometrado, em inglês |
| 120 | vitrine: README do perfil e post dos 120 dias | Contar a história |
