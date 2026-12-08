use nomes_personalizados::*;

#[test]
fn styles_and_frames() {
    assert_eq!(estilizar("Ana", "bolha").unwrap(), "Ⓐⓝⓐ");
    assert_eq!(estilizar("Zé 7", "negrito").unwrap(), "𝐙𝐞\u{301} 𝟕");
    assert_eq!(estilizar("Ana", "cursiva-negrito").and_then(|t| moldura(&t, "asas")).unwrap(), "꧁𝓐𝓷𝓪꧂");
    assert_eq!(estilizar("ab", "invertida").unwrap(), "qɐ");
    assert_eq!(estilos().len(), 20);
    assert_eq!(molduras().len(), 10);
}

#[test]
fn accents_kept() {
    let t = estilizar("Conceição", "sans-negrito").unwrap();
    assert!(t.contains('\u{327}') && t.contains('\u{303}'));
}

#[test]
fn mix_skips_spaces() {
    assert_eq!(misturar("ab c", &["bolha", "negrito"]).unwrap(), "ⓐ𝐛 ⓒ");
}

#[test]
fn errors() {
    assert_eq!(estilizar("a", "x"), Err(Erro::EstiloDesconhecido("x".into())));
    assert!(moldura("a", "x").is_err());
    assert_eq!(Erro::MolduraDesconhecida("x".into()).to_string(), "moldura desconhecida: x");
}

#[test]
fn generated_list_is_unique_and_rich() {
    let v = gerar_nomes("Lucas");
    assert!(v.len() >= 30);
    let mut t: Vec<_> = v.iter().map(|n| n.texto.clone()).collect();
    t.sort();
    t.dedup();
    assert_eq!(t.len(), v.len());
}

#[test]
fn utf16_count() {
    assert_eq!(contar_utf16("𝓐𝓷𝓪"), 6);
    assert_eq!(contar_utf16("Ana"), 3);
}
