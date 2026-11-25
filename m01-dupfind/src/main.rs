//! CLI: `cargo run -p m01-dupfind -- ~/Downloads`
//!
//! Parte 2 do módulo (sem testes automáticos — o teste é rodar na sua máquina):
//! - Lê o diretório do primeiro argumento (`std::env::args().nth(1)`); sem argumento, usa ".".
//! - Imprime cada grupo de duplicados (um caminho por linha, linha em branco entre grupos).
//! - No fim: "N grupos, X.Y MB desperdiçados".
//! - Erro (pasta inexistente etc.): mensagem em stderr (`eprintln!`) e exit code 1
//!   (`std::process::exit(1)`), sem panic.

fn main() {
    todo!("parte 2 do módulo 01")
}
