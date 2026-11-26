//! `trilha`: a CLI que conduz o desafio de 120 dias.
//!
//! - `trilha hoje [--abrir]`  mostra o desafio do dia (e abre a pasta no editor)
//! - `trilha teste [DIA]`     roda os testes do dia
//! - `trilha watch [DIA]`     roda os testes de novo a cada arquivo salvo
//! - `trilha check [DIA]`     fmt + clippy + testes (o que o CI vai rodar)
//! - `trilha done [DIA]`      valida, marca o dia como feito, atualiza o README e faz o commit
//! - `trilha lista`           mostra os 120 dias e o progresso

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

const ARQUIVO: &str = "trilha.toml";
const CABECALHO: &str =
    "# Currículo e progresso dos 120 dias. Lido e atualizado pela CLI `trilha`.\n\n";
const README_INICIO: &str = "<!-- trilha:inicio -->";
const README_FIM: &str = "<!-- trilha:fim -->";

#[derive(Parser)]
#[command(name = "trilha", about = "Conduz o desafio de 120 dias de Rust")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Mostra o desafio de hoje
    Hoje {
        /// Abre a pasta do dia no editor (TRILHA_EDITOR, zed ou code)
        #[arg(long)]
        abrir: bool,
    },
    /// Roda os testes do dia
    Teste { dia: Option<u32> },
    /// Roda os testes de novo a cada arquivo salvo (Ctrl+C para sair)
    Watch { dia: Option<u32> },
    /// fmt + clippy + testes, igual ao CI
    Check { dia: Option<u32> },
    /// Valida, marca como feito, atualiza o README e faz o commit
    Done {
        dia: Option<u32>,
        /// Faz `git push` depois do commit
        #[arg(long)]
        push: bool,
    },
    /// Lista os 120 dias
    Lista,
    /// Usado pelo CI: roda o check de todos os dias já feitos
    #[command(hide = true)]
    Ci,
}

