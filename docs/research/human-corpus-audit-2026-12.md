# Auditoría de corpus humano — diciembre de 2026

## Objetivo

Medir los diagnósticos de Jacinto frente a prosa que personas reales escribieron,
no frente a oraciones de prueba construidas, y corregir la regla más engañosa.

## Fuentes

Se recogió una muestra puntual de 1.004 oraciones (18.440 palabras) de:

- Preguntas de Stack Overflow en español (`api.stackexchange.com`,
  `site=es.stackoverflow`)
- Descripciones RSS de BBC Mundo
- Cuerpos de artículos RSS de Hipertextual

El endpoint JSON público de Reddit devolvió HTTP 403 sin autenticación, por lo
que no se usó. Las oraciones se separaron de los párrafos, se eliminaron los
bloques de código y el marcado, y cada oración se analizó en su propio documento
para que una oración no pudiera influir en la siguiente.

La muestra cruda **no** se versiona a propósito: es texto de terceros y haría que
el corpus de prosa limpia no fuera reproducible. Esta nota registra los
hallazgos agregados y los casos de regresión que se conservaron.

## Hallazgos antes del cambio

De 1.671 diagnósticos:

| Regla | Recuento |
| --- | ---: |
| `SpellCheck` | 998 |
| `Spaces` | 128 |
| `SpanishSubjectVerbAgreement` | 116 |
| `SpanishStressAccent` | 102 |
| `SpanishMisplacedSpaces` | 50 |
| `SpanishCommonAccents` | 39 |
| `SpanishAdjectiveAgreement` | 34 |
| `SpanishDeterminerAgreement` | 24 |

`SpellCheck` marcaba sobre todo términos técnicos, nombres de productos e
identificadores en inglés. Eso es lo esperable en texto de Stack Overflow y no es
prueba de un fallo gramatical.

`SpanishSubjectVerbAgreement` era el caso atípico claro. La revisión manual
encontró que casi las 116 coincidencias eran falsos positivos. Causas
recurrentes:

- Se elegía un sustantivo lejano o preposicional en lugar del sujeto real
  (`La cirugía ... en pacientes ... están`).
- Se suponía que nombres propios y siglas eran plurales por terminar en `-s`
  (`Santos`, `Studios`, `Awards`) o singulares por la misma razón.
- Las oraciones relativas de objeto se leían como relativas de sujeto
  (`revelaciones que realizó ...`).
- Las frases adverbiales y anticipadas se leían como sujetos
  (`En solo dos semanas llegará ...`).
- Las aposiciones coordinadas se forzaban a plural
  (`La escritora y activista ... cree`).
- Las formas sincréticas de primera/tercera persona se trataban como errores de
  persona (`Yo esperaría ...`).

## Cambio

`SpanishSubjectVerbAgreement` ahora analiza solo un sintagma nominal local antes
del verbo, en lugar de escanear hacia atrás hasta 14 palabras. Ahora:

- se detiene en puntuación, verbos finitos, preposiciones distintas de `de` y
  conjunciones;
- trata los complementos con `de` como parte del sintagma nominal y reinicia la
  concordancia del determinante en cada frontera `de`;
- lee el número del determinante núcleo más cercano, recurriendo al número del
  diccionario como alternativa;
- trata los nombres propios como singulares salvo que el diccionario dé otro
  número;
- acepta la coordinación con `y` solo cuando ambos lados son nominales, y
  mantiene en singular un único determinante con sustantivos coordinados
  (aposición);
- cruza `que` solo para verbos copulativos, y solo cuando el verbo no tiene
  sujeto posverbal explícito;
- no trata `ser`, `estar`, `parecer` ni `resultar` como verbos de sujeto
  invertido, porque su sustantivo posverbal suele ser un predicado;
- omite las discordancias de persona en las formas en `-ía`, donde la primera y
  la tercera persona del singular son idénticas.

`SpanishGustarAgreement` ahora cubre también `sorprender`, incluido el informe
original (`Cada día me sorprende más los límites`), y comparte su tabla de verbos
con la regla de concordancia sujeto-verbo.

## Hallazgos después del cambio

En la misma muestra, `SpanishSubjectVerbAgreement` bajó de 116 diagnósticos a 4.
Dos eran verdaderos positivos:

- `¿Qué consideraciones debería tener en cuenta?` → `deberían`
- `Acá importan un archivo.` → `importa`

Dos siguieron siendo falsos positivos:

- `¿Cuál de las siguientes comparaciones es ...?` (sujeto con pronombre
  interrogativo)
- `... solo algunos salen ...` (artefacto de tokenización con token en inglés)

El trabajo de precisión posterior debería centrarse en los pronombres
interrogativos y en las reglas de adjetivo/determinante, que también mostraron
falsos positivos con tokens en inglés y nombres técnicos. Aquí los falsos
positivos son peores que los avisos omitidos, así que la regla se acotó
deliberadamente en lugar de ampliarse.

## Casos de regresión

Las categorías de falsos positivos anteriores están cubiertas en
`jacinto-core/src/linting/spanish/subject_verb_agreement.rs`.


## Comprobación puntual con FineWeb-2

Una segunda comprobación puntual, más pequeña, usó tres fragmentos `spa_Latn` de
FineWeb-2 (`000_00000`, `002_00007`, `004_00008`) y una muestra equilibrada de
3.000 oraciones (1.000 por fragmento). El subconjunto completo de español ocupa
unos 638 GB; descargarlo entero es innecesario para iterar sobre reglas.

Antes de las correcciones de la comprobación puntual, los recuentos relevantes
para la gramática eran:

