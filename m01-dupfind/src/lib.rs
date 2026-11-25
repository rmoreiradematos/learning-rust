//! Módulo 01 — dupfind: acha arquivos duplicados numa pasta.
//!
//! Estratégia (a mesma do `fdupes`/`jdupes`):
//! 1. Agrupa os arquivos por tamanho (barato: só metadata).
//! 2. Só calcula o hash SHA-256 de quem tem tamanho repetido.
//! 3. Arquivos com o mesmo hash são duplicados.
//!
//! Regra do módulo: nada de `unwrap()` aqui dentro. Todo erro sobe com `?`.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

/// Lista todos os arquivos regulares abaixo de `root`, recursivamente.
/// Ignora diretórios e symlinks. `root` inexistente = `Err`, nunca panic.
///
/// Dica: crate `walkdir`. Um `walkdir::Error` vira `io::Error` com `io::Error::other`.
pub fn list_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    todo!("t01, t09")
}

/// Agrupa caminhos pelo tamanho do arquivo em bytes.
///
/// Dica: `path.metadata()?.len()` e a API `entry(..).or_default()` do HashMap.
/// Repare que `paths` chega por valor (owned): os PathBuf podem ser movidos para dentro do mapa.
pub fn group_by_size(paths: Vec<PathBuf>) -> io::Result<HashMap<u64, Vec<PathBuf>>> {
    todo!("t02")
}

/// SHA-256 do conteúdo do arquivo, em hexadecimal minúsculo (64 caracteres).
/// Leia em blocos (ex.: 64 KiB) para não carregar arquivos grandes inteiros na memória.
///
/// Dica: crate `sha2` — `Sha256::new()`, `update(&buf[..n])`, `finalize()`.
/// Para o hex: `format!("{b:02x}")` em cada byte.
pub fn hash_file(path: &Path) -> io::Result<String> {
    todo!("t03, t04")
}

/// Grupos de arquivos com conteúdo idêntico (só grupos com 2+ arquivos).
/// Cada grupo vem ordenado por caminho, e a lista de grupos também.
/// Arquivos vazios são ignorados.
pub fn find_duplicates(root: &Path) -> io::Result<Vec<Vec<PathBuf>>> {
    todo!("t05, t06, t07, t09")
}

/// Bytes desperdiçados: em cada grupo, mantém um arquivo e soma o tamanho dos outros.
pub fn wasted_bytes(groups: &[Vec<PathBuf>]) -> io::Result<u64> {
    todo!("t08")
}