#[derive(Serialize, Deserialize)]
struct Trilha {
    dia: Vec<Dia>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Dia {
    n: u32,
    bloco: String,
    titulo: String,
    conceitos: String,
    pasta: String,
    status: String,
    data: String,
}

impl Dia {
    fn crate_name(&self) -> Option<&str> {
        Path::new(&self.pasta).file_name()?.to_str()
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("erro: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<bool> {
    let cli = Cli::parse();
    let raiz = achar_raiz()?;
    let mut trilha = carregar(&raiz)?;

    match cli.cmd {
        Cmd::Hoje { abrir } => {
            let dia = escolher(&trilha, None)?;
            mostrar_dia(&trilha, &dia);
            if abrir {
                abrir_editor(&raiz, &dia)?;
            }
            Ok(true)
        }
        Cmd::Teste { dia } => {
            let dia = escolher_com_pasta(&trilha, dia)?;
            Ok(rodar_testes(&raiz, &dia, true)?.ok)
        }
        Cmd::Watch { dia } => {
            let dia = escolher_com_pasta(&trilha, dia)?;
            watch(&raiz, &dia)
        }
        Cmd::Check { dia } => {
            let dia = escolher_com_pasta(&trilha, dia)?;
            check(&raiz, &dia)
        }
        Cmd::Done { dia, push } => {
            let dia = escolher_com_pasta(&trilha, dia)?;
            if !check(&raiz, &dia)? {
                println!(
                    "\nO dia {:03} ainda não passa no check. Nada foi commitado.",
                    dia.n
                );
                return Ok(false);
            }
            concluir(&raiz, &mut trilha, dia.n, push)?;
            Ok(true)
        }
        Cmd::Lista => {
            listar(&trilha);
            Ok(true)
        }
        Cmd::Ci => {
            let mut ok = true;
            for dia in trilha.dia.iter().filter(|d| d.status == "feito") {
                ok &= check(&raiz, dia)?;
            }
            Ok(ok)
        }
    }
}

fn achar_raiz() -> Result<PathBuf> {
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join(ARQUIVO).exists() {
            return Ok(dir);
        }
        if !dir.pop() {
            bail!("não achei {ARQUIVO}; rode a trilha dentro do repo learning-rust");
        }
    }
}

fn carregar(raiz: &Path) -> Result<Trilha> {
    let texto = fs::read_to_string(raiz.join(ARQUIVO)).context("lendo trilha.toml")?;
    toml::from_str(&texto).context("trilha.toml inválido")
}

fn salvar(raiz: &Path, trilha: &Trilha) -> Result<()> {
    let texto = toml::to_string(trilha)?;
    fs::write(raiz.join(ARQUIVO), format!("{CABECALHO}{texto}"))?;
    Ok(())
}

/// Sem número: o primeiro dia que ainda não está feito.
fn escolher(trilha: &Trilha, n: Option<u32>) -> Result<Dia> {
    let achado = match n {
        Some(n) => trilha.dia.iter().find(|d| d.n == n),
        None => trilha.dia.iter().find(|d| d.status != "feito"),
    };
    match achado {
        Some(d) => Ok(d.clone()),
        None if n.is_none() => bail!("os 120 dias estão feitos. Parabéns!"),
        None => bail!("dia {} não existe no currículo", n.unwrap_or_default()),
    }
}

fn escolher_com_pasta(trilha: &Trilha, n: Option<u32>) -> Result<Dia> {
    let dia = escolher(trilha, n)?;
    if dia.pasta.is_empty() {
        bail!(
            "a pasta do dia {:03} ainda não foi preparada. Peça ao Claude: \"prepara o dia {:03}\"",
            dia.n,
            dia.n
        );
    }
    Ok(dia)
}

fn feitos(trilha: &Trilha) -> usize {
    trilha.dia.iter().filter(|d| d.status == "feito").count()
}

fn mostrar_dia(trilha: &Trilha, dia: &Dia) {
    let total = trilha.dia.len();
    let feitos = feitos(trilha);
    let barra: String = (0..30)
        .map(|i| {
            if i * total < feitos * 30 {
                '█'
            } else {
                '░'
            }
        })
        .collect();
    println!("\n  Dia {:03}/{total}  ·  {}", dia.n, dia.bloco);
    println!("  {}\n", dia.titulo);
    println!("  Conceitos: {}", dia.conceitos);
    if dia.pasta.is_empty() {
        println!(
            "  Pasta:     ainda não preparada (peça ao Claude: \"prepara o dia {:03}\")",
            dia.n
        );
    } else {
        println!("  Pasta:     {}", dia.pasta);
        println!("  Leia:      {}/README.md", dia.pasta);
        println!("\n  Próximos passos: trilha watch  →  trilha check  →  trilha done --push");
    }
    println!("\n  [{barra}] {feitos}/{total} dias feitos\n");
}

fn abrir_editor(raiz: &Path, dia: &Dia) -> Result<()> {
    if dia.pasta.is_empty() {
        return Ok(());
    }
    let caminho = raiz.join(&dia.pasta);
    let candidatos: Vec<String> = match std::env::var("TRILHA_EDITOR") {
        Ok(e) => vec![e],
        Err(_) => vec!["zed".into(), "code".into(), "cursor".into()],
    };
    for editor in candidatos {
        if Command::new(&editor).arg(&caminho).spawn().is_ok() {
            println!("  Abrindo no {editor}…");
            return Ok(());
        }
    }
    println!("  Nenhum editor encontrado. Defina TRILHA_EDITOR (ex.: export TRILHA_EDITOR=zed).");
    Ok(())
}

struct Resultado {
    ok: bool,
    passou: u32,
    falhou: u32,
}

fn cargo(raiz: &Path, args: &[&str]) -> Result<std::process::Output> {
    Command::new("cargo")
        .args(args)
        .current_dir(raiz)
        .output()
        .context("não consegui rodar o cargo; o Rust está instalado?")
}

fn rodar_testes(raiz: &Path, dia: &Dia, mostrar_saida: bool) -> Result<Resultado> {
    let pkg = dia.crate_name().context("pasta do dia inválida")?;
    let saida = cargo(raiz, &["test", "-p", pkg, "--color", "always"])?;
    let stdout = String::from_utf8_lossy(&saida.stdout);
    let stderr = String::from_utf8_lossy(&saida.stderr);
    if mostrar_saida {
        print!("{stderr}{stdout}");
    }
    let (mut passou, mut falhou) = (0, 0);
    for linha in stdout.lines().filter(|l| l.contains("test result:")) {
        passou += numero_antes(linha, " passed");
        falhou += numero_antes(linha, " failed");
    }
    let ok = saida.status.success();
    let total = passou + falhou;
    if total > 0 {
        println!("\n  Dia {:03}: {passou}/{total} testes passando", dia.n);
    } else if !ok {
        println!(
            "\n  Dia {:03}: não compilou ainda. Leia o primeiro erro inteiro.",
            dia.n
        );
    }
    Ok(Resultado { ok, passou, falhou })
}

fn numero_antes(linha: &str, sufixo: &str) -> u32 {
    linha
        .find(sufixo)
        .and_then(|fim| linha[..fim].rsplit(|c: char| !c.is_ascii_digit()).next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn ultima_modificacao(dir: &Path) -> SystemTime {
    let mut mais_recente = SystemTime::UNIX_EPOCH;
    let Ok(entradas) = fs::read_dir(dir) else {
        return mais_recente;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.ends_with("target") {
            continue;
        }
        let t = if caminho.is_dir() {
            ultima_modificacao(&caminho)
        } else {
            entrada
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        };
        mais_recente = mais_recente.max(t);
    }
    mais_recente
}

fn watch(raiz: &Path, dia: &Dia) -> Result<bool> {
    let pasta = raiz.join(&dia.pasta);
    let mut visto = SystemTime::UNIX_EPOCH;
    loop {
        let agora = ultima_modificacao(&pasta);
        if agora > visto {
            visto = agora;
            print!("\x1B[2J\x1B[H");
            println!(
                "  trilha watch · dia {:03} · {}  (Ctrl+C para sair)\n",
                dia.n, dia.titulo
            );
            let r = rodar_testes(raiz, dia, true)?;
            if r.ok && r.falhou == 0 && r.passou > 0 {
                println!("  Tudo verde. Próximo passo: trilha check");
            }
        }
        thread::sleep(Duration::from_millis(700));
    }
}

fn check(raiz: &Path, dia: &Dia) -> Result<bool> {
    let pkg = dia.crate_name().context("pasta do dia inválida")?;
    println!("\n  Check do dia {:03}\n", dia.n);

    let fmt = cargo(raiz, &["fmt", "-p", pkg, "--check"])?
        .status
        .success();
    println!("  {} cargo fmt", marca(fmt));
    if !fmt {
        println!("      rode `cargo fmt -p {pkg}` e confira o diff");
    }

    let clippy = cargo(
        raiz,
        &["clippy", "-p", pkg, "--all-targets", "--", "-D", "warnings"],
    )?;
    let clippy_ok = clippy.status.success();
    println!("  {} cargo clippy -D warnings", marca(clippy_ok));
    if !clippy_ok {
        print!("{}", String::from_utf8_lossy(&clippy.stderr));
    }

    let testes = rodar_testes(raiz, dia, false)?;
    println!(
        "  {} cargo test ({} passando, {} falhando)",
        marca(testes.ok),
        testes.passou,
        testes.falhou
    );

    Ok(fmt && clippy_ok && testes.ok)
}

fn marca(ok: bool) -> &'static str {
    if ok { "✓" } else { "✗" }
}

fn hoje() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn concluir(raiz: &Path, trilha: &mut Trilha, n: u32, push: bool) -> Result<()> {
    let data = hoje();
    let mut titulo = String::new();
    let mut pasta = String::new();
    for d in trilha.dia.iter_mut() {
        if d.n == n {
            d.status = "feito".into();
            d.data = data.clone();
            titulo = d.titulo.clone();
            pasta = d.pasta.clone();
        }
    }
    if let Some(prox) = trilha.dia.iter_mut().find(|d| d.status == "pendente") {
        prox.status = "em andamento".into();
    }
    salvar(raiz, trilha)?;
    atualizar_readme(raiz, trilha)?;

    let git = |args: &[&str]| -> Result<bool> {
        Ok(Command::new("git")
            .args(args)
            .current_dir(raiz)
            .status()?
            .success())
    };
    git(&["add", &pasta, ARQUIVO, "README.md"])?;
    let msg = format!("Dia {n:03}: {titulo}");
    if !git(&["commit", "-m", &msg])? {
        bail!("o git commit falhou");
    }
    println!("\n  Dia {n:03} feito e commitado: \"{msg}\"");
    if push {
        if git(&["push"])? {
            println!("  Push feito. Confira o CI no GitHub.");
        } else {
            println!("  O push falhou. Rode `git push` à mão.");
        }
    } else {
        println!("  Falta só: git push");
    }
    println!(
        "  {}/{} dias feitos. Amanhã: trilha hoje\n",
        feitos(trilha),
        trilha.dia.len()
    );
    Ok(())
}

fn atualizar_readme(raiz: &Path, trilha: &Trilha) -> Result<()> {
    let caminho = raiz.join("README.md");
    let readme = fs::read_to_string(&caminho)?;
    let (Some(ini), Some(fim)) = (readme.find(README_INICIO), readme.find(README_FIM)) else {
        bail!("README.md sem os marcadores {README_INICIO} / {README_FIM}");
    };
    let mut tabela = format!(
        "{README_INICIO}\n\n**{} de {} dias feitos.**\n\n| Dia | Data | Projeto | Conceitos | Status |\n| --- | --- | --- | --- | --- |\n",
        feitos(trilha),
        trilha.dia.len()
    );
    for d in trilha.dia.iter().filter(|d| d.status != "pendente") {
        let projeto = if d.pasta.is_empty() {
            d.titulo.clone()
        } else {
            format!("[{}]({})", d.titulo, d.pasta)
        };
        let status = if d.status == "feito" {
            "✅ Feito"
        } else {
            "🔨 Em andamento"
        };
        tabela.push_str(&format!(
            "| {:03} | {} | {} | {} | {} |\n",
            d.n, d.data, projeto, d.conceitos, status
        ));
    }
    tabela.push('\n');
    let novo = format!("{}{}{}", &readme[..ini], tabela, &readme[fim..]);
    fs::write(caminho, novo)?;
    Ok(())
}

fn listar(trilha: &Trilha) {
    let mut bloco = "";
    for d in &trilha.dia {
        if d.bloco != bloco {
            bloco = &d.bloco;
            println!("\n  {bloco}");
        }
        let m = match d.status.as_str() {
            "feito" => "✓",
            "em andamento" => "▶",
            _ => "·",
        };
        println!("   {m} {:03}  {}", d.n, d.titulo);
    }
    println!("\n  {}/{} dias feitos\n", feitos(trilha), trilha.dia.len());
}

#[cfg(test)]
mod tests {
    use super::numero_antes;

    #[test]
    fn le_resumo_do_cargo_test() {
        let l = "test result: FAILED. 3 passed; 2 failed; 0 ignored; 0 measured";
        assert_eq!(numero_antes(l, " passed"), 3);
        assert_eq!(numero_antes(l, " failed"), 2);
    }
}
