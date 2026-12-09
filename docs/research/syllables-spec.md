# Silabificación y acentuación del español: especificación de implementación

Alcance: silabificación ortográfica y acentuación para el motor de Jacinto,
exclusivo de español. Práctica objetivo: RAE 2010, no transcripción fonética.
Rust puro, sin dependencias de NLP.

> **Estado de implementación (2026-12):** implementado en
> `jacinto-core/src/syllables.rs`. Pasan los 570 vectores de
> `jacinto-core/tests/syllables/vectors.json`, y las pruebas exhaustivas de
> hiato/diptongo/triptongo de ese módulo están en verde. Las reglas de
> acentuación construidas sobre él son `SpanishStressAccent`,
> `SpanishCommonAccents`, `SpanishDeTilde`, `SpanishSiTilde`, `SpanishMasTilde`
> y `SpanishPorQueFamily`.

## 1. Normalización y unidades

Se opera sobre un token de palabra (`TokenKind::Word`) como `&[char]`. Se pasa a
minúsculas para la consulta, pero se conservan los caracteres originales para
las sugerencias. Se rechazan dígitos y puntuación interna.

Las unidades se construyen de izquierda a derecha:

- `ch`, `ll`, `rr` son una sola unidad consonántica.
- `qu`/`gu` ante `e/i` son una sola unidad de ataque; la `u` es muda y no es
  vocal. `gü` ante `e/i` es una sola unidad de ataque; la `ü` es un semivocal,
  no un núcleo (`pin-güi-no`, `a-ve-ri-güéis`).
- Las vocales son `a e i o u` y `á é í ó ú`. La `ü` nunca es núcleo tras `g`.
- La `y` es consonante (`ma-yor`), salvo en final de palabra tras vocal, donde
  es semivocal (`rey`, `buey`, `U-ru-guay`). Los préstamos con consonante + `y`
  son excepciones léxicas (`whis-ky`).
- La `h` es transparente: se elimina antes de contar núcleos/consonantes y se
  reinserta en su posición original. Pertenece al ataque de la sílaba que
  contiene la vocal siguiente (`a-dhe-si-vo`, `cohi-bir`, `bú-ho`, `a-ho-ra`).
  La `h` inicial de palabra es el ataque (`ho-la`).

## 2. Núcleos: diptongos, triptongos, hiatos

Se recorren las secuencias vocálicas máximas, ignorando una `h` intercalada. Se
aplica de izquierda a derecha:

- Abierta (`a e o`) + abierta, o dos vocales idénticas: **hiato**.
- Abierta + cerrada (`i u`) o cerrada + abierta: **diptongo**, salvo que la
  vocal cerrada lleve tilde (`í`, `ú`), en cuyo caso hay **hiato**.
- Cerrada + cerrada, distintas (`ui`, `iu`): **diptongo**, incluso cuando una es
  tónica. Si se requiere tilde, va en la segunda vocal (`cuí-da-te`, `ben-juí`).
- Cerrada + abierta + cerrada, con las vocales cerradas átonas: **triptongo**
  (`es-tu-diáis`, `a-ve-ri-güéis`, `U-ru-guay`, `buey`, `miau`). Una tilde en
  una vocal cerrada lo rompe.
- La `h` no cambia nada: `de-sahu-cio` (diptongos), `pro-hí-bo` y `bú-ho`
  (hiatos).

`ia ie io ua ue uo ai ei oi au eu ou` son diptongos cuando el elemento cerrado
es átono. `aa ee ii oo uu ae ao ea eo oa oe` son siempre hiato.

## 3. Asignación de consonantes

Entre dos núcleos se cuentan las unidades consonánticas (los dígrafos cuentan
una vez):

- 0: sílabas separadas.
- 1: ataque de la sílaba siguiente.
- 2: si ambas forman un ataque legal, ambas van a la siguiente; en caso
  contrario, la primera es coda y la segunda ataque.
- 3: si las dos últimas forman un ataque legal, la primera es coda y las dos
  últimas son ataque (`es-plen-dor`, `com-pra`); en caso contrario, las dos
  primeras son coda y la última es ataque (`ins-tar`, `pers-pi-caz`, `ist-mo`).
- 4: las dos primeras son coda y las dos últimas ataque cuando es legal
  (`abs-trac-to`, `cons-truir`); en caso contrario, las tres primeras son coda
  y la última ataque.

