# Arquitectura de Jacinto

Jacinto es un proyecto independiente solo para español y solo para Neovim. El motor está
escrito en Rust; la integración con el editor es Lua y el protocolo LSP estándar.
El conjunto curado registra **104 reglas de español**; las reglas y los datos de
inglés se han eliminado.

## Estructura

Todo el código Rust vive en un único crate `jacinto`:

- `src/` — el motor del corrector: tokenización, documentos, spans, ediciones,
  diccionarios, ortografía y reglas de lint.
- `src/parsers/` — analizadores para tipos de archivo de prosa (Markdown, MDX,
  Org, texto plano, Typst y TeX).
- `src/pos/` — traits de POS/chunking y primitivas del etiquetador Brill;
  `src/pos/brill.rs` incrusta los modelos entrenados de `data/brill/`.
- `src/spell/` — diccionarios y carga/guardado de listas de palabras.
- `src/bin/jacinto-ls/` — el servidor de lenguaje. Habla LSP por stdio y publica
  diagnósticos y acciones de código.
- `src/bin/jacinto-cli/` — herramienta de desarrollo para inspeccionar tokens,
  diccionarios y lints.
- `data/` — diccionario curado, blobs precompilados, léxicos y modelos.
- `esmorph` (crates.io) — analizador morfológico de español usado solo como
  dependencia de desarrollo al regenerar el diccionario; sus análisis se
  incorporan al blob compacto en `data/spanish_words.bin` y no se enlazan en
  los binarios de release. Los modelos Brill/Burn de inglés ya no se usan en
  tiempo de ejecución.

## Integración con Neovim

`editors/nvim` contiene el plugin `jacinto.nvim`:

- `lsp/jacinto.lua` — configuración LSP para Neovim 0.11+, autodescubierta.
- `lua/jacinto/init.lua` — `setup()` y comandos de usuario.
- `lua/jacinto/health.lua` — `:checkhealth jacinto`.
- `tests/` — prueba de humo de Neovim sin interfaz.

El servidor se inicia por stdio. Envía `textDocument/publishDiagnostics` y sirve
acciones rápidas de `textDocument/codeAction`, además de los comandos de
diccionario e ignorar lints. No hay autocompletado, hover ni formateo.

El plugin registra los tipos de archivo `markdown`, `markdown.mdx`, `mdx`,
`text`, `tex`, `typst` y `org`. Los archivos `.mdx` se detectan como
`markdown.mdx` y el parser omite importaciones, componentes JSX y expresiones
`{...}` para revisar únicamente la prosa.

## Configuración del servidor

El espacio de nombres de configuración es `jacinto`. `jacinto-ls` acepta, entre
otras, estas opciones:

- `diagnosticDelayMs` — se acepta por compatibilidad con la configuración del
  plugin, pero el servidor actual no aplica ningún retraso configurable.
- `maxSentenceWords` — número de palabras a partir del cual avisa
  `LongSentences` (por defecto, 60).
- `dialect` — `Spain` (por defecto), `Mexico` o `Argentina`.
- `linters` — activa o desactiva reglas concretas por nombre.
- `diagnosticSeverity` — `Error`, `Warning`, `Information` o `Hint`.
- `userDictPath`, `fileDictPath`, `workspaceDictPath`, `ignoredLintsPath` —
  rutas de los diccionarios y de los lints ignorados.
- `maxFileLength` — tamaño máximo de archivo antes de omitirlo (120 000 bytes
  por defecto).
- `excludePatterns` — patrones glob de archivos que no se deben revisar.
- `markdown.IgnoreLinkTitle` — ignora el título de los enlaces Markdown.
- `codeActions.ForceStable` — coloca las acciones inestables al final.

## Canalización del diccionario

`tools/build_spanish_dictionary.py` descarga la lista de lemas de dominio
público `olea/lemarios` y una lista de frecuencias del español, conserva cada
lema más las formas superficiales más frecuentes, añade
`tools/spanish_supplement.txt`, normaliza, deduplica y escribe
`data/dictionary.es.dict`. La lista de frecuencias se usa solo en tiempo
de construcción y no se distribuye.

