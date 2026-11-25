# learning-rust

Rust do básico ao avançado: cada módulo é uma ferramenta que resolve algo real no meu computador. Os testes vêm escritos e falhando. O módulo só termina com o CI verde (`fmt`, `clippy -D warnings` e testes).

Este repositório também é o meu diário do desafio de 120 dias de código. A parte de Web3 (Solana/Anchor) fica em outro repo, a partir do módulo 7.

## Trilha

| # | Projeto | Conceitos | Status |
| --- | --- | --- | --- |
| 01 | [`dupfind`](m01-dupfind): acha arquivos duplicados | Ownership, borrow, `Result`, `HashMap`, I/O em blocos | Em andamento |
| 02 | `diskdu`: o que ocupa meu disco | Structs, enums, traits, CLI com `clap`, `thiserror` | — |
| 03 | `logscan`: filtro de logs sem cópia | Iteradores, closures, lifetimes | — |
| 04 | `dupfind` paralelo + benchmark | Threads, `rayon`, channels, `Send`/`Sync` | — |
| 05 | `pricesvc`: serviço HTTP com cache | `tokio`, `axum`, timeouts, `tracing`, testes async | — |
| 06 | `procwatch`: monitor de processos | Profiling, alocação, noções de `unsafe` | — |

## Como rodar

```sh
cargo test -p m01-dupfind          # testes de um módulo
cargo test -p m01-dupfind t03      # um teste só
cargo run -p m01-dupfind -- ~/Downloads
```

## Diário dos 120 dias

| Dia | Data | O que fiz | Erros de compilador que apareceram |
| --- | --- | --- | --- |
| 1 | | | |
