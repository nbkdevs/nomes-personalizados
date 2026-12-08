use std::io::{IsTerminal, Read};
use std::process::ExitCode;

use nomes_personalizados as np;

const HELP: &str = "nomes-personalizados 1.0.0
Gera nomes personalizados (letras Unicode + molduras) para nicks.

Uso:
  nomes-personalizados \"Seu nome\"                 lista de nomes prontos
  nomes-personalizados \"Seu nome\" -e bolha        um estilo
  nomes-personalizados \"Seu nome\" -e gotica -m asas
  nomes-personalizados \"Seu nome\" -x bolha,negrito  mistura estilos letra a letra
  nomes-personalizados --lista                    estilos e molduras
Opções: -e/--estilo, -m/--moldura, -x/--misturar, -c/--contar, -l/--lista, -h/--help";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut estilo, mut mold, mut mix, mut contar, mut texto) = (None, None, None, false, Vec::new());
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => { println!("{HELP}"); return ExitCode::SUCCESS; }
            "-V" | "--version" => { println!("1.0.0"); return ExitCode::SUCCESS; }
            "-l" | "--lista" => {
                println!("Estilos:");
                for s in np::estilos() {
                    println!("  {:<22} {}", s.id, np::estilizar("Nome", s.id).unwrap_or_default());
                }
                println!("Molduras:");
                for f in np::molduras() {
                    println!("  {:<22} {}Nome{}", f.id, f.left, f.right);
                }
                return ExitCode::SUCCESS;
            }
            "-e" | "--estilo" => estilo = args.next(),
            "-m" | "--moldura" => mold = args.next(),
            "-x" | "--misturar" => mix = args.next(),
            "-c" | "--contar" => contar = true,
            _ => texto.push(a),
        }
    }
    let mut nome = texto.join(" ");
    if nome.is_empty() && !std::io::stdin().is_terminal() {
        let _ = std::io::stdin().read_to_string(&mut nome);
        nome = nome.trim_end_matches('\n').to_string();
    }
    if nome.is_empty() {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    }
    let result = (|| -> Result<Vec<(String, String)>, np::Erro> {
        if estilo.is_none() && mold.is_none() && mix.is_none() {
            return Ok(np::gerar_nomes(&nome).into_iter().map(|n| (n.receita, n.texto)).collect());
        }
        let mut t = match (&mix, &estilo) {
            (Some(m), _) => np::misturar(&nome, &m.split(',').collect::<Vec<_>>())?,
            (None, Some(e)) => np::estilizar(&nome, e)?,
            _ => nome.clone(),
        };
        if let Some(m) = &mold {
            t = np::moldura(&t, m)?;
        }
        Ok(vec![(String::new(), t)])
    })();
    match result {
        Ok(rows) => {
            for (r, t) in rows {
                let n = if contar { format!("  ({} caracteres)", np::contar_utf16(&t)) } else { String::new() };
                if r.is_empty() { println!("{t}{n}"); } else { println!("{r:<34} {t}{n}"); }
            }
            ExitCode::SUCCESS
        }
        Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
    }
}