La ortografía usa el diccionario curado más una alternativa conservadora para
plurales del español (`-s`, `-es`, `-ces` → `-z`), de modo que se aceptan los
plurales de lemas conocidos sin expandir todas las formas en la lista de
palabras.

## Acentuación

`src/syllables.rs` implementa la silabificación ortográfica, la
asignación de acento prosódico y la colocación de la tilde escrita en español.
Se valida contra `tests/syllables/vectors.json` (570 vectores que
cubren hiatos, diptongos, triptongos, `h`, `ü`, prefijos y formas discutidas).

`data/spanish_accent_lexicon.tsv` relaciona formas átonas comunes
con su grafía acentuada estándar. Se genera a partir del diccionario distribuido
y de la lista de frecuencias de construcción con
`tools/build_spanish_accent_lexicon.py`; el generador filtra los lemas átonos
válidos para no confundir pares como `papa`/`papá` y `sabana`/`sábana`. El
léxico alimenta `SpanishCommonAccents` y también detecta tildes en la vocal
equivocada (`cáido` → `caído`).

Las reglas de contexto sobre el motor son:

- `SpanishStressAccent` — elimina tildes escritas que las reglas de acentuación
  no exigen.
- `SpanishDeTilde` — `dé` (verbo) frente a `de` (preposición).
- `SpanishSiTilde` — `sí` (pronombre/adverbio/respuesta) frente a `si`
  (condicional).
- `SpanishMasTilde` — `más` (comparativo) frente a `mas` (“pero” literario).
- `SpanishElAccent` — `él` (pronombre) frente a `el` (artículo).
- `SpanishMiAccent`, `SpanishTeTilde`, `SpanishTuAccent` — pares como `mí/mi`,
  `té/te` y `tú/tu`.
- `SpanishSeQue` y `SpanishSiMismo` — `sé`/`se` y el reflexivo `sí mismo`.
- `SpanishPorQueFamily` — `por qué`, `porque`, `porqué` y `por que`.
- `SpanishInterrogativeAccents` y `SpanishIndirectInterrogatives` — tilde de
  `que`, `quien`, `cual`, `donde`, `cuando`, `como`, `cuanto` y `por que` tras
  `¿`/`¡` o en interrogativas indirectas.
- `SpanishRelativeQuienAccent` — quita la tilde de `quién`/`quiénes` cuando son
  pronombres relativos (`Ella es Martha, quien mató a José`), distinguiéndolos
  de interrogativas directas e indirectas.

## Concordancia

`src/linting/spanish/agreement.rs` contiene los ayudantes
compartidos de cláusula: descubrimiento del sujeto (antes y después del verbo),
sujetos coordinados y relativos, omisión de complementos preposicionales,
inflexión de género/número y un cambio conservador del número del verbo en
tercera persona.

Una capa de entidades nombradas vive en `src/names/`. Agrupa
secuencias de mayúsculas, siglas, tokens con forma de URL y nombres de varias
palabras como `Real Academia Española` o `Estados Unidos`, y expone spans de
nombre fiables para `SpellCheck`, `SpanishDemonymCase`, `SpanishTitleCase` y
`SpanishMisplacedSpaces`. `SpellCheck` trata una palabra desconocida con
mayúscula inicial como nombre propio y no la reporta; las erratas con mayúscula
son el coste aceptado de no señalar la clase abierta de nombres españoles.

Una capa de zonas de documento vive en `src/zones/`. Clasifica las
oraciones como prosa, encabezado, tabla, referencia, URL o texto extranjero,
reconoce abreviaturas comunes y tokens simbólicos/IPA, y permite que las reglas
omitan material que no es prosa española. También detecta material entre
comillas o paréntesis, reconstrucciones marcadas deliberadamente con asterisco,
cadenas con guiones y fragmentos de dominio.

Una capa de plausibilidad léxica vive en `src/lexicon/`. El español
tiene inflexión, derivación y clíticos productivos, así que la ausencia en el
diccionario no es prueba de una errata. La capa acepta inflexión de
género/número, `-mente`, `-ción`, `-ísimo`, diminutivos, sufijos de agente y
cualidad, prefijos productivos, compuestos, gerundios y formas con clíticos.
También reconoce firmas ortográficas del latín, italiano, francés, alemán e
inglés. `SpellCheck` solo reporta una palabra en minúscula cuando existe una
corrección a una edición de distancia; en caso contrario, la palabra se trata
como préstamo, regionalismo o tecnicismo. Esto mantiene el corrector con alta
precisión y deja el vocabulario desconocido al crecimiento futuro del léxico.

