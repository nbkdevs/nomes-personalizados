# nomes-personalizados

Gere **nomes personalizados** para nicks de Free Fire, PUBG, Discord, TikTok e Instagram: letras Unicode (bolha, quadrada, gótica, cursiva, negrito) com molduras como `꧁ ꧂`, `★彡 彡★` e `♛ ♛`. Biblioteca Rust + CLI, sem dependências e sem rede.

Prefere escolher no navegador, com tamanho e cor de prévia? Use o gerador de [Nomes personalizados](https://fontedeletra.com/letras-diferentes/nomes-personalizados/).

```text
cursiva-negrito + asas             ꧁𝓛𝓾𝓬𝓪𝓼 𝓖𝓪𝓶𝓮𝓻꧂
gotica-negrito + coroa             ♛ 𝕷𝖚𝖈𝖆𝖘 𝕲𝖆𝖒𝖊𝖗 ♛
bolha + estrelas                   ★彡Ⓛⓤⓒⓐⓢ Ⓖⓐⓜⓔⓡ彡★
quadrada-escura + raio             ⚡🅻🆄🅲🅰🆂 🅶🅰🅼🅴🆁⚡
mistura bolha/negrito/larga        Ⓛ𝐮ｃⓐ𝐬 Ｇⓐ𝐦ｅⓡ
```

## Recursos

- 20 estilos de letras e 10 molduras
- `gerar_nomes()` monta 30+ nomes prontos para copiar, sem repetidos
- `misturar()` alterna estilos letra por letra (`Ⓐ𝐧ⓐ`)
- Acentos ficam no lugar (`Conceição`, `João`)
- `contar_utf16()` conta como o Instagram e a maioria dos apps (`𝓐` vale 2)
- `#![forbid(unsafe_code)]`, zero dependências

## Biblioteca

```toml
[dependencies]
nomes-personalizados = "1"
```

```rust
use nomes_personalizados::{estilizar, gerar_nomes, misturar, moldura};

let nick = moldura(&estilizar("Lucas", "cursiva-negrito")?, "asas")?; // ꧁𝓛𝓾𝓬𝓪𝓼꧂
let mix = misturar("Ana", &["bolha", "negrito"])?;                   // Ⓐ𝐧ⓐ
for n in gerar_nomes("Ana") {
    println!("{:<30} {}", n.receita, n.texto);
}
# Ok::<(), nomes_personalizados::Erro>(())
```

## CLI

```bash
cargo install nomes-personalizados
nomes-personalizados "Lucas Gamer"                  # lista de nomes prontos
nomes-personalizados "Lucas" -e gotica -m coroa     # um estilo + moldura
nomes-personalizados "Ana" -x bolha,negrito -c      # mistura + contagem
nomes-personalizados --lista                        # estilos e molduras
```

## PHP (Composer)

O mesmo gerador também existe em PHP 8.1+ (pacote Composer para gerar um [Nome personalizado](https://fontedeletra.com/letras-diferentes/nomes-personalizados/) direto no seu site ou bot):

```bash
composer require fontedeletra/nomes-personalizados
```

```php
use FonteDeLetra\NomesPersonalizados\NomesPersonalizados as NP;

echo NP::moldura(NP::estilizar('Lucas', 'cursiva-negrito'), 'asas'); // ꧁𝓛𝓾𝓬𝓪𝓼꧂
echo NP::misturar('Ana', ['bolha', 'negrito']);                      // Ⓐ𝐧ⓐ
foreach (NP::gerarNomes('Ana') as $n) {
    echo $n['receita'] . ': ' . $n['texto'] . PHP_EOL;
}
```

## Dicas

- Alguns jogos limitam o tamanho do nick em caracteres UTF-16; use `-c` para conferir.
- Se o jogo mostrar quadradinhos, o estilo não é suportado pela fonte dele: escolha outro.

## English

Generate decorated nicknames (Unicode letter styles + frames such as ꧁ ꧂) for games and social profiles. Zero dependencies.

## Licença

MIT © Fonte de Letra

## Também disponível

- Pacote .NET no NuGet: https://www.nuget.org/packages/FonteDeLetra.NomesPersonalizados
- Espelho no Bitbucket: https://bitbucket.org/nbkdevs/nomes-personalizados
