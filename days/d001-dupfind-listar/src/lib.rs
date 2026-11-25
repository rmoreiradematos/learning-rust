//! Dia 001 — dupfind, parte 1: listar arquivos e agrupar por tamanho.
//!
//! Arquivos com tamanho único nunca podem ser duplicados, então o primeiro
//! filtro é barato: só metadata, sem ler conteúdo. O hash fica para o dia 002.
//!
//! Regra: nada de `unwrap()` neste arquivo. Todo erro sobe com `?`.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

/// Todos os arquivos regulares abaixo de `root`, recursivamente (sem diretórios).
/// `root` inexistente = `Err`, nunca panic.
///
/// Dica: crate `walkdir`. Um `walkdir::Error` vira `io::Error` com `io::Error::other`.
pub fn list_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    todo!("t01, t02")
}

/// Agrupa os caminhos pelo tamanho do arquivo em bytes.
///
/// `paths` chega por valor: cada `PathBuf` pode ser MOVIDO para dentro do mapa, sem clone.
/// Dica: `path.metadata()?.len()` e `entry(..).or_default()`.
pub fn group_by_size(paths: Vec<PathBuf>) -> io::Result<HashMap<u64, Vec<PathBuf>>> {
    todo!("t03")
}

/// Tamanhos que PODEM ter duplicados: 2+ arquivos e tamanho > 0.
/// Retorna `(tamanho, quantidade)`, ordenado pelo desperdício potencial,
/// `tamanho * (quantidade - 1)`, do maior para o menor.
///
/// Repare: recebe `&HashMap` (empréstimo). Você lê o mapa sem tomar posse dele.
pub fn candidates(groups: &HashMap<u64, Vec<PathBuf>>) -> Vec<(u64, usize)> {
    todo!("t04, t05")
}