El lexer también protege las formas con dígitos en plural (`1990s`) para que una
palabra que empieza por letra y `s` antes de vocal acentuada (`así`, `isótopo`)
no se divida en dos tokens.

Una capa de sintaxis superficial vive en `src/syntax/`. Construye
sintagmas nominales, preposicionales y adjetivales, encuentra sus núcleos,
segmenta cláusulas, agrupa coordinaciones y expone `subject_of`,
`modifier_target` y `appositive_head` para las reglas de concordancia. Es
deliberadamente superficial y se abstiene cuando la estructura es ambigua.
`jacinto-cli syntax` imprime el análisis para depuración.

Las reglas de concordancia son:

- `SpanishSubjectVerbAgreement` — pronombres explícitos, sintagmas nominales,
  sujetos invertidos, sujetos coordinados, relativas de objeto, sujetos a
  distancia, colectivos y sujetos singulares metonímicos.
- `SpanishPredicateAdjectiveAgreement` — adjetivos predicativos tras `ser`,
  `estar`, `parecer`, `resultar`, incluidas las relativas y los predicados
  coordinados.
- `SpanishAdjectiveAgreement` — concordancia de género y número entre el
  adjetivo y el sustantivo.
- `SpanishDeterminerAgreement` — concordancia del artículo con el sustantivo.
- `SpanishQuantifierAgreement` — concordancia de `mucho`, `poco`, `todo` y
  similares con el sustantivo.
- `SpanishParticipleAgreement` — participios pasivos y con `estar`, sin tocar
  los tiempos compuestos con `haber`.
- `SpanishImpersonalSeAgreement` — `se` pasivo-reflejo con sintagmas nominales
  en plural o singular.
- `SpanishGustarAgreement` — concordancia de `gustar`, `encantar`, `doler` y
  `sorprender` con su sujeto.
- `SpanishAppositiveAgreement` — aposiciones adjetivas entre comas.
- `SpanishApocope` — `cualquier`, `gran`, `veintiún`, `cien`, `primer`,
  `algún`, `ningún`, además de las formas femeninas.
- `SpanishGenderSuffix` — terminaciones productivas de género como `-ción`,
  `-dad`, `-tad`, `-umbre`, `-ie`, `-sis`, `-itis`, `-osis`, `-triz` y la `-ma`
  griega.
- `SpanishElAgua` — femeninos que empiezan por `a` tónica y llevan `el`/`un` en
  singular.
- `SpanishFeminineExceptions` y `SpanishMasculineExceptions` — sustantivos que
  no siguen la terminación esperada (`-o` femenino, `-a` masculino).

## Sistema verbal

`tools/build_spanish_verb_maps.py` genera mapas compactos a partir de la
morfología verbal de Wiktionary:

- `spanish_subjunctive_map.tsv` — presente de indicativo → presente de
  subjuntivo.
- `spanish_conditional_subjunctive.tsv` — condicional → imperfecto de
  subjuntivo.
- `spanish_gerund_map.tsv` — infinitivo → gerundio.
- `spanish_ser_estar.tsv` — forma de `ser` → forma de `estar` para los mismos
  rasgos.
- `spanish_periphrasis.tsv` — forma auxiliar finita → lema.

Las reglas verbales son:

- `SpanishSubjunctiveMood` — disparadores como `quiero que`, `ojalá`, `para
  que`, `antes de que`, `no creo que` y expresiones impersonales.
- `SpanishConditionalProtasis` — `Si tendría` → `Si tuviera`.
- `SpanishVerbPeriphrasis` — `voy comer` → `voy a comer`, `acabo comer` →
  `acabo de comer`, `estoy comer` → `estoy comiendo`.
- `SpanishGerundMisuse` — `es estudiando` → `está estudiando`.
- `SpanishSerEstar` — adjetivos de estado con `ser`, profesiones con `estar` y
  adverbios evaluativos.