Ataques legales: `pr br tr dr kr gr fr pl bl kl gl fl`, más `tl` como variante
regional (`a-tlas`/`at-las`, `a-tle-ta`/`at-le-ta`). Las consonantes iniciales
de palabra son ataque; las finales de palabra son coda. La `x` es ataque entre
vocales (`e-xa-men`), pero coda ante consonante, incluida la `h` muda
(`ex-tra-...`, `ex-hi-bir`).

## 4. Prefijos y compuestos

El comportamiento por defecto es la pasada fonotáctica. La RAE también permite
una frontera morfológica en palabras prefijadas/compuestas productivas. Se
implementa una tabla cerrada de prefijos:

- `sub-`/`post-` + base que empieza por `r/l`: frontera tras el prefijo
  (`sub-ra-yar`, `sub-lu-nar`, `post-ro-mán-ti-co`; también `su-bra-yar`,
  `su-blu-nar`, `pos-tro-...`).
- Compuestos: `ciudad-re-a-le-ño` (también `ciu-da-dre-a-le-ño`).
- `des-` + `h`: `des-ha-cer`, `des-hi-dra-tar`, `des-hie-lo`; `re-` + `h`:
  `re-ha-cer`; `sobre-` + `h`: `so-bre-hu-ma-no` o `so-brehu-ma-no`.
- Prefijo terminado en consonante + base que empieza por vocal: la consonante
  se une a la vocal (`su-bal-ter-no`, `su-bo-fi-cial`).
- Prefijo terminado en vocal + base que empieza por vocal: reglas ordinarias de
  diptongo, con una alternativa aceptada (`reins-ta-lar`/`re-ins-ta-lar`,
  `rein-cor-po-rar`/`re-in-cor-po-rar`, `coin-ci-dir`/`co-in-ci-dir`).

Cualquiera de las variantes aceptadas puede ser la canónica; `also_valid`
registra la alternativa.

## 5. Acento y tilde

Si la palabra lleva tilde, la sílaba tónica es la que contiene esa vocal. En
caso contrario:

- **Aguda**: termina en consonante distinta de `n`/`s`; acento en la última
  sílaba.
- **Llana**: termina en `n`, `s` o vocal; acento en la penúltima sílaba.
- **Monosílaba**: una sola sílaba; sin tilde salvo que sea diacrítica.
- **Esdrújula / sobresdrújula**: acento en la antepenúltima o anterior; siempre
  con tilde.

Se requiere tilde cuando:

- Una aguda termina en vocal, `n` o `s`: `ca-fé`, `ca-mión`, `com-pás`.
- Una llana termina en consonante distinta de `n`/`s`: `ár-bol`, `lá-piz`,
  `cár-cel`.
- Una llana termina en `-s` precedida de consonante: `bí-ceps`, `ré-cords`,
  `có-mics`.
- Esdrújula/sobresdrújula: siempre (`mé-di-co`).

Colocación: vocal abierta de un diptongo/triptongo; segunda vocal de `ui`/`iu`;
vocal tónica de un hiato (`dí-a`, `ba-úl`, `ra-íz`). Un hiato con vocal cerrada
tónica (`í`/`ú`) siempre lleva tilde, aunque la regla de terminación no la
exigiera (`ca-í-da`, `a-ún`).

Los pares diacríticos son léxicos: `el/él`, `tu/tú`, `mi/mí`, `si/sí`, `se/sé`,
`de/dé`, `te/té`, `mas/más`, `aun/aún`, `que/qué`, `quien/quién`,
`cual/cuál`, `como/cómo`, `cuando/cuándo`, `donde/dónde`, `cuanto/cuánto`,
`porque/porqué`, `conque/con que`. La RAE 2010 eliminó la tilde de `solo` y de
los demostrativos (`este, ese, aquel`); se escriben sin tilde incluso en casos
de ambigüedad. `sólo`, `éste`, `ése`, `aquél` son estilo heredado. La
conjunción `o` entre cifras se escribe sin tilde.

## 6. Formas discutidas y modificadas por la RAE

