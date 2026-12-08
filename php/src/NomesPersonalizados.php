<?php

declare(strict_types=1);

namespace FonteDeLetra\NomesPersonalizados;

/**
 * Nome personalizado para nick: letras Unicode (bolha, gótica, cursiva...) e molduras como ꧁ ꧂.
 */
final class NomesPersonalizados
{
    public const VERSION = '1.0.0';

    /** @var array{version:string,styles:list<array<string,mixed>>,frames:list<array<string,string>>}|null */
    private static ?array $data = null;

    private const COMBOS = [
        ['cursiva-negrito', 'asas'], ['gotica-negrito', 'coroa'], ['bolha', 'estrelas'], ['quadrada-escura', 'raio'],
        ['sans-negrito', 'colchetes'], ['pequenas', 'brilho'], ['contorno', 'espadas'], ['negrito-italico', 'coracoes'],
        ['monoespacada', 'tribal'], ['larga', 'ondas'],
    ];

    private const MIXES = [['bolha', 'bolha-escura'], ['quadrada', 'quadrada-escura'], ['bolha', 'negrito', 'larga']];

    private static function data(): array
    {
        return self::$data ??= require __DIR__ . '/styles.php';
    }

    /** @return list<array{id:string,name:string,category:string}> */
    public static function estilos(): array
    {
        return array_map(static fn (array $s): array => ['id' => $s['id'], 'name' => $s['name'], 'category' => $s['category']],
            self::data()['styles']);
    }

    /** @return list<array{id:string,name:string,left:string,right:string}> */
    public static function molduras(): array
    {
        return self::data()['frames'];
    }

    private static function style(string $id): array
    {
        foreach (self::data()['styles'] as $s) {
            if ($s['id'] === $id) {
                return $s;
            }
        }
        throw new \InvalidArgumentException("Estilo desconhecido: {$id}");
    }

    /** Splits a string into [baseChar, combiningMarks] clusters, keeping accents (ç, ã, é). */
    private static function clusters(string $text): array
    {
        if (class_exists(\Normalizer::class)) {
            $text = \Normalizer::normalize($text, \Normalizer::FORM_D) ?: $text;
        } else {
            $text = strtr($text, self::DECOMPOSE);
        }
        $out = [];
        foreach (mb_str_split($text) as $ch) {
            if (preg_match('/^\p{Mn}$/u', $ch) && $out) {
                $out[count($out) - 1][1] .= $ch;
            } else {
                $out[] = [$ch, ''];
            }
        }
        return $out;
    }

    private static function mapChar(string $ch, array $s): string
    {
        $o = ord($ch);
        if (strlen($ch) === 1 && $o >= 65 && $o <= 90) {
            return $s['upper'][$o - 65];
        }
        if (strlen($ch) === 1 && $o >= 97 && $o <= 122) {
            return $s['lower'][$o - 97];
        }
        if (strlen($ch) === 1 && $o >= 48 && $o <= 57 && $s['digits'] !== null) {
            return $s['digits'][$o - 48];
        }
        return $ch;
    }

    /** Converte o texto para um estilo (veja estilos()). */
    public static function estilizar(string $text, string $styleId): string
    {
        $s = self::style($styleId);
        $parts = array_map(static fn (array $c): string => self::mapChar($c[0], $s) . $c[1], self::clusters($text));
        if ($s['reverse']) {
            $parts = array_reverse($parts);
        }
        return implode('', $parts);
    }

    /** Alterna estilos letra por letra; espaços e símbolos não avançam a rotação. */
    public static function misturar(string $text, array $styleIds): string
    {
        $styles = array_map([self::class, 'style'], array_values($styleIds));
        if (!$styles) {
            return $text;
        }
        $i = 0;
        $out = '';
        foreach (self::clusters($text) as [$ch, $marks]) {
            if (strlen($ch) === 1 && ctype_alnum($ch)) {
                $out .= self::mapChar($ch, $styles[$i++ % count($styles)]);
            } else {
                $out .= $ch;
            }
            $out .= $marks;
        }
        return $out;
    }

    /** Coloca o texto dentro de uma moldura (veja molduras()). */
    public static function moldura(string $text, string $frameId): string
    {
        foreach (self::data()['frames'] as $f) {
            if ($f['id'] === $frameId) {
                return $f['left'] . $text . $f['right'];
            }
        }
        throw new \InvalidArgumentException("Moldura desconhecida: {$frameId}");
    }

    /** Conta como o Instagram (UTF-16): 𝓐 vale 2. */
    public static function contarUtf16(string $text): int
    {
        return intdiv(strlen(mb_convert_encoding($text, 'UTF-16LE', 'UTF-8')), 2);
    }

    /**
     * Lista de nomes prontos (estilo + moldura, misturas e todos os estilos), sem repetidos.
     *
     * @return list<array{receita:string,texto:string}>
     */
    public static function gerarNomes(string $nome): array
    {
        $out = [];
        $add = static function (string $r, string $t) use (&$out): void {
            foreach ($out as $n) {
                if ($n['texto'] === $t) {
                    return;
                }
            }
            $out[] = ['receita' => $r, 'texto' => $t];
        };
        foreach (self::COMBOS as [$s, $f]) {
            $add("{$s} + {$f}", self::moldura(self::estilizar($nome, $s), $f));
        }
        foreach (self::MIXES as $m) {
            $add('mistura ' . implode('/', $m), self::misturar($nome, $m));
        }
        foreach (self::data()['styles'] as $s) {
            $add($s['id'], self::estilizar($nome, $s['id']));
        }
        return $out;
    }

    private const DECOMPOSE = [
        'á' => "a\u{301}", 'à' => "a\u{300}", 'â' => "a\u{302}", 'ã' => "a\u{303}", 'é' => "e\u{301}", 'ê' => "e\u{302}",
        'í' => "i\u{301}", 'ó' => "o\u{301}", 'ô' => "o\u{302}", 'õ' => "o\u{303}", 'ú' => "u\u{301}", 'ü' => "u\u{308}",
        'ç' => "c\u{327}", 'Á' => "A\u{301}", 'À' => "A\u{300}", 'Â' => "A\u{302}", 'Ã' => "A\u{303}", 'É' => "E\u{301}",
        'Ê' => "E\u{302}", 'Í' => "I\u{301}", 'Ó' => "O\u{301}", 'Ô' => "O\u{302}", 'Õ' => "O\u{303}", 'Ú' => "U\u{301}",
        'Ç' => "C\u{327}", 'ñ' => "n\u{303}", 'Ñ' => "N\u{303}",
    ];
}