- `SpanishCliticPlacement` — `Quiero lo ver` → `Lo quiero ver`.
- `SpanishCliticOrder` — `me se` → `se me` y variantes.
- `SpanishCliticDuplication` — `A mí gusta` → `A mí me gusta`.
- `SpanishPronounOrder` — orden de los pronombres átonos.
- `SpanishImperativeClitics` — `da me lo` → `dámelo`.
- `SpanishPreteriteEndings` y `SpanishIrregularForms` — paradigmas no
  estándar.
- `SpanishHaberImpersonal` — `haber que` → `hay que`; las reglas existentes
  cubren `han habido`, `habían`, `hubieron`, `habemos` y `a`/`ha` antes de
  participio.
- `SpanishHaParticiple` — `a` preposicional frente a `ha` auxiliar.
- `SpanishHabemos` — `habemos` → `hemos` en la primera persona del plural.
- `SpanishHaberSi` — `haber si` → `a ver si`.

## Preposiciones, homófonos y puntuación

- `SpanishPrepositionRegime` y `SpanishNominalRegime` cubren el régimen verbal y
  el de adjetivos/sustantivos (`depende de`, `insiste en`, `capaz de`,
  `fiel a`).
- `SpanishPorPara`, `SpanishPlacePrepositions` y
  `SpanishPrepositionalLocutions` cubren expresiones fijas con `por`/`para`,
  preposiciones de lugar y locuciones como `antes de que` y `en caso de que`.
- `SpanishContractions` contrae `a el` → `al` y `de el` → `del` cuando `el`
  es artículo; si es pronombre, propone `a él`/`de él` (`Eres hermano de el`).
- `SpanishDequeismo`, `SpanishQueismo` y `SpanishRegimeQueismo` cubren el uso
  incorrecto de `de que` y las preposiciones exigidas por el verbo.
- Las reglas de homófonos cubren `haya/halla/allá`, `vaya/valla/baya`,
  `tubo/tuvo`, `abría/habría`, `conque/con que`, `ahí/hay`, `echo/hecho` y
  `sino/si no`.
- Las reglas de puntuación cubren la coma vocativa, la coma enumerativa, la coma
  decimal, las marcas de ordinal (`1.º`, `2.ª`), el espaciado de los puntos
  suspensivos, y la apertura y el cierre de `¿?` y `¡!`.

## Mayúsculas y ortografía

- `SpanishDemonymCase`, `SpanishSeasonCase` y `SpanishTitleCase` escriben en
  minúscula gentilicios, estaciones y títulos comunes en medio de una oración.
- `SpanishLanguageCase` escribe en minúscula los nombres de idiomas.
- `SpanishMonthDayCase` escribe en minúscula los meses y los días de la semana.
- `SpanishAcronymCase` escribe en minúscula siglas lexicalizadas como `sida` y
  `ovni`, y deja intactas las siglas en mayúscula como `ONU`.
- `SpanishAbbreviation` añade el punto que falta en `Sr`, `Ud` y `etc`.
- `SpanishAbbreviationSpacing` corrige abreviaturas compuestas como `EE.UU.` y
  `nº`.
- `SpanishUnitSpacing` separa los números de las unidades y del signo de
  porcentaje.
- `SpanishPrefixHyphen` elimina un guion innecesario después de prefijos
  productivos y conserva las siglas en mayúscula (`pro-UE`).
- `SpanishCompoundWords` separa expresiones fijas como `através` y `osea`.
- Los adverbios en `-mente` con tilde están cubiertos por el léxico de acentos
  generado y por la regla de acentos comunes.

## Estilo de puntuación

- `SpanishQuoteHierarchy` cambia las comillas anidadas al siguiente nivel
  tipográfico: `«… “…” …»` y `“…” → ‘…’`.
- `SpanishAngleQuoteSpacing` elimina los espacios justo dentro de `«»`.
- `SpanishEllipsisQuoteSpacing` elimina los espacios entre unos puntos
  suspensivos y una comilla o un corchete de cita.
- `SpanishDialogueDash` normaliza `--` y los guiones con espacios usados como
  raya a una raya tipográfica.