Desde 2010 estas son monosílabas, sin tilde: `guion`, `truhan`, `ion`, `Sion`,
`fie`, `fio`, `lio`, `lie`, `crie`, `crio`, `guie`, `guio`, `hui`, `rio`,
`riais`, `liais`, `fiais`, `fieis`, `guiais`, `guieis`. Las antiguas `guión`,
`truhán`, `ión`, `Sión`, `fié`, `fió`, `lió`, `lié`, `crié`, `crió`, `guié`,
`guió`, `huí`, `rió`, `riáis`, `liáis`, `fiáis`, `fiéis`, `guiáis`, `guiéis`
están obsoletas. `híbrido` es esdrújula (`hí-bri-do`). `aún` (todavía) es
`a-ún`, con tilde; `aun` (incluso) es una sola sílaba. `rehúso`, `rehúsa`,
`rehúyen`, `rehúyo` son hiato con `u` tónica; `rehusar` es `rehu-sar`
(diptongo), mientras que `rehuir` es `re-huir` o `re-hu-ir`. `tl` es `at-las`
por defecto, `a-tlas` como variante regional. `whisky` es una excepción de
préstamo: llana terminada en `-y`, sin tilde.

## 7. Vectores de prueba

`vectors.json` tiene 570 filas validadas; `vectors.csv` las replica. Campos:
`word`, `split` (unido por guiones), `syllables` (arreglo), `stress` (base 1),
`accent_syllable` (base 1 o null), `accent_char` (índice Unicode base 1 o
null), `accent` (carácter o null), `kind`, `also_valid`, `obsolete`, `notes`,
`tags`.

Cobertura: 98 de acentuación básica, 93 de hiato, 76 de grupos consonánticos,
69 de diptongos, 62 de pares diacríticos, 56 de casos límite, 49 de palabras con
`h`, 48 de formas discutidas/heredadas, 32 de casos con prefijo, 28 de
triptongos, 3 de casos con `tl`. Cada fila se comprobó en cuanto a concatenación
del corte, clase de acento, sílaba tónica y carácter de la tilde.

## 8. API de Rust e integración

Añadir `jacinto-core/src/syllables.rs`, con reexportaciones públicas en
`lib.rs`:

```rust
pub struct Syllable { pub span: Range<usize>, pub onset: Range<usize>,
    pub nucleus: Range<usize>, pub coda: Range<usize> }
pub struct Syllabification { pub syllables: Vec<Syllable>,
    pub stress: usize, pub accent: Option<usize> }
pub enum StressClass { Monosilaba, Aguda, Llana, Esdrujula, Sobresdrujula }
pub enum AccentIssue { Missing { at: usize }, Unexpected { at: usize },
    WrongVowel { expected: usize, found: usize } }
pub fn syllabify(word: &[char]) -> Option<Syllabification>;
pub fn stress_class(word: &[char]) -> Option<StressClass>;
pub fn check_accent(word: &[char]) -> Option<AccentIssue>;
```

Usar `&[char]` para coincidir con `Span<char>`; añadir un envoltorio `&str`
para las pruebas. Mantener la tabla de prefijos y las formas discutidas en
porciones `static` o en un `match`. `syllabify` es O(n) y solo asigna el vector
de sílabas.

Integración:

1. Registrar `pub mod syllables;` y reexportar los tipos en `lib.rs`.
2. Añadir `linting/spanish/stress_accent.rs` con `SpanishStressAccent`
   implementando `Linter`; iterar sobre `TokenKind::Word`, omitir URL/correos y
   siglas en mayúsculas, llamar a `check_accent` y sugerir
   `Suggestion::replace_with_match_case`.
3. Exportar desde `linting/spanish/mod.rs`; registrar en
   `linting/lint_group/mod.rs` con `out.add("SpanishStressAccent", ...)` y
   añadirlo a la lista de reglas de español habilitadas por defecto.
4. Reutilizar el motor en `SpanishInterrogativeAccents`, `SpanishAunNo`,
   `SpanishMiAccent`, `SpanishTeTilde`, `SpanishTuAccent`, `SpanishSinoSiNo`
   y `SpanishPorqueQuestion`.
5. Añadir pruebas unitarias en `syllables.rs`, pruebas del linter en
   `stress_accent.rs` y prosa limpia a `jacinto-core/tests/corpus/`. Sin cambios
   en `jacinto-ls`.

Fuentes: RAE/ASALE *Ortografía* 2010 §§2.2, 3.4; *Libro de estilo* (división
silábica); entradas del *DPD* para `rehusar`, `reunir`, `rehuir`.
