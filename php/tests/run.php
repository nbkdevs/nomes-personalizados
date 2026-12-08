<?php

declare(strict_types=1);

require __DIR__ . '/../../vendor/autoload.php';

use FonteDeLetra\NomesPersonalizados\NomesPersonalizados as NP;

$fails = 0;
$n = 0;
function check(string $name, bool $ok): void
{
    global $fails, $n;
    $n++;
    echo ($ok ? 'ok   ' : 'FAIL ') . $name . PHP_EOL;
    $fails += $ok ? 0 : 1;
}

check('bolha', NP::estilizar('Ana', 'bolha') === 'Ⓐⓝⓐ');
check('negrito digits', NP::estilizar('Zé 7', 'negrito') === "𝐙𝐞\u{301} 𝟕");
check('frame', NP::moldura(NP::estilizar('Ana', 'cursiva-negrito'), 'asas') === '꧁𝓐𝓷𝓪꧂');
check('invertida', NP::estilizar('ab', 'invertida') === 'qɐ');
check('mix', NP::misturar('ab c', ['bolha', 'negrito']) === 'ⓐ𝐛 ⓒ');
check('accents', str_contains(NP::estilizar('Conceição', 'sans-negrito'), "\u{327}"));
check('utf16', NP::contarUtf16('𝓐𝓷𝓪') === 6 && NP::contarUtf16('Ana') === 3);
check('counts', count(NP::estilos()) === 20 && count(NP::molduras()) === 10);
$list = NP::gerarNomes('Lucas');
check('gerarNomes rich + unique', count($list) >= 30 && count(array_unique(array_column($list, 'texto'))) === count($list));
try {
    NP::estilizar('a', 'x');
    check('unknown style throws', false);
} catch (InvalidArgumentException $e) {
    check('unknown style throws', str_contains($e->getMessage(), 'Estilo desconhecido'));
}
echo "{$n} checks, {$fails} failures" . PHP_EOL;
exit($fails ? 1 : 0);