| Regla | Recuento |
| --- | ---: |
| `SpanishAdjectiveAgreement` | 107 |
| `SpanishDeterminerAgreement` | 80 |
| `SpanishSubjectVerbAgreement` | 76 |

Las correcciones de esta pasada fueron deliberadamente conservadoras:

- la concordancia de adjetivo ahora ignora participios pasados, compuestos con
  guion y adjetivos que concuerdan con el sustantivo de su otro lado
  (`la campaña Pequeños cambios`);
- se omiten préstamos ambiguos como `app`, `web`, `demo`, `review` y `sauna`;
- la concordancia de determinante omite sustantivos en mayúscula, préstamos
  extranjeros y nombres de días ambiguos;
- la concordancia sujeto-verbo se detiene en el determinante que abre el
  sintagma nominal sujeto, omite sustantivos coordinados con un único
  determinante cuando la lectura es ambigua y se detiene en preposiciones
  distintas de `de`.

En las mismas 3.000 oraciones:

| Regla | Antes | Después |
| --- | ---: | ---: |
| `SpanishAdjectiveAgreement` | 107 | 77 |
| `SpanishDeterminerAgreement` | 80 | 58 |
| `SpanishSubjectVerbAgreement` | 76 | 75 |
| Diagnósticos totales | 3.990 | 3.937 |

El volumen restante está dominado por `SpellCheck` sobre nombres, términos
técnicos e identificadores en inglés, lo cual es esperable en texto web. La
siguiente iteración debería muestrear por regla en lugar de por tamaño de corpus:
tomar los grupos restantes de adjetivo, determinante, aposición y participio,
etiquetar de 50 a 100 ejemplos por regla y corregir solo las categorías con un
mecanismo claro de falso positivo.

## Pasada de precisión del corrector ortográfico (muestra de 10 artículos de Wikipedia)

`SpellCheck` era el mayor grupo de falsos positivos: 638 informes en los mismos
10 artículos de Wikipedia en español, dominados por nombres propios, títulos en
latín/italiano, préstamos del inglés, nahuatlismos y regionalismos mexicanos,
epítetos taxonómicos y notación fonética.

La pasada añadió cuatro capas en lugar de excepciones palabra por palabra:

- las palabras desconocidas en mayúscula se tratan como nombres propios;
- se omiten los contextos entrecomillados, entre paréntesis, con guion, con
  asterisco y de fragmento de dominio;
- una capa de plausibilidad léxica acepta flexión, derivación, compuestos,
  gerundios y formas con clítico productivos del español;
- un informe exige una corrección a una edición de distancia; en caso contrario,
  el token se trata como vocabulario desconocido, no como una falta demostrable.

La pasada también corrigió un fallo del lexer: `lex_plural_digit` coincidía con
cualquier palabra cuyo segundo carácter fuera `s` seguido de una letra no ASCII,
partiendo `así`, `usó`, `esófago` e `isótopo` en dos tokens.

Resultado en los 10 artículos:

| Métrica | Antes | Después |
| --- | ---: | ---: |
| Informes de `SpellCheck` | 638 | 5 |
| Informes totales | 1.291 | 668 |

Los cinco informes restantes de `SpellCheck` son errores genuinos del texto
fuente: `difunfir` → `difundir`, `concumir` → `consumir`, `musíca` → `música`,
`méxicana` → `mexicana` y `cósidos` → `cosidos`. El recuento de falsos positivos
de esta regla en esta muestra es cero.

## Corpus nuevo a partir del volcado de Wikipedia (diciembre de 2026)

La primera muestra de 10 artículos se retiró para evitar ajustar sobre los mismos
textos. El corpus de reemplazo proviene de
`eswiki-latest-pages-articles6.xml-p8794873p10294872.bz2` (733 MB, del volcado
público de Wikipedia en español), convertido con pandoc y limpiado de plantillas,
tablas, referencias y pies de imagen. Los 10 artículos están listados en
`/tmp/opencode/wikipedia-jacinto/manifest.json`.

| Métrica | Valor |
| --- | ---: |
| Artículos | 10 |
| Caracteres | ~165.000 |
| Diagnósticos totales | 192 |
| `SpellCheck` | 0 |

Esta pasada también corrigió dos mecanismos de falsos positivos encontrados en
los textos nuevos:

- `SpellCheck` marcaba formas verbales finitas con tilde (`archivó`, `recaudó`,
  `anticipaba`, `especializó`, `tituló`) y sustantivos de agente (`impulsora`,
  `agregador`). La capa léxica ahora los reconoce de forma composicional.
- `SpanishMisplacedSpaces` marcaba pares válidos como `colocarlos en`, porque
  desplazar la `s` final producía `colocarlo sen`. La regla ahora comprueba si
  ambos fragmentos son ya formas plausibles del español, incluidas las formas con
  clítico y las flexiones.

Los diagnósticos restantes están dominados por política de estilo/tipografía
(`LongSentences` 35, `NumericRangeEnDash` 28, `SpanishPrefixHyphen` 8,
`SpanishUnitSpacing` 8, `SpanishDecimalComma` 6), títulos extranjeros y nombres
propios (`SpanishCommonAccents` 17), y ambigüedad residual de POS/adjunción
(`SpanishAdjectiveAgreement` 16, `SpanishSubjectVerbAgreement` 7,
`SpanishDeterminerAgreement` 7). El grupo de sintaxis son en su mayoría falsos
positivos sobre sustantivos de género común, adjetivos predicativos, sujetos
posverbales y predicados de cópula + infinitivo.
