# Dia 001 — `dupfind`, parte 1: listar e agrupar

**Entrega do dia:** rodar `cargo run -p d001-dupfind-listar -- ~/Downloads` e ver quantos arquivos você tem e quais tamanhos se repetem. Os 5 testes passando.

## Conceitos

| Conceito | Onde |
| --- | --- |
| Ownership e move | `group_by_size(paths: Vec<PathBuf>)` move cada caminho para o mapa |
| Borrow | `list_files(&Path)` e `candidates(&HashMap<..>)` só leem |
| `PathBuf` vs `&Path` | Dono vs empréstimo, como `String` vs `&str` |
| `Result`, `?`, `io::Error` | Nenhum `unwrap` no `lib.rs` |
| Iteradores | `candidates`: `filter`, `map`, `collect`, `sort_by` |

## Passo a passo

1. **Quiz (5 min), de cabeça:** depois de `for path in paths { .. }`, dá para usar `paths`? E depois de `for path in &paths`?
2. `cargo test -p d001-dupfind-listar` e veja os 5 falharem.
3. Implemente na ordem: `t01` → `t05`. Um por vez: `cargo test -p d001-dupfind-listar t03`
4. Leia cada erro do compilador inteiro antes de mexer. Anote os códigos E0xxx no diário.
5. Parte 2: a CLI em `src/main.rs`.
6. `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test`, depois commit.

## Registro

- Tempo gasto:
- Erros de compilador que apareceram:
- Resultado no meu `~/Downloads`:
