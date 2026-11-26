# learning-rust

120 dias de Rust, um dia por pasta, do zero até protocolos, sistemas e blockchain. Cada dia é um crate independente em `days/`, com testes escritos antes do código e uma ferramenta que resolve algo do meu dia a dia.

O [currículo completo](CURRICULO.md) passa por fundamentos, terminal e teclado, concorrência, banco de dados, protocolos (TCP, UDP, DNS, HTTP e WebSocket feitos à mão), APIs, backend de blockchain, programas Anchor na Solana e sistemas (KV store, fila, gRPC).

O CI roda `fmt`, `clippy -D warnings` e os testes em todo push.

## Como funciona

A CLI [`trilha`](trilha) conduz o desafio:

```sh
cargo install --path trilha    # uma vez só

trilha hoje --abrir    # mostra o desafio do dia e abre a pasta no editor
trilha watch           # roda os testes de novo a cada arquivo salvo
trilha check           # fmt + clippy + testes, igual ao CI
trilha done --push     # marca o dia como feito, atualiza este README, commit e push
trilha lista           # os 120 dias e o progresso
```

Sem a CLI, cada dia roda com o cargo direto:

```sh
cargo test -p d001-dupfind-listar
cargo run  -p d001-dupfind-listar -- ~/Downloads
```

## Track dos 120 dias

<!-- trilha:inicio -->

**0 de 120 dias feitos.**

| Dia | Data | Projeto | Conceitos | Status |
| --- | --- | --- | --- | --- |
| 001 |  | [dupfind: listar e agrupar por tamanho](days/d001-dupfind-listar) | Ownership, borrow, Result e ? | 🔨 Em andamento |

<!-- trilha:fim -->
