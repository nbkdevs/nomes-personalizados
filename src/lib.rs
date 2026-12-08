//! # nomes-personalizados
//!
//! Gere **nomes personalizados** para nicks de jogos e redes sociais: o nome é convertido em
//! letras Unicode (bolha, quadrada, gótica, cursiva, negrito...) e pode ganhar molduras como
//! `꧁ ꧂` ou `★彡 彡★`. Sem dependências, sem rede.
//!
//! Para escolher e copiar estilos no navegador, veja o gerador de
//! [Nomes personalizados](https://fontedeletra.com/letras-diferentes/nomes-personalizados/).
//!
//! ```
//! use nomes_personalizados::{estilizar, gerar_nomes, moldura};
//!
//! assert_eq!(estilizar("Ana", "bolha").unwrap(), "Ⓐⓝⓐ");
//! assert_eq!(moldura("Ana", "asas").unwrap(), "꧁Ana꧂");
//! let nomes = gerar_nomes("Ana");
//! assert!(nomes.iter().any(|n| n.texto == "꧁𝓐𝓷𝓪꧂"));
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

mod styles;

/// A Unicode letter style (upper, lower and optional digit tables).
#[derive(Debug)]
pub struct Style {
    /// Identifier, e.g. `"bolha"`.
    pub id: &'static str,
    /// Display name in Portuguese.
    pub name: &'static str,
    /// Category, e.g. `"decorada"`.
    pub category: &'static str,
    upper: &'static [&'static str; 26],
    lower: &'static [&'static str; 26],
    digits: Option<&'static [&'static str; 10]>,
    reverse: bool,
}

/// A decorative frame placed around a name.
#[derive(Debug)]
pub struct Frame {
    /// Identifier, e.g. `"asas"`.
    pub id: &'static str,
    /// Display name in Portuguese.
    pub name: &'static str,
    /// Left decoration.
    pub left: &'static str,
    /// Right decoration.
    pub right: &'static str,
}

/// Errors returned by this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Erro {
    /// Unknown style id.
    EstiloDesconhecido(String),
    /// Unknown frame id.
    MolduraDesconhecida(String),
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erro::EstiloDesconhecido(s) => write!(f, "estilo desconhecido: {s}"),
            Erro::MolduraDesconhecida(s) => write!(f, "moldura desconhecida: {s}"),
        }
    }
}

impl std::error::Error for Erro {}

/// One generated name: which recipe made it and the text to copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NomeGerado {
    /// Recipe label, e.g. `"cursiva-negrito + asas"`.
    pub receita: String,
    /// The decorated name.
    pub texto: String,
}

/// All styles.
pub fn estilos() -> &'static [Style] {
    styles::STYLES
}

/// All frames.
pub fn molduras() -> &'static [Frame] {
    styles::FRAMES
}

fn find_style(id: &str) -> Result<&'static Style, Erro> {
    styles::STYLES.iter().find(|s| s.id == id).ok_or_else(|| Erro::EstiloDesconhecido(id.to_string()))
}

/// Splits common accented Latin letters (ç, ã, é...) into base letter + combining mark,
/// so the accent stays on the styled letter.
fn decompose(c: char) -> (char, Option<char>) {
    const TABLE: &[(char, char, char)] = &[
        ('à', 'a', '\u{300}'), ('á', 'a', '\u{301}'), ('â', 'a', '\u{302}'), ('ã', 'a', '\u{303}'), ('ä', 'a', '\u{308}'),
        ('è', 'e', '\u{300}'), ('é', 'e', '\u{301}'), ('ê', 'e', '\u{302}'), ('ë', 'e', '\u{308}'),
        ('ì', 'i', '\u{300}'), ('í', 'i', '\u{301}'), ('î', 'i', '\u{302}'), ('ï', 'i', '\u{308}'),
        ('ò', 'o', '\u{300}'), ('ó', 'o', '\u{301}'), ('ô', 'o', '\u{302}'), ('õ', 'o', '\u{303}'), ('ö', 'o', '\u{308}'),
        ('ù', 'u', '\u{300}'), ('ú', 'u', '\u{301}'), ('û', 'u', '\u{302}'), ('ü', 'u', '\u{308}'),
        ('ç', 'c', '\u{327}'), ('ñ', 'n', '\u{303}'), ('ý', 'y', '\u{301}'),
    ];
    let lower = c.to_lowercase().next().unwrap_or(c);
    for &(acc, base, mark) in TABLE {
        if acc == lower {
            let b = if c.is_uppercase() { base.to_ascii_uppercase() } else { base };
            return (b, Some(mark));
        }
    }
    (c, None)
}