- `SpanishComplexListSemicolon` separa grupos coordinados en listas largas con
  punto y coma.
- `SpanishQuoteStyle` es una regla desactivada por defecto y sensible al
  dialecto que sugiere `«»` en España y `“”` fuera de España. Nunca toca texto
  que ya usa comillas tipográficas o angulares, lo que mantiene seguros a Typst
  y a otros analizadores de comillas tipográficas.
- El lexer trata las comillas ASCII, las comillas tipográficas y `«»` como
  tokens de cita, y el emparejamiento de comillas admite anidamiento.

## Estilo y dialecto

- `SpanishAnglicisms`, `SpanishWordiness`, `SpanishLightVerb`,
  `SpanishMenteStacking` y `SpanishLongNounChain` cubren estilo, anglicismos,
  verbosidad, verbos ligeros, acumulación de `-mente` y cadenas nominales
  largas.
- `SpanishMuletillas` señala expresiones de relleno habituales como `de hecho`,
  `en plan`, `es que` al inicio de una oración y `pues`.
- `SpanishRedundancy` señala redundancias como `subir arriba` o `más mejor`.
- `SpanishMisplacedSpaces` detecta un carácter que ha cruzado un límite de
  palabra, como `Quieroh acer` → `Quiero hacer` y `N opuede serc ierto` →
  `No puede ser cierto`. Solo actúa cuando las palabras corregidas son
  conocidas y el par unido no forma una única palabra conocida.
- `SpanishInclusiveStyle` es una regla opcional de política de estilo,
  desactivada por defecto.
- `SpanishVoseo` y `SpanishLeismo` dependen del dialecto: el voseo solo se
  señala en el perfil de España, y el leísmo solo fuera de España.
  `SpanishLaismoLoismo` señala laísmo y loísmo en todas las variantes.
- Se dejan intactas variantes aceptadas como `guion/guión` y
  `periodo/período`.

## Corpus de regresión

- `tests/corpus/gold/` es la puerta de falsos positivos con cero
  lints y un mínimo de 10 000 palabras.
- `tests/corpus/error/cases.tsv` impulsa el corpus de errores.
  Cada caso debe ser detectado por la regla indicada, la corrección debe
  coincidir exactamente y la oración corregida no debe producir ningún lint.
- `just test-corpus` ejecuta ambas puertas.

## Rendimiento

- El diccionario curado se genera en `data/spanish_words.bin` y
  `spanish_fst.bin` mediante los ejemplos invocados desde `just dictionary-es`.
  El blob de palabras usa un formato compacto con prefijos compartidos,
  metadatos plegados y una paleta de análisis morfológicos; `build.rs` lo
  comprime junto con el FST, los léxicos y la configuración con DEFLATE
  (Zopfli) y los binarios lo descomprimen al cargarlo. El LSP y la CLI cargan
  estos blobs precompilados en lugar de analizar y expandir el diccionario en
  texto al arrancar.
- `FstDictionary` guarda un FST de palabras en minúscula más un vector
  indexado de palabra/metadatos. Las consultas exactas usan el FST; las
  difusas usan el mismo mapa con un autómata de Levenshtein.
- `jacinto-ls` aplaza la construcción del diccionario y del linter hasta que se
  abre un documento. En los cambios posteriores reutiliza el diccionario, los
  lints ignorados y el linter del documento, y solo reanaliza y revisa el
  búfer.
- El perfil de release usa LTO fat, una unidad de codegen, eliminación de
  símbolos, `opt-level = "s"` en dependencias y un ejecutable no PIE para
  evitar una tabla de reubicaciones dinámicas grande. `jacinto-ls` implementa
  el transporte JSON-RPC/LSP directamente sobre stdio o TCP sin `tower-lsp`.
- `examples/bench_startup.rs` es una pequeña ayuda de perfilado
  para los costes de arranque del diccionario y de `LintGroup`.

## Restricciones de diseño

- Solo español; el conjunto de reglas y los datos de inglés se han eliminado.
- Neovim es la única superficie soportada.
- Sin telemetría y sin acceso a la red en tiempo de ejecución.
- Los diagnósticos son configurables en el cliente, no impuestos por el
  servidor.
