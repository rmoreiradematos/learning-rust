# learning-rust

120 dias de Rust, um dia por pasta. Cada dia é um crate independente em `days/`, com testes escritos antes do código e uma entrega que roda de verdade. Do básico a backend de baixo nível (streaming, redes, armazenamento) e sistemas.

O CI roda `fmt`, `clippy -D warnings` e testes em todo push.

## Como rodar um dia

```sh
cargo test -p d001-dupfind-listar        # testes do dia
cargo test -p d001-dupfind-listar t03    # um teste só
cargo run  -p d001-dupfind-listar -- ~/Downloads
```

## Trilha

| Fase | Dias | Projetos |
| --- | --- | --- |
| 1. Fundamentos | 1–14 | `dupfind`, `diskdu`, `logscan`, `dupfind` paralelo |
| 2. Backend de baixo nível | 15–40 | chat TCP, HTTP na mão, ingestão em streaming com backpressure, rate limit, serviço `axum` |
| 3. Sistemas de dados | 41–65 | KV store com log, cache LRU, fila estilo Kafka, gRPC, otimização com profiler |
| 4. Web3 | 66–95 | em [`rust-web3`](#): cofre, escrow, leilão, indexador on-chain |
| 5. Capstone | 96–120 | sistema completo + contribuição open source |

## Track dos 120 dias

| Dia | Data | Pasta | Conceito | Testes | Status |
| --- | --- | --- | --- | --- | --- |
| 001 | | [`d001-dupfind-listar`](days/d001-dupfind-listar) | Ownership, borrow, `Result` | 0/5 | Em andamento |