fn map_char(c: char, s: &Style, out: &mut String) {
    match c {
        'A'..='Z' => out.push_str(s.upper[(c as u8 - b'A') as usize]),
        'a'..='z' => out.push_str(s.lower[(c as u8 - b'a') as usize]),
        '0'..='9' => match s.digits {
            Some(d) => out.push_str(d[(c as u8 - b'0') as usize]),
            None => out.push(c),
        },
        _ => out.push(c),
    }
}

fn apply(text: &str, s: &Style) -> String {
    let mut clusters: Vec<String> = Vec::new();
    for c in text.chars() {
        let (base, mark) = decompose(c);
        let mut cl = String::new();
        map_char(base, s, &mut cl);
        if let Some(m) = mark {
            cl.push(m);
        }
        clusters.push(cl);
    }
    if s.reverse {
        clusters.reverse();
    }
    clusters.concat()
}

/// Converts `text` into the style `style_id` (see [`estilos`]).
pub fn estilizar(text: &str, style_id: &str) -> Result<String, Erro> {
    Ok(apply(text, find_style(style_id)?))
}

/// Alternates styles letter by letter, e.g. `["bolha", "negrito"]` gives `Ⓐ𝐧ⓐ`.
/// Spaces and symbols do not advance the rotation.
pub fn misturar(text: &str, style_ids: &[&str]) -> Result<String, Erro> {
    let list: Vec<&Style> = style_ids.iter().map(|id| find_style(id)).collect::<Result<_, _>>()?;
    if list.is_empty() {
        return Ok(text.to_string());
    }
    let mut out = String::new();
    let mut i = 0;
    for c in text.chars() {
        let (base, mark) = decompose(c);
        if base.is_ascii_alphanumeric() {
            map_char(base, list[i % list.len()], &mut out);
            i += 1;
        } else {
            out.push(base);
        }
        if let Some(m) = mark {
            out.push(m);
        }
    }
    Ok(out)
}

/// Wraps `text` in a frame (see [`molduras`]).
pub fn moldura(text: &str, frame_id: &str) -> Result<String, Erro> {
    let f = styles::FRAMES
        .iter()
        .find(|f| f.id == frame_id)
        .ok_or_else(|| Erro::MolduraDesconhecida(frame_id.to_string()))?;
    Ok(format!("{}{}{}", f.left, text, f.right))
}

/// Length as Instagram/most apps count it (UTF-16 code units). `𝓐` counts 2.
pub fn contar_utf16(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Builds a ready-to-copy list of decorated names: every style, curated style + frame
/// combinations and a few letter-by-letter mixes.
pub fn gerar_nomes(nome: &str) -> Vec<NomeGerado> {
    let mut v = Vec::new();
    let mut push = |receita: String, texto: String| {
        if !v.iter().any(|n: &NomeGerado| n.texto == texto) {
            v.push(NomeGerado { receita, texto });
        }
    };
    const COMBOS: &[(&str, &str)] = &[
        ("cursiva-negrito", "asas"), ("gotica-negrito", "coroa"), ("bolha", "estrelas"), ("quadrada-escura", "raio"),
        ("sans-negrito", "colchetes"), ("pequenas", "brilho"), ("contorno", "espadas"), ("negrito-italico", "coracoes"),
        ("monoespacada", "tribal"), ("larga", "ondas"),
    ];
    for (s, f) in COMBOS {
        if let Ok(framed) = estilizar(nome, s).and_then(|t| moldura(&t, f)) {
            push(format!("{s} + {f}"), framed);
        }
    }
    for mix in [&["bolha", "bolha-escura"][..], &["quadrada", "quadrada-escura"], &["bolha", "negrito", "larga"],
                &["quadrada-escura", "bolha"]] {
        if let Ok(t) = misturar(nome, mix) {
            push(format!("mistura {}", mix.join("/")), t);
        }
    }
    for s in styles::STYLES {
        push(s.id.to_string(), apply(nome, s));
    }
    v
}
