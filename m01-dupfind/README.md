# Módulo 01 — `dupfind`

Acha arquivos duplicados numa pasta e mostra quanto espaço eles desperdiçam. No fim do módulo você roda na sua pasta Downloads e decide o que apagar.

## O que este módulo ensina

| Conceito | Onde aparece |
| --- | --- |
| Ownership e move | `group_by_size(paths: Vec<PathBuf>)` recebe os caminhos por valor e move cada um para o mapa |
| Borrow (`&Path`, `&[T]`) | `hash_file(&Path)` e `wasted_bytes(&[Vec<PathBuf>])` só leem |
| `String` vs `&str`, `PathBuf` vs `&Path` | Dono vs empréstimo, o mesmo par em dois tipos |
| `Result`, `?` e `io::Error` | Nenhum `unwrap` no `lib.rs` |
| `HashMap::entry().or_default()` | Agrupar sem `if contains_key` |
| Leitura em blocos | `hash_file` com buffer fixo de 64 KiB |

## Como fazer (meta: 2 a 3 horas)

1. **Quiz de 5 minutos.** Antes de abrir o código, responda de cabeça: o que acontece com `paths` depois de `for path in paths { ... }`? E com `for path in &paths`?
2. **Rode os testes e veja tudo falhar:** `cargo test -p m01-dupfind`
3. **Implemente na ordem dos testes:** `t01` → `t09`. Rode um por vez: `cargo test -p m01-dupfind t03`
4. **Leia cada erro do compilador inteiro** antes de mudar qualquer coisa. Anote no diário os códigos (E0xxx) que apareceram.
5. **Parte 2:** a CLI em `src/main.rs`. Rode na sua pasta Downloads de verdade.
6. **Feche com o CI verde:** `cargo fmt`, `cargo clippy --all-targets -- -D warnings` e `cargo test`.

Regra: a IA pode explicar um erro, mas não escreve o código por você.

## Desafios extras (opcionais)

- [ ] Ignore arquivos menores que `--min-size` bytes.
- [ ] Antes do SHA-256, compare só os primeiros 4 KiB. Meça com `hyperfine` se ficou mais rápido.
- [ ] Saída em JSON com `--json` (crates `serde` e `serde_json`).
