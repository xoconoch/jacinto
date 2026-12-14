# Catálogo de reglas del español de Jacinto

**Informe de investigación — 2026-12-04**

> **Nota de actualización (2026-12-09):** este catálogo se redactó sobre una
> instantánea de 32 reglas. En Jacinto 2.7.1 hay **103 reglas de español**
> registradas. Las carencias que se describen más abajo —POS de español,
> paradigmas verbales, concordancia del predicado y acentos interrogativos
> indirectos— ya se han abordado en su mayor parte: esMorph está integrado,
> existen los mapas verbales y se añadieron las reglas correspondientes. El
> catálogo se conserva como registro de priorización; las instantáneas de las
> secciones 2 y 3 son históricas y no reflejan el estado actual del árbol.

**Alcance:** una taxonomía priorizada de reglas de gramática, estilo, ortografía y
acentuación del español para Jacinto, el fork de Harper centrado solo en español
y con Neovim como primer objetivo. La meta es alcanzar la amplitud de Harper sin
importar reglas del inglés ni copiar el texto de reglas propietarias.

**Método:** el informe se basa en el motor de reglas actual de `jacinto-core` y en
los metadatos del diccionario, en las 32 reglas de español registradas en
`jacinto-core/src/linting/spanish/`, en la canalización de morfología nominal
(`tools/spanish_nominals.tsv`), en la puerta de corpus limpio de
`jacinto-core/tests/corpus.rs` y en obras de referencia públicas de la RAE/ASALE
y de FundéuRAE. Todos los ejemplos y descripciones que siguen son originales.

---

## 1. Resumen ejecutivo

El encargo describe 19 reglas de español. En el commit `6da9bfae` el árbol tiene
**32 reglas de español registradas**, y la cifra sigue moviéndose. La cifra de 19
reglas se queda muy corta; este catálogo usa la instantánea de 32 reglas como
línea base para no proponer trabajo que ya existe.

El catálogo contiene **173 reglas**: **57 P0**, **57 P1** y **59 P2**. De ellas,
**145 son totalmente nuevas**, **22 amplían una regla existente** y **6 ya
existen y se listan solo por completitud**. Es cobertura nueva suficiente para
llevar a Jacinto de 32 reglas a la amplitud de Harper manteniendo el alcance
exclusivo del español.

La secuencia de mayor rendimiento es:

1. **Publicar primero las reglas deterministas respaldadas por léxico.** La tilde
   diacrítica, los homófonos, la puntuación, las mayúsculas, la apócope y las
   formas verbales irregulares dan cobertura visible con rapidez y son seguras de
   probar.
2. **La base de morfología nominal ya es amplia; el siguiente cuello de botella
   son los verbos y la sintaxis.** El diccionario tiene 10,243 entradas marcadas,
   construidas a partir de la semilla curada a mano más 11,342 superficies
   nominales en `tools/spanish_nominals.tsv` (6,765 superficies de sustantivo de
   3,371 lemas; 4,577 superficies de adjetivo de 1,359 lemas; conflictos
   descartados). La concordancia ya puede apuntar a vocabulario real, pero aún
   faltan paradigmas verbales, concordancia del predicado y etiquetado de
   categorías gramaticales (POS) para el español.
3. **No confiar en el etiquetador POS actual para el español.** `Document::parse`
   aplica el etiquetador Brill del inglés a los tokens del español. Las reglas que
   necesitan POS deben esperar a un etiquetador de español o usar listas de
   palabras de clase cerrada y sintaxis local.
4. **Tratar las reglas de estilo y regionales como sugerencias, no como errores.**
   Los anglicismos, los regionalismos léxicos y «en base a» son decisiones de
   registro; marcarlos como errores gramaticales generará falsos positivos y
   erosionará la confianza.

### 1.1 Definiciones de prioridad

| Nivel | Significado | Estado por defecto |
|---|---|---|
| **P0** | Errores cotidianos; alta frecuencia; riesgo bajo o medio de falsos positivos; alta visibilidad. | Activas por defecto. |
| **P1** | Errores comunes; requieren algo de contexto, metadatos o una lista léxica cerrada. | Activas por defecto tras las pruebas. |
| **P2** | Reglas de estilo, de cola larga, regionales o de alta ambigüedad. | Desactivadas por defecto o solo sugerencia; opcionales por proyecto. |

### 1.2 Códigos de categoría

`ACC` acentuación · `AGR` concordancia · `VER` verbos · `PRE` preposiciones ·
`HOM` homófonos · `PUN` puntuación · `CAP` mayúsculas · `STY` estilo ·
`REG` regional · `ORT` ortografía · `ANG` anglicismo (estilo).

---

## 2. Dónde está Jacinto hoy

### 2.1 Reglas de español existentes

Instantánea: commit `6da9bfae`. El árbol de trabajo ya está añadiendo morfología
verbal del español, así que los recuentos de abajo cambiarán.

| # | Regla | Cobertura actual | Hueco principal |
|---|---|---|---|
| 1 | SpanishAdjectiveAgreement | Concordancia de sustantivo + adjetivo adyacente y prenominal usando género/número del diccionario. | Hay 1,359 lemas adjetivales disponibles; la regla solo ve pares adyacentes/prenominales, así que los adjetivos predicativos y los adjetivos invariables siguen siendo huecos. |
| 2 | SpanishAunNo | `aun no` + 48 verbos comunes → `aún no`. | Solo el marco `aun no`; otros contextos de `aun`/`aún` quedan sin cubrir. |
| 3 | SpanishCliticOrder | `lo me` → `me lo` y los demás órdenes de objeto + indirecto. | No cubre `le lo` → `se lo`, los órdenes enclíticos ni `me se` (regla aparte). |
| 4 | SpanishClosingMarks | Cierra `¿...` con `?` y `¡...` con `!`. | No hay signos mixtos (`¿¡...!?`) ni tratamiento de preguntas entrecomilladas. |
| 5 | SpanishContractions | `a el` → `al`, `de el` → `del`; `a el`/`de el` + pronombre → `a él`/`de él`. | Las dos contracciones del español, con distinción artículo/pronombre. |
| 6 | SpanishDequeismo | 20 verbos de cognición/habla (120 formas) + `de que` → `que`. | No cubre casos copulativos (`parece de que`, `es posible de que`) ni de oración sustantiva; no incluye la familia `a medida de que`. |
| 7 | SpanishDeterminerAgreement | Concordancia de artículos + sustantivo usando metadatos del diccionario. | Hay 3,371 lemas de sustantivo disponibles; la regla solo cubre artículos, así que demostrativos y cuantificadores siguen siendo huecos. |
| 8 | SpanishEchoHecho | `un/el/... echo` → `hecho`; `de echo` → `hecho`. | No cubre `estar echo` ni `echo` frente a `hecho` fuera de los marcos con determinante. |
| 9 | SpanishElAgua | `la/una` + 19 sustantivos femeninos con a- tónica → `el/un`. | No cubre el plural (`las aguas`), ni `arte/artes`, ni la concordancia de adjetivos. |
| 10 | SpanishFeminineExceptions | Sustantivos femeninos en `-o` que llevan `la`. | Lista curada pequeña (7 sustantivos); sin reglas productivas de sufijos. |
| 11 | SpanishHabemos | `habemos` → `hemos`. | Solo primera persona del plural; no completa el paradigma impersonal. |
| 12 | SpanishHaberSi | `haber si/ver` → `a ver si/ver`. | Solo una dirección; no cubre `a ver` frente a `haber` en otros marcos. |
| 13 | SpanishHabianImpersonal | `habían` + cuantificador → `había`. | Solo imperfecto; no cubre `han habido`; `hubieron` es una regla aparte. |
| 14 | SpanishHaParticiple | `a` + participio pasado → `ha` + participio. | No cubre `a`/`ha` fuera de la lista de participios ni la dirección inversa. |
| 15 | SpanishHayAhi | `hay` + verbo locativo → `ahí` + verbo. | No cubre `ahí muchos` → `hay muchos` ni la interjección `ay`. |
| 16 | SpanishHubieron | `hubieron` → `hubo`. | Solo pretérito; no cubre el compuesto `han habido`. |
| 17 | SpanishInterrogativeAccents | Acentúa interrogativos justo después de `¿`/`¡`. | No cubre preguntas indirectas (`No sé que hacer`). |
| 18 | SpanishLanguageCase | Pone en minúscula 17 nombres de idiomas en medio de la oración. | No cubre gentilicios/nacionalidades; lista fija. |
| 19 | SpanishMasculineExceptions | Sustantivos masculinos en `-a` que llevan `el`. | Lista curada pequeña (28 sustantivos); sin regla productiva para los griegos en `-ma`. |
| 20 | SpanishMiAccent | `mí` tras determinadas preposiciones. | Solo con seguidores seleccionados; sin modelo general de pronombre/preposición. |
| 21 | SpanishMonthDayCase | Pone en minúscula meses y días de la semana en medio de la oración. | Completa para meses/días; no cubre estaciones. |
| 22 | SpanishOpeningMarks | Añade `¿`/`¡` cuando una oración tiene signo de cierre y no de apertura. | No cubre signos mixtos ni preguntas entrecomilladas. |
| 23 | SpanishPorqueQuestion | `¿Porque...?` → `¿Por qué...?`. | Solo preguntas directas; no cubre el sustantivo `porqué` ni el relativo `por que`. |
| 24 | SpanishPrepositionRegime | 12 pares de alta confianza verbo + preposición incorrecta. | Lista pequeña; no cubre `insistir que`, `confiar que`, `fijarse que`, `tratar que`. |
| 25 | SpanishPronounOrder | `me se` → `se me` y variantes. | Solo `me/te/nos/os + se`; no cubre `le/les + lo/la` → `se lo`. |
| 26 | SpanishQueismo | 11 grupos de frases (51 formas superficiales) + `que` → `de que`. | Sin verbos de régimen; no cubre la familia `a pesar que`/`antes que`. |
| 27 | SpanishRedundancy | 18 frases redundantes: `subir arriba`, `más mejor`, `muy óptimo`, etc. | Lista cerrada; sin detector productivo de pleonasmos; quedan más casos de estilo. |
| 28 | SpanishSeQue | `se que` / `no se que` → `sé que`. | Solo marcos al inicio de oración; no cubre `sé`/`se` en general. |
| 29 | SpanishSiMismo | `si mismo` y `entre si` → `sí`. | No cubre `por sí`, `para sí`, `de por sí`, `consigo`. |
| 30 | SpanishSinoSiNo | `sino` + verbo → `si no` + verbo. | Contexto limitado; no cubre `sino` frente a `si no` en otros marcos. |
| 31 | SpanishTeTilde | `un/el/este/... te` y `tomar/beber te` → `té`. | Solo marcos fijos; no cubre `té`/`te` en general. |
| 32 | SpanishTuAccent | `tu` + 49 verbos de segunda persona → `tú`. | Lista fija de verbos; sin modelo general de pronombre/preposición. |

**Observaciones inmediatas**

- El conjunto existente es más fuerte en errores de **paradigma cerrado**:
  `habemos`, `habían`, `hubieron`, `a el`/`de el`, `me se`, `si mismo`,
  `sino` + verbo.
- Es más débil en **sintaxis y morfología verbal**: los metadatos nominales ya
  son amplios (10,243 entradas marcadas), pero la concordancia de
  adjetivo/determinante solo ve pares adyacentes/prenominales, y no hay paradigma
  verbal del español ni etiquetador POS fiable.
- Cubre los acentos interrogativos **directos**, pero no los **indirectos**.
- Cubre una porción de `aun no`, pero no el contraste más amplio `aun`/`aún`.
- Cubre una dirección de `a ver`/`haber`, pero no la inversa ni la familia más
  amplia de homófonos.
- Las reglas más recientes cubren signos de cierre, `echo`/`hecho`, `hay`/`ahí`,
  redundancia y `ha` + participio. Están marcadas como `Ampliar` o `Existe` en el
  catálogo; no volver a implementarlas.
- `SpanishOpeningMarks`, `SpanishClosingMarks`, `SpanishMonthDayCase` y
  `SpanishLanguageCase` ya cubren varias de las reglas de
  mayúsculas/puntuación más visibles. El catálogo las marca como `Ampliar` o
  `Existe` y se centra en sus huecos.

### 2.2 Capacidades del motor

- **Weir** (`jacinto-core/src/weir/`) admite nodos de palabra, secuencia,
  alternancia, filtro, negación, puntuación y UPOS, además de `becomes`,
  `strategy`, `kind`, `scope`, `description`, `message`, `test` y `allows`. No
  tiene grupos de captura, morfología ni concordancia. `MapPhraseLinter` ya
  compila expresiones Weir mediante `weir_expr_to_expr`.
- **`ExprLinter`** admite reglas con ámbito de fragmento u oración y
  `match_to_lint_with_context` para los tokens circundantes (las porciones
  completas anteriores/posteriores dentro del fragmento).
- **`LintGroup`** registra las reglas de español solo cuando el idioma del
  dialecto es español, y `default_config.json` controla la activación por regla.
- **`LintKind`** ya tiene el vocabulario adecuado: `Agreement`, `Capitalization`,
  `Grammar`, `Punctuation`, `Redundancy`, `Regionalism`, `Style`, `Spelling`,
  `Typo`, `Usage`, `WordChoice`, `WordOrder`.
- **No existe silabación del español** en el árbol. Las reglas de acentuación
  deben partir de un léxico curado; un silabificador es una generalización
  posterior.
- **No hay etiquetador POS de español** conectado. El campo `pos_tag` lo rellena
  el modelo Brill del inglés y no es fiable para el español. No construir reglas
  sobre él hasta que se sustituya o se complemente.

### 2.3 Restricciones de datos

Las cifras corresponden a la instantánea `6da9bfae`; el árbol de trabajo está
añadiendo datos verbales.

| Recurso | Estado actual | Consecuencia |
|---|---|---|
| Diccionario | 123,630 entradas | Buena cobertura ortográfica; la morfología nominal ya es amplia. |
| Metadatos de género/número | 10,243 entradas marcadas de la semilla curada a mano + 11,342 superficies nominales: 6,765 superficies de sustantivo (3,371 lemas) + 4,577 superficies de adjetivo (1,359 lemas) de kaikki; conflictos descartados | La concordancia puede apuntar a vocabulario real; las reglas de predicado y cuantificadores aún necesitan sintaxis. |
| Metadatos verbales | `VerbData` tiene marcas de enlace/auxiliar, sin paradigma de persona/tiempo/modo del español | Las reglas de conjugación necesitan una nueva tabla verbal del español. |
| Etiquetador POS | Modelo Brill del inglés aplicado al español | `pos_tag` es inutilizable para reglas de concordancia/subjuntivo del español. |
| Silabación | Ninguna | La acentuación necesita un léxico o un nuevo silabificador. |
| Corpus limpio | 4 archivos oro, 329 palabras, puerta de cero lints | Pequeño; ampliarlo por dialecto y registro antes de añadir un conjunto de reglas tan grande. |
| Dialectos | `Spain`, `Mexico`, `Argentina` | Las reglas regionales se pueden condicionar; no marcar variantes como errores. |

---

## 3. Taxonomía de un vistazo

| Categoría | P0 | P1 | P2 | Total |
|---|---:|---:|---:|---:|
| Acentuación | 19 | 6 | 3 | 28 |
| Concordancia | 9 | 8 | 4 | 21 |
| Verbos | 9 | 13 | 8 | 30 |
| Preposiciones | 6 | 8 | 4 | 18 |
| Homófonos | 6 | 6 | 4 | 16 |
| Puntuación | 5 | 6 | 4 | 15 |
| Mayúsculas | 3 | 4 | 5 | 12 |
| Estilo | 0 | 3 | 7 | 10 |
| Regional | 0 | 3 | 5 | 8 |
| Ortografía | 0 | 0 | 5 | 5 |
| Estilo (anglicismo) | 0 | 0 | 10 | 10 |
| **Total** | **57** | **57** | **59** | **173** |

**Cómo leer los recuentos:** P0 está deliberadamente cargado al principio con
acentuación y concordancia porque esos errores son los más visibles. P2 concentra
la mayor parte de la cola larga de estilo, regionalismos y anglicismos, donde un
corrector debe sugerir en lugar de corregir.

---

## 4. Catálogo

**Leyenda de `Necesita`:** `—` nada; `Morfología` metadatos de género/número/verbo;
`POS` etiquetado de categoría gramatical o de clase cerrada; `Silabificación`
estructura silábica; las combinaciones indican que se requieren ambas cosas.

**Leyenda de `Impl.`:** `Weir` = patrones fijos de frase/palabra expresables en el
AST de Weir actual; `Expr` = `SequenceExpr`/`ExprMap`/conjuntos de palabras sin
sintaxis completa; `Ctx` = `Linter` personalizado o `match_to_lint_with_context`,
un etiquetador de español o un modelo sintáctico/de concordancia. `+léxico`
significa que una lista de palabras curada forma parte de la implementación.

**Leyenda de `Estado`:** `Nueva` = totalmente nueva; `Ampliar` = se construye
sobre una regla existente; `Existe` = ya implementada, listada por completitud.

**Etiquetas de frecuencia:** `Alta`/`Media`/`Baja` son etiquetas cualitativas de
triaje, no recuentos de corpus. Validarlas contra CORPES o un corpus de proyecto
antes de fijar los valores por defecto.

**ID de regla:** `P{nivel}-{categoría}-{nn}` son identificadores del catálogo para
seguimiento y nombres de pruebas, no necesariamente las claves finales de
`default_config.json`.

### 4.1 P0 — Errores cotidianos

#### Acentuación

> **Estado (2026-12):** P0-ACC-01 a P0-ACC-19 y P1-ACC-01 a P1-ACC-06 están
> implementadas. El motor general vive en `jacinto-core/src/syllables.rs`; los
> acentos léxicos provienen del archivo generado
> `jacinto-core/data/spanish_accent_lexicon.tsv`. `guion`/`guión` se trata como
> variante aceptada en lugar de error.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-ACC-01` | ACC | él vs el (pronombre vs artículo) | Él libro es nuevo. → El libro es nuevo. | Alta. Un acento de más o de menos en un monosílabo es muy visible. | Bajo: exige un sustantivo tras el artículo o un verbo tras el pronombre. | — | Expr | Nueva |
| `P0-ACC-02` | ACC | tú vs tu (pronombre vs posesivo) | Tu eres mi amigo. → Tú eres mi amigo. | Alta. Error típico de mensajes y redes. | Bajo: el verbo en segunda persona desambigua. | Morfología/POS | Expr | Nueva |
| `P0-ACC-03` | ACC | mí vs mi (pronombre vs posesivo) | A mi me gusta el café. → A mí me gusta el café. | Alta. Contexto preposicional muy estable. | Bajo: preposición antes del pronombre. | — | Weir/Expr | Nueva |
| `P0-ACC-04` | ACC | sé vs se (verbo saber vs pronombre) | Yo se la respuesta. → Yo sé la respuesta. | Alta. Muy visible y frecuente. | Medio: «se» tiene varios usos gramaticales. | POS | Expr | Ampliar |
| `P0-ACC-05` | ACC | dé vs de (subjuntivo vs preposición) | Espero que me de el libro. → Espero que me dé el libro. | Alta. Frecuente en peticiones y subjuntivo. | Medio: hace falta un disparador de subjuntivo. | Morfología/POS | Ctx | Nueva |
| `P0-ACC-06` | ACC | té vs te (bebida vs pronombre) | Quiero un te. → Quiero un té. | Media. Contexto fijo y fácil. | Bajo: determinante + sustantivo. | — | Weir/Expr | Nueva |
| `P0-ACC-07` | ACC | sí vs si (afirmación/reflexivo vs condicional) | Dijo que si. → Dijo que sí. | Alta. Respuesta/reflexivo frente a condicional. | Medio: «si» condicional es muy común. | POS | Expr | Nueva |
| `P0-ACC-08` | ACC | más vs mas (comparativo vs conjunción) | Quiero mas café. → Quiero más café. | Alta. «mas» literario es raro. | Bajo/Medio: «mas» conjunción literaria. | — | Expr | Nueva |
| `P0-ACC-09` | ACC | aún vs aun (todavía vs incluso) | Aun no ha llegado. → Aún no ha llegado. | Alta. Cambia el significado. | Medio: «aun» = incluso/siquiera. | POS/contexto | Ctx | Ampliar |
| `P0-ACC-10` | ACC | qué vs que en pregunta indirecta | No sé que hacer. → No sé qué hacer. | Muy alta. Acento interrogativo en pregunta indirecta. | Bajo: verbo de duda/pregunta antes de «que». | POS | Expr | Nueva |
| `P0-ACC-11` | ACC | cómo vs como en pregunta indirecta | No importa como lo hagas. → No importa cómo lo hagas. | Alta. «como» también es comparativo/causal. | Medio: varias funciones de «como». | POS | Ctx | Nueva |
| `P0-ACC-12` | ACC | dónde vs donde en pregunta indirecta | Le pregunté donde vivía. → Le pregunté dónde vivía. | Alta. Contexto de verbo interrogativo. | Bajo. | POS | Expr | Nueva |
| `P0-ACC-13` | ACC | cuándo vs cuando en pregunta indirecta | Dime cuando vienes. → Dime cuándo vienes. | Alta. «cuando» también es temporal. | Medio: «cuando» temporal. | POS | Ctx | Nueva |
| `P0-ACC-14` | ACC | cuál, quién y cuánto en pregunta indirecta | No sé cual elegir. Pregúntale quien es. Mira cuanto ha crecido. → No sé cuál elegir. Pregúntale quién es. Mira cuánto ha crecido. | Alta. Misma familia de interrogativos. | Bajo/Medio: usos relativos. | POS | Expr/Ctx | Nueva |
| `P0-ACC-15` | ACC | por qué, porque, porqué y por que | ¿Porque no vienes? No sé el porque. El motivo porqué. → ¿Por qué no vienes? No sé el porqué. El motivo por que. | Muy alta. Cuatro formas confundidas a diario. | Medio: cuatro formas y contexto. | POS | Ctx | Ampliar |
| `P0-ACC-16` | ACC | agudas sin tilde (léxico) | tambien, despues, ademas, quizas, cancion, pais → también, después, además, quizás, canción, país | Alta. La tilde es el error ortográfico más visible. | Bajo con lista curada; alto con reglas ingenuas. | Silabificación/léxico | Expr+léxico | Nueva |
| `P0-ACC-17` | ACC | llanas sin tilde (léxico) | arbol, lapiz, facil, movil, util → árbol, lápiz, fácil, móvil, útil | Alta. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |
| `P0-ACC-18` | ACC | esdrújulas sin tilde (léxico) | medico, telefono, musica, pagina → médico, teléfono, música, página | Alta. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |
| `P0-ACC-19` | ACC | hiatos sin tilde (léxico) | baul, oido, caida, leido, reir, sonreir → baúl, oído, caída, leído, reír, sonreír | Alta. El hablante tiende a diptongar. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |

#### Concordancia

> **Estado (2026-12):** implementadas en el bloque de concordancia:
> `SpanishSubjectVerbAgreement`, `SpanishPredicateAdjectiveAgreement`,
> `SpanishParticipleAgreement`, `SpanishImpersonalSeAgreement`,
> `SpanishAppositiveAgreement`, `SpanishApocope` y
> `SpanishGenderSuffix`. Las entradas del catálogo que siguen se mantienen como la
> especificación detallada.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-AGR-01` | AGR | concordancia sujeto-verbo | Los niños juega en el parque. → Los niños juegan en el parque. | Muy alta. Núcleo de la gramática. | Medio: sujetos coordinados, colectivos e inversión. | Morfología/POS | Ctx | Nueva |
| `P0-AGR-02` | AGR | la gente + verbo singular | La gente piensan que es fácil. → La gente piensa que es fácil. | Alta. «gente» es singular. | Bajo. | Morfología | Expr | Nueva |
| `P0-AGR-03` | AGR | colectivo + verbo | El equipo ganaron el partido. → El equipo ganó el partido. | Alta en noticias y deportes. | Medio: algunos colectivos admiten plural; dialecto. | Morfología/POS | Ctx | Nueva |
| `P0-AGR-04` | AGR | se impersonal + sustantivo plural | Se vende casas. → Se venden casas. | Alta. Muy común en anuncios. | Medio: «se» pasivo/impersonal. | POS | Ctx | Nueva |
| `P0-AGR-05` | AGR | han habido → ha habido | Han habido muchos problemas. → Ha habido muchos problemas. | Alta. «haber» impersonal va siempre en singular. | Bajo. | — | Weir/Expr | Nueva |
| `P0-AGR-06` | AGR | pronombre + verbo incoherentes | Yo son médico. Tú soy amable. Ustedes es bienvenido. → Yo soy médico. Tú eres amable. Ustedes son bienvenidos. | Alta en escritura de aprendizaje. | Bajo: pronombre y verbo adyacentes. | Morfología | Expr | Nueva |
| `P0-AGR-07` | AGR | concordancia de cuantificadores | Mucho gente vino. Poco personas. → Mucha gente vino. Pocas personas. | Alta. El cuantificador concuerda con el sustantivo. | Medio: «mucho» puede ser adverbio. | Morfología/POS | Expr | Nueva |
| `P0-AGR-08` | AGR | apócope (cualquier, gran, veintiún, cien, primer, tercer, algún, ningún) | Cualquiera persona. Grande hombre. Veintiuno libros. Ciento libros. Primero día. Tercero año. Alguno problema. Ninguno problema. → Cualquier persona. Gran hombre. Veintiún libros. Cien libros. Primer día. Tercer año. Algún problema. Ningún problema. | Alta. La apócope es un patrón central. | Bajo/Medio: «grande» predicativo; «cien» vs «ciento». | Morfología/POS | Expr | Nueva |
| `P0-AGR-09` | AGR | concordancia de gustar y verbos de afección | Me gusta las manzanas. Le encanta los libros. Nos duele las piernas. → Me gustan las manzanas. Le encantan los libros. Nos duelen las piernas. | Alta. Error muy frecuente con gustar, encantar, doler, interesar y faltar. | Medio: el sujeto va pospuesto y puede ser singular o infinitivo. | Morfología/POS | Ctx | Nueva |

#### Verbos

> **Estado (2026-12):** implementadas en el bloque verbal:
> `SpanishSubjunctiveMood`, `SpanishConditionalProtasis`,
> `SpanishVerbPeriphrasis`, `SpanishGerundMisuse`, `SpanishSerEstar`,
> `SpanishCliticPlacement`, `SpanishCliticDuplication`,
> `SpanishImperativeClitics`, `SpanishPreteriteEndings`,
> `SpanishIrregularForms` y `SpanishHaberImpersonal`. Las entradas del catálogo
> se mantienen como la especificación detallada y el trabajo pendiente de cola
> larga.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-VER-01` | VER | presente irregular (sabo, cabo, haiga) | Yo sabo. Yo cabo. Yo haiga terminado. → Yo sé. Yo quepo. Yo haya terminado. | Media. Común en habla infantil/informal. | Bajo: formas exactas. | Morfología | Weir | Nueva |
| `P0-VER-02` | VER | pretérito irregular (andé, tení, hacé, dijé, vini, poní, quisi, conducí, satisfací, satisfació) | Ayer andé. Yo tení. Yo hacé. Yo dijé. Yo vini. Yo poní. Yo quisi. Yo conducí. Yo satisfací. Él satisfació. → Ayer anduve. Yo tuve. Yo hice. Yo dije. Yo vine. Yo puse. Yo quise. Yo conduje. Yo satisfice. Él satisfizo. | Media. Los pretéritos fuertes son un hueco de paradigma. | Bajo: formas exactas. | Morfología | Weir | Nueva |
| `P0-VER-03` | VER | participios irregulares (rompido, escribido, abrido, ponido, hacido, dicido, morido, volvido) | He rompido. He escribido. He abrido. He ponido. He hacido. He dicido. Ha morido. He volvido. → He roto. He escrito. He abierto. He puesto. He hecho. He dicho. Ha muerto. He vuelto. | Media. Muy visible en escritura infantil/informal. | Bajo: formas exactas. | Morfología | Weir | Nueva |
| `P0-VER-04` | VER | segunda persona -stes (dijistes, vinistes, cantastes, comistes, fuistes, hicistes, hablastes, hubistes) | Tú dijistes. Tú vinistes. Tú cantastes. Tú comistes. Tú fuistes. Tú hicistes. Tú hablastes. Tú hubistes. → Tú dijiste. Tú viniste. Tú cantaste. Tú comiste. Tú fuiste. Tú hiciste. Tú hablaste. Tú hubiste. | Alta en escritura informal; estigmatizado. | Bajo: formas exactas. | Morfología | Weir | Nueva |
| `P0-VER-05` | VER | tercera persona -ieron (dijieron, trajieron) | Ellos dijieron. Ellos trajieron. → Ellos dijeron. Ellos trajeron. | Media. Error analógico. | Bajo. | Morfología | Weir | Nueva |
| `P0-VER-06` | VER | imperativos homófonos (has/haz, ves/ve) | Has la tarea. Ves al mercado. → Haz la tarea. Ve al mercado. | Alta. «has» y «ves» son verbos frecuentes. | Medio: «has» auxiliar; «ves» de ver. | POS | Expr | Nueva |
| `P0-VER-07` | VER | tilde en imperativos con enclíticos (dámelo, cómpralo) | Damelo. Compralo. → Dámelo. Cómpralo. | Media. Imperativos con enclíticos. | Bajo. | Morfología | Weir | Nueva |
| `P0-VER-08` | VER | perífrasis con «a» (voy hacer, empezar hacer, aprender hacer) | Voy hacer la cena. Empecé hacer ejercicio. Aprendí hacer pan. → Voy a hacer la cena. Empecé a hacer ejercicio. Aprendí a hacer pan. | Alta. Omisión muy común. | Bajo: auxiliar + infinitivo. | POS | Expr | Nueva |
| `P0-VER-09` | VER | condicional en la prótasis (si tendría, si habría) | Si tendría dinero, viajaría. Si habría sabido, habría venido. → Si tuviera dinero, viajaría. Si hubiera sabido, habría venido. | Alta. Estigmatizado en registro cuidado. | Bajo: «si» + condicional. | POS | Ctx | Nueva |

#### Preposiciones

> **Estado (2026-12):** implementados: el régimen verbal y nominal, las
> preposiciones básicas `por/para` y de lugar, las locuciones prepositivas
> (incluido el dequeísmo inverso) y el queísmo de régimen (`insiste que` →
> `insiste en que`).

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-PRE-01` | PRE | dequeísmo (parece de que, es posible de que, me alegra de que) | Parece de que va a llover. Es posible de que venga. Me alegra de que estés bien. → Parece que va a llover. Es posible que venga. Me alegra que estés bien. | Alta. Muy estigmatizado en registro culto. | Bajo/Medio: algunos verbos sí rigen «de». | POS | Ctx | Ampliar |
| `P0-PRE-02` | PRE | queísmo (me alegro que, me acuerdo que, me olvidé que) | Me alegro que hayas venido. Me acuerdo que era martes. Me olvidé que tenía que llamar. → Me alegro de que hayas venido. Me acuerdo de que era martes. Me olvidé de que tenía que llamar. | Alta. Frecuente y menos estigmatizado que el dequeísmo. | Bajo: verbo pronominal + «de». | POS | Expr/Ctx | Ampliar |
| `P0-PRE-03` | PRE | queísmo con verbos de régimen (insistir que, confiar que, fijarse que, tratar que) | Insistió que fuéramos. Confío que salga bien. Se fijó que faltaba algo. Trato que estés cómodo. → Insistió en que fuéramos. Confío en que salga bien. Se fijó en que faltaba algo. Trato de que estés cómodo. | Alta. Se omite la preposición de régimen. | Bajo/Medio: algunos verbos admiten ambas construcciones. | POS | Ctx | Ampliar |
| `P0-PRE-04` | PRE | a pesar que, antes que, después que, en caso que | A pesar que llovía, salimos. Antes que llegues, avísame. Después que cenes, llámame. En caso que vengas, avisa. → A pesar de que llovía, salimos. Antes de que llegues, avísame. Después de que cenes, llámame. En caso de que vengas, avisa. | Alta. Locución conjuntiva + «de» fija. | Bajo: patrones exactos. | POS | Weir/Expr | Nueva |
| `P0-PRE-05` | PRE | dequeísmo inverso en locuciones (a menos de que, a no ser de que, una vez de que, a medida de que, de manera de que, así es de que) | A menos de que llueva. A no ser de que vengas. Una vez de que termine. A medida de que crece. De manera de que funcione. Así es de que vamos. → A menos que llueva. A no ser que vengas. Una vez que termine. A medida que crece. De manera que funcione. Así es que vamos. | Media. Expresiones fijas con un «de» de más. | Bajo: patrones exactos. | — | Weir | Nueva |
| `P0-PRE-06` | PRE | en base a, de acuerdo a, en relación a | En base a lo dicho. De acuerdo a la ley. En relación a tu pregunta. → Con base en lo dicho. De acuerdo con la ley. En relación con tu pregunta. | Alta en prosa administrativa y de negocios. | Medio: «de acuerdo a» es común en América; registro. | POS | Weir/Expr | Nueva |

#### Homófonos

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-HOM-01` | HOM | a ver vs haber | Vamos haber qué pasa. Debe a ver llegado. → Vamos a ver qué pasa. Debe haber llegado. | Muy alta. Pareja clásica de homófonos. | Bajo: contextos fijos. | POS | Expr | Ampliar |
| `P0-HOM-02` | HOM | ahí vs hay vs ay | Hay está el libro. Ahí muchos problemas. Hay, qué dolor. → Ahí está el libro. Hay muchos problemas. Ay, qué dolor. | Muy alta. Tres formas frecuentes. | Bajo: la sintaxis las distingue. | POS | Expr | Ampliar |
| `P0-HOM-03` | HOM | haya vs halla vs allá | Halla venido. Haya el tesoro. Allá está; haya lejos. → Haya venido. Halla el tesoro. Allá está; allá lejos. | Muy alta. | Medio: tres formas y contexto. | POS | Ctx | Nueva |
| `P0-HOM-04` | HOM | vaya vs valla vs baya | Valla a casa. La vaya del jardín. La valla es un fruto. → Vaya a casa. La valla del jardín. La baya es un fruto. | Alta. | Medio: tres formas. | POS | Ctx | Nueva |
| `P0-HOM-05` | HOM | echo vs hecho | Echo de menos. Está echo. → Echo de menos. Está hecho. | Alta. | Bajo: «echo» de echar frente a «hecho» de hacer. | POS | Expr | Ampliar |
| `P0-HOM-06` | HOM | tubo vs tuvo | El tuvo de agua. Él tubo razón. → El tubo de agua. Él tuvo razón. | Alta. | Bajo: sustantivo frente a verbo. | POS | Expr | Nueva |

#### Puntuación

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-PUN-01` | PUN | faltan ¿ o ¡ de apertura | Qué hora es? Cómo estás! → ¿Qué hora es? ¡Cómo estás! | Muy alta en escritura informal. El español exige signos pares. | Bajo: límite de oración. | — | Expr | Ampliar |
| `P0-PUN-02` | PUN | coma vocativa | Hola Juan. Buenos días señor. → Hola, Juan. Buenos días, señor. | Alta. Muy visible. | Medio: hay que reconocer nombres y tratamientos. | POS | Ctx | Nueva |
| `P0-PUN-03` | PUN | coma en enumeraciones | Compré manzanas naranjas y peras. → Compré manzanas, naranjas y peras. | Alta. Puntuación de listas. | Medio: la «y» puede unir pares. | POS | Ctx | Nueva |
| `P0-PUN-04` | PUN | coma decimal | El valor es 3.14. → El valor es 3,14. | Alta en textos técnicos y administrativos. | Medio: México usa punto; dialecto. | — | Expr | Nueva |
| `P0-PUN-05` | PUN | cierres de ¿? y ¡! | ¿Qué es esto. ¡Qué alegría. → ¿Qué es esto? ¡Qué alegría! | Alta. Los signos de apertura deben cerrarse con el signo correspondiente. | Bajo: límite de oración. | — | Expr | Existe |

#### Mayúsculas

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P0-CAP-01` | CAP | meses en minúscula | En Enero hace frío. → En enero hace frío. | Alta. Muy común. | Bajo: nombres de meses. | — | Weir | Existe |
| `P0-CAP-02` | CAP | días en minúscula | El Lunes voy. → El lunes voy. | Alta. | Bajo: nombres de días. | — | Weir | Existe |
| `P0-CAP-03` | CAP | idiomas y gentilicios en minúscula | Hablo Español. Soy Madrileño. → Hablo español. Soy madrileño. | Alta. En español son nombres comunes. | Bajo/Medio: nombres propios en títulos. | POS | Expr | Existe |


### 4.2 P1 — Errores comunes

#### Acentuación

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-ACC-01` | ACC | solo adverbial sin tilde | Sólo quiero ayuda. → Solo quiero ayuda. | Media. La RAE prefiere «solo» sin tilde; «sólo» sigue apareciendo. | Alto: ambigüedad real y preferencia de estilo. | POS | Weir/Expr | Nueva |
| `P1-ACC-02` | ACC | demostrativos sin tilde (este, ese, aquel) | Éste es mi libro. Aquélla casa. → Este es mi libro. Aquella casa. | Media. La RAE no acentúa los demostrativos. | Alto: «éste» todavía se enseña en algunos manuales. | POS | Weir/Expr | Nueva |
| `P1-ACC-03` | ACC | guion sin tilde | El guión es útil. → El guion es útil. | Media. La RAE prefiere «guion»; «guión» está extendido. | Alto: variante aceptada por muchos hablantes. | — | Weir | Nueva |
| `P1-ACC-04` | ACC | fue, fui, dio y vio sin tilde | Yo fuí. Él dió. Él vió. → Yo fui. Él dio. Él vio. | Media. Hipercorrección en monosílabos. | Bajo: formas exactas. | — | Weir | Nueva |
| `P1-ACC-05` | ACC | hiatos verbales (reír, sonreír, freír, oír) | Quiero reir. Voy a sonreir. No te oi. → Quiero reír. Voy a sonreír. No te oí. | Media. La tilde rompe el diptongo. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |
| `P1-ACC-06` | ACC | porqué sustantivo con tilde | No sé el porque. Los porques. → No sé el porqué. Los porqués. | Media. Se confunde con «porque». | Bajo: determinante + sustantivo. | POS | Expr | Ampliar |

#### Concordancia

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-AGR-01` | AGR | concordancia de adjetivo predicativo | Las casas son grande. Los libros están roto. → Las casas son grandes. Los libros están rotos. | Alta. La regla actual solo ve pares adyacentes. | Medio: adjetivos invariables y falsos positivos. | Morfología/POS | Ctx | Ampliar |
| `P1-AGR-02` | AGR | concordancia de determinantes (este, mucho, poco) | Este casa es grande. Mucho gente. Poco personas. → Esta casa es grande. Mucha gente. Pocas personas. | Alta. La regla actual solo cubre artículos. | Medio: cuantificadores adverbiales. | Morfología | Expr | Ampliar |
| `P1-AGR-03` | AGR | plural de femeninos con a- tónica | Los aguas. Los águilas. Los aulas. → Las aguas. Las águilas. Las aulas. | Alta. Error típico tras aprender «el agua». | Bajo. | Morfología | Expr | Ampliar |
| `P1-AGR-04` | AGR | artículo de femeninos por sufijo (-ción, -dad, -tad, -umbre, -ie, -sis) | El canción. El universidad. El libertad. El costumbre. → La canción. La universidad. La libertad. La costumbre. | Alta. Pista de género muy productiva. | Medio: excepciones y palabras ambiguas. | Morfología | Expr | Ampliar |
| `P1-AGR-05` | AGR | el arte, las artes; el hacha, las hachas; el alma, las almas | Los artes. Los hachas. Los almas. → Las artes. Las hachas. Las almas. | Media. Género irregular que invita a hipercorregir. | Bajo. | Morfología | Expr | Ampliar |
| `P1-AGR-06` | AGR | cada + singular | Cada personas. Cada libros. → Cada persona. Cada libro. | Media. Error frecuente. | Bajo. | POS | Expr | Nueva |
| `P1-AGR-07` | AGR | sendos/sendas | Sendos casas. Sendas libros. → Sendas casas. Sendos libros. | Baja. Registro formal. | Bajo. | Morfología | Expr | Nueva |
| `P1-AGR-08` | AGR | ambos/ambas | Ambas libros. Ambos casas. → Ambos libros. Ambas casas. | Media. | Bajo. | Morfología | Expr | Nueva |

#### Verbos

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-VER-01` | VER | ser/estar con profesión, nacionalidad, origen y ubicación | Está médico. Estoy español. Juan es en casa. → Es médico. Soy español. Juan está en casa. | Alta en aprendices; media en nativos. | Medio: la ubicación de eventos usa «ser»; la de personas y cosas usa «estar». | POS | Ctx | Nueva |
| `P1-VER-02` | VER | ser/estar con estados transitorios | Es enfermo. Es casado. Es contento. → Está enfermo. Está casado. Está contento. | Media. | Medio: algunos adjetivos admiten ambos. | POS | Ctx | Nueva |
| `P1-VER-03` | VER | ser para ubicación de eventos | La fiesta está en casa. El concierto está en Madrid. → La fiesta es en casa. El concierto es en Madrid. | Media. Los eventos se ubican con «ser»; las personas y cosas con «estar». | Medio: la distinción depende del sujeto (evento frente a persona o cosa). | POS | Ctx | Nueva |
| `P1-VER-04` | VER | colocaciones con haber/tener (tener frío, tener 20 años) | Soy 20 años. Estoy 20 años. → Tengo 20 años. Tengo 20 años. | Alta. Colocaciones muy frecuentes. | Bajo/Medio: «hace frío» frente a «tengo frío». | POS | Ctx | Nueva |
| `P1-VER-05` | VER | desde hace + tiempo | Vivo aquí desde dos años. → Vivo aquí desde hace dos años. | Media. | Medio: «desde» + punto temporal es correcto. | POS | Ctx | Nueva |
| `P1-VER-06` | VER | llevar + tiempo + gerundio | Llevo dos años trabajo aquí. → Llevo dos años trabajando aquí. | Media. | Medio: «llevar» + sustantivo es correcto. | POS | Ctx | Nueva |
| `P1-VER-07` | VER | gerundio de posterioridad | Estudió mucho, aprobando el examen. → Estudió mucho y aprobó el examen. | Media en prensa y prosa descuidada. | Alto: el gerundio simultáneo/causal es correcto. | POS | Ctx | Nueva |
| `P1-VER-08` | VER | gerundio especificativo | Un libro conteniendo recetas. → Un libro que contiene recetas. | Media. Calco del inglés y estilo administrativo. | Alto: el gerundio modificador puede ser válido. | POS | Ctx | Nueva |
| `P1-VER-09` | VER | progresivo con verbos de estado | Estoy sabiendo la verdad. Estoy teniendo problemas. → Sé la verdad. Tengo problemas. | Media en aprendices. | Alto: «estoy teniendo» puede ser enfático. | POS | Ctx | Nueva |
| `P1-VER-10` | VER | deber vs deber de | Debo de estudiar para el examen. → Debo estudiar para el examen. | Alta. «deber de» expresa probabilidad. | Alto: la distinción se neutraliza en muchas variedades. | POS | Ctx | Nueva |
| `P1-VER-11` | VER | subjuntivo tras emoción/evaluación | Me alegra que vienes. Es bueno que vienes. → Me alegra que vengas. Es bueno que vengas. | Alta. Gramática central. | Medio: algunas matrices admiten indicativo. | POS | Ctx | Nueva |
| `P1-VER-12` | VER | subjuntivo tras negación | No es verdad que viene. No parece que viene. → No es verdad que venga. No parece que venga. | Alta. | Medio: «no es verdad que» puede citar una creencia. | POS | Ctx | Nueva |
| `P1-VER-13` | VER | hacer impersonal del clima | Hacen frío. Hacen calor. → Hace frío. Hace calor. | Media. Error típico de aprendices. | Bajo: «hacer» climático es impersonal. | POS | Expr | Nueva |

#### Preposiciones

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-PRE-01` | PRE | por/para básico | Gracias para venir. Trabajo por una empresa. Estudio para médico. → Gracias por venir. Trabajo para una empresa. Estudio para ser médico. | Alta en aprendices. | Alto: muchos contextos admiten ambos. | POS | Ctx | Nueva |
| `P1-PRE-02` | PRE | por/para destino | Voy para Madrid. → Voy a Madrid. | Media. «Salgo para Madrid» sí es correcto. | Alto: «para» indica dirección futura. | POS | Ctx | Nueva |
| `P1-PRE-03` | PRE | por/para intercambio | Cambié el libro para dinero. → Cambié el libro por dinero. | Media. | Medio: «para» puede indicar finalidad. | POS | Ctx | Nueva |
| `P1-PRE-04` | PRE | pensar en (no pensar de) | Pienso de ti. → Pienso en ti. | Media. | Bajo. | POS | Expr | Nueva |
| `P1-PRE-05` | PRE | depender de (no depender en) | Depende en el clima. → Depende del clima. | Media. | Bajo. | POS | Expr | Existe |
| `P1-PRE-06` | PRE | consistir en (no consistir de) | Consiste de tres partes. → Consiste en tres partes. | Media. | Bajo. | POS | Expr | Existe |
| `P1-PRE-07` | PRE | soñar con (no soñar en) | Soñé en ti. → Soñé contigo. | Media. | Bajo. | POS | Expr | Ampliar |
| `P1-PRE-08` | PRE | contar con (no contar en) | Cuento en ti. → Cuento contigo. | Media. | Bajo. | POS | Expr | Nueva |

#### Homófonos

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-HOM-01` | HOM | sabia vs sabía | Ella sabia la respuesta. → Ella sabía la respuesta. | Media. El acento cambia el tiempo. | Bajo: contexto verbal. | POS | Expr | Nueva |
| `P1-HOM-02` | HOM | tenia vs tenía | Él tenia razón. → Él tenía razón. | Media. | Bajo: contexto verbal. | POS | Expr | Nueva |
| `P1-HOM-03` | HOM | hacia vs hacía | Él hacia la tarea. → Él hacía la tarea. | Alta. | Medio: «hacia» preposición. | POS | Expr | Nueva |
| `P1-HOM-04` | HOM | ves vs vez | Una ves más. → Una vez más. | Alta. | Bajo: «vez» sustantivo. | POS | Expr | Nueva |
| `P1-HOM-05` | HOM | a vs ha | A llegado tarde. → Ha llegado tarde. | Alta. | Medio: «a» preposición. | POS | Expr | Ampliar |
| `P1-HOM-06` | HOM | ablando vs hablando | Estoy ablando contigo. → Estoy hablando contigo. | Media. | Bajo: «ablandar» es raro. | POS | Expr | Nueva |

#### Puntuación

> **Estado (2026-12):** implementados la jerarquía de comillas anidadas, el
> espaciado de comillas angulares, las rayas de diálogo, los puntos y coma de
> listas complejas y el estilo de comillas según dialecto. La regla de estilo de
> comillas está desactivada por defecto y deja intactas las comillas tipográficas.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-PUN-01` | PUN | coma tras adverbio oracional | Sin embargo llegó tarde. Además no vino. → Sin embargo, llegó tarde. Además, no vino. | Alta. | Medio: adverbios cortos y énfasis. | POS | Weir/Expr | Nueva |
| `P1-PUN-02` | PUN | coma ante pero, sino, aunque | Llegó pero no entró. No es azul sino verde. → Llegó, pero no entró. No es azul, sino verde. | Alta. | Medio: «pero» breve puede ir sin coma. | POS | Weir/Expr | Nueva |
| `P1-PUN-03` | PUN | coma con es decir, por ejemplo, o sea | Es decir no vino. Por ejemplo Juan. → Es decir, no vino. Por ejemplo, Juan. | Alta. | Bajo: marcadores fijos. | — | Weir | Nueva |
| `P1-PUN-04` | PUN | separador de miles | 1,000 personas. → 1.000 personas. | Media en España; variable en América. | Alto: México y otros usan coma; dialecto. | — | Expr/Ctx | Nueva |
| `P1-PUN-05` | PUN | espacio antes de % | 50 % de la población. → 50% de la población. | Media. | Bajo. | — | Expr | Nueva |
| `P1-PUN-06` | PUN | puntos de abreviaturas (Sr., etc., EE. UU., a. C., n.º, Ud.) | Sr Garcia. etc. EE.UU. a.C. nº 5 Ud → Sr. García. etc. EE. UU. a. C. n.º 5 Ud. | Media. | Medio: abreviaturas variables. | — | Expr | Existe |

#### Mayúsculas

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-CAP-01` | CAP | estaciones en minúscula | En Verano hace calor. → En verano hace calor. | Media. | Bajo. | — | Weir | Existe |
| `P1-CAP-02` | CAP | religiones en minúscula | Es Católico. → Es católico. | Media. | Bajo. | POS | Weir | Nueva |
| `P1-CAP-03` | CAP | títulos y cargos en minúscula | El Presidente llegó. → El presidente llegó. | Media. | Medio: mayúscula en títulos oficiales. | POS | Ctx | Existe |
| `P1-CAP-04` | CAP | grados académicos en minúscula | Es Doctor en Filosofía. → Es doctor en filosofía. | Baja. | Medio: uso protocolario. | POS | Ctx | Nueva |

#### Estilo

> **Estado (2026-12):** implementadas las reglas de estilo, anglicismo,
> verbosidad, verbo ligero, acumulación de `-mente` y cadenas largas de
> sustantivos. Las sugerencias de lenguaje inclusivo están disponibles pero
> desactivadas por defecto.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-STY-01` | STY | intensificar adjetivos absolutos (muy óptimo, muy perfecto, muy único) | Muy óptimo. Muy perfecto. Muy único. Muy excelente. → Óptimo. Perfecto. Único. Excelente. | Alta. Redundancia muy común. | Medio: «muy» puede ser enfático en algunos contextos. | POS | Expr | Ampliar |
| `P1-STY-02` | STY | más mejor / muy mejor | Es más mejor. Es muy mejor. → Es mejor. Es mucho mejor. | Alta. | Bajo. | POS | Expr | Ampliar |
| `P1-STY-03` | STY | subir arriba / bajar abajo | Sube arriba. Baja abajo. → Sube. Baja. | Alta. | Bajo. | POS | Expr | Existe |

#### Regional

> **Estado (2026-12):** el voseo y el leísmo dependen del dialecto; el
> laísmo/loísmo se marcan en todas las variantes. La aceptación de vocabulario
> regional todavía necesita ampliar el corpus.

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P1-REG-01` | REG | leísmo con cosa o femenino | Le vi el libro. Le consideran estúpida. → Lo vi. La consideran estúpida. | Media. El leísmo de persona masculina es aceptado; el de cosa/femenino no. | Alto: el leísmo de persona masculino es normativo en amplias zonas. | POS | Ctx | Nueva |
| `P1-REG-02` | REG | laísmo | La dije la verdad. La gusta el café. → Le dije la verdad. Le gusta el café. | Media. Fenómeno castellano; no estándar. | Medio: el uso varía por dialecto. | POS | Ctx | Nueva |
| `P1-REG-03` | REG | loísmo | Lo pegó a Juan. Lo dije a ella. → Le pegó a Juan. Le dije a ella. | Baja/Media. Fenómeno regional. | Medio: el uso varía por dialecto. | POS | Ctx | Nueva |


### 4.3 P2 — Estilo, regional y cola larga

#### Acentuación

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-ACC-01` | ACC | ordinales compuestos con tilde | decimoseptimo, vigesimo, trigesimo primero → decimoséptimo, vigésimo, trigésimo primero | Baja. Registro formal. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |
| `P2-ACC-02` | ACC | adverbios en -mente conservan la tilde del adjetivo | facilmente, rapidamente, ultimamente → fácilmente, rápidamente, últimamente | Media. Error frecuente. | Bajo con léxico. | Morfología/léxico | Expr+léxico | Nueva |
| `P2-ACC-03` | ACC | compuestos con guion conservan la tilde de cada elemento | fisico-quimico, teorico-practico → físico-químico, teórico-práctico | Baja. Registro técnico. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | Nueva |

#### Concordancia

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-AGR-01` | AGR | género y concordancia de sartén, mar y azúcar | La sartén está sucio. El mar está tranquila. El azúcar está refinada. → La sartén está sucia. El mar está tranquilo. El azúcar está refinado. | Media. Hay variación dialectal y de registro. | Alto: las tres palabras admiten ambos géneros en algún registro. | Morfología | Ctx | Nueva |
| `P2-AGR-02` | AGR | género de profesiones y cargos | La médico llegó. La juez llegó. → La médica llegó. La jueza llegó. | Media. Cambio social y variación regional. | Alto: el masculino genérico es correcto; la feminización varía. | Morfología/POS | Ctx | Nueva |
| `P2-AGR-03` | AGR | concordancia en sujetos coordinados | Los niños y las niñas están cansado. El equipo y la afición está contento. → Los niños y las niñas están cansados. El equipo y la afición están contentos. | Media. | Medio: la concordancia de proximidad es posible. | Morfología/POS | Ctx | Nueva |
| `P2-AGR-04` | AGR | pluralia tantum (tijeras, pantalones, gafas) | Las tijera. Los pantalón. Las gafa. → Las tijeras. Los pantalones. Las gafas. | Media. | Bajo. | Morfología | Expr | Nueva |

#### Verbos

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-VER-01` | VER | puede ser que + subjuntivo | Puede ser que es verdad. → Puede ser que sea verdad. | Media. | Medio: «puede ser que» a veces se usa con indicativo en habla. | POS | Ctx | Nueva |
| `P2-VER-02` | VER | gerundio de causa anterior | Llegando tarde, no pudo entrar. → Habiendo llegado tarde, no pudo entrar. | Baja. | Alto: el gerundio causal simple es aceptable. | POS | Ctx | Nueva |
| `P2-VER-03` | VER | participio invariable con haber | Han llegadas las niñas. → Han llegado las niñas. | Baja. | Bajo. | Morfología | Ctx | Nueva |
| `P2-VER-04` | VER | concordancia del participio con ser | Las cartas fueron escrito. → Las cartas fueron escritas. | Baja. | Bajo. | Morfología | Ctx | Nueva |
| `P2-VER-05` | VER | saber vs conocer | Sé a Juan. Conozco la respuesta. → Conozco a Juan. Sé la respuesta. | Media. Confusión clásica de aprendices. | Medio: «saber» + infinitivo y «conocer» + lugar/persona. | POS | Ctx | Nueva |
| `P2-VER-06` | VER | pedir vs preguntar | Le pedí qué hora era. Le pregunté un favor. → Le pregunté qué hora era. Le pedí un favor. | Media. Confusión de régimen y significado. | Medio: «pedir» pide algo; «preguntar» pide información. | POS | Ctx | Nueva |
| `P2-VER-07` | VER | escuchar vs oír | Escucho un ruido. Oigo música. → Oigo un ruido. Escucho música. | Media. Confusión de percepción frente a atención. | Medio: la distinción varía por dialecto y registro. | POS | Ctx | Nueva |
| `P2-VER-08` | VER | como si + imperfecto de subjuntivo | Como si es verdad. Como si tiene dinero. → Como si fuera verdad. Como si tuviera dinero. | Media. Estructura fija con subjuntivo. | Bajo: «como si» exige imperfecto de subjuntivo. | POS | Ctx | Nueva |

#### Preposiciones

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-PRE-01` | PRE | casarse con / enamorarse de | Se casó de ella. Se enamoró con ella. → Se casó con ella. Se enamoró de ella. | Media. | Bajo. | POS | Expr | Ampliar |
| `P2-PRE-02` | PRE | referirse a / aludir a | Se refirió que era tarde. Aludió que había un problema. → Se refirió a que era tarde. Aludió a que había un problema. | Media. | Medio: «referirse» y «aludir» admiten otros regímenes. | POS | Ctx | Nueva |
| `P2-PRE-03` | PRE | a por vs por (regional) | Voy a por el pan. → Voy por el pan. | Media en América; «a por» es normal en España. | Alto: variación dialectal y de registro. | POS | Ctx | Nueva |
| `P2-PRE-04` | PRE | locuciones prepositivas mal formadas (debido de, gracias que, a causa que, a través el) | Debido de la lluvia. Gracias que viniste. A causa que llovió. A través el túnel. → Debido a la lluvia. Gracias a que viniste. A causa de que llovió. A través del túnel. | Media. | Bajo: patrones fijos. | — | Expr | Nueva |

#### Homófonos

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-HOM-01` | HOM | grabar vs gravar | Grabar impuestos. Gravar un vídeo. → Gravar impuestos. Grabar un vídeo. | Baja/Media. | Medio: ambos verbos existen. | POS | Expr | Nueva |
| `P2-HOM-02` | HOM | ojear vs hojear | Ojear un libro. Hojear el campo. → Hojear un libro. Ojear el campo. | Baja. | Medio: ambos verbos existen. | POS | Expr | Nueva |
| `P2-HOM-03` | HOM | cocer vs coser | Coser la carne. Cocer un botón. → Cocer la carne. Coser un botón. | Baja. | Medio: ambos verbos existen. | POS | Expr | Nueva |
| `P2-HOM-04` | HOM | concejo vs consejo | El consejo municipal. El concejo de administración. → El concejo municipal. El consejo de administración. | Baja. | Medio: ambos sustantivos existen. | POS | Expr | Nueva |

#### Puntuación

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-PUN-01` | PUN | coma en aposición | Madrid capital de España es grande. → Madrid, capital de España, es grande. | Media. | Alto: la aposición puede ser restrictiva. | POS | Ctx | Nueva |
| `P2-PUN-02` | PUN | espaciado de la raya de diálogo | — Hola —dijo—. → —Hola —dijo—. | Media. | Medio: estilo editorial variable. | — | Expr | Nueva |
| `P2-PUN-03` | PUN | mayúscula tras dos puntos | Dijo: Hola. → Dijo: hola. | Baja/Media. | Alto: mayúscula obligatoria tras cita o nombre propio. | POS | Ctx | Nueva |
| `P2-PUN-04` | PUN | comillas españolas y emparejadas | «Hola”. “Hola». → «Hola». | Media. | Medio: las comillas inglesas son aceptables en muchos contextos. | — | Expr | Nueva |

#### Mayúsculas

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-CAP-01` | CAP | estado vs Estado | El estado español es grande. → El Estado español es grande. | Baja. | Alto: depende de si se habla de la institución. | POS | Ctx | Nueva |
| `P2-CAP-02` | CAP | gobierno vs Gobierno | El gobierno de España. → El Gobierno de España. | Baja. | Alto: depende del sentido institucional. | POS | Ctx | Nueva |
| `P2-CAP-03` | CAP | iglesia vs Iglesia | La iglesia católica. → La Iglesia católica. | Baja. | Alto: depende del sentido institucional. | POS | Ctx | Nueva |
| `P2-CAP-04` | CAP | tierra vs Tierra | La tierra es un planeta. → La Tierra es un planeta. | Baja. | Alto: depende del sentido astronómico. | POS | Ctx | Nueva |
| `P2-CAP-05` | CAP | internet y web en minúscula | Uso Internet a diario. La Web es amplia. → Uso internet a diario. La web es amplia. | Baja/Media. | Medio: «Internet» mayúscula sigue siendo frecuente. | — | Weir | Nueva |

#### Estilo

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-STY-01` | STY | pero sin embargo | Pero sin embargo, no vino. → Pero no vino. Sin embargo, no vino. | Media. | Bajo. | — | Expr | Nueva |
| `P2-STY-02` | STY | en mi opinión personal | En mi opinión personal, es mejor. → En mi opinión, es mejor. | Media. | Bajo. | — | Expr | Nueva |
| `P2-STY-03` | STY | a nivel de | A nivel de empresa, falta personal. → En la empresa, falta personal. | Alta en prosa administrativa. | Alto: «a nivel de» puede ser legítimo. | POS | Ctx | Nueva |
| `P2-STY-04` | STY | breve resumen | Un breve resumen de lo ocurrido. → Un resumen de lo ocurrido. | Media. | Medio: «breve» puede ser intencional. | — | Expr | Nueva |
| `P2-STY-05` | STY | a día de hoy / hoy en día | A día de hoy, sigue igual. Hoy en día, sigue igual. → Hoy, sigue igual. | Media. | Medio: fórmulas periodísticas. | — | Expr | Nueva |
| `P2-STY-06` | STY | sin duda alguna | Sin duda alguna, es cierto. → Sin duda, es cierto. | Baja. | Bajo. | — | Expr | Nueva |
| `P2-STY-07` | STY | llevar a cabo, hacer uso de, poner de manifiesto, dar a conocer | Llevar a cabo una investigación. Hacer uso de la herramienta. Poner de manifiesto el problema. Dar a conocer la noticia. → Investigar. Usar la herramienta. Mostrar el problema. Anunciar la noticia. | Alta en prosa burocrática. | Medio: el verbo simple no siempre es equivalente. | POS | Ctx | Nueva |

#### Regional

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-REG-01` | REG | coger vs tomar (regional) | Coge el autobús. → Toma el autobús. (si el texto es americano) | Media en América; «coger» es normal en España. | Alto: variación dialectal y tabú. | POS | Ctx | Nueva |
| `P2-REG-02` | REG | ordenador vs computadora | El ordenador es nuevo. → La computadora es nueva. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | Nueva |
| `P2-REG-03` | REG | móvil vs celular | El móvil suena. → El celular suena. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | Nueva |
| `P2-REG-04` | REG | coche vs carro vs auto | El coche es rápido. → El carro es rápido. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | Nueva |
| `P2-REG-05` | REG | conducir vs manejar | Conduzco el coche. → Manejo el carro. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | Nueva |

#### Ortografía

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-ORT-01` | ORT | b/v en formas verbales y palabras frecuentes | Estubo. Andubo. Tube. Bibir. → Estuvo. Anduvo. Tuve. Vivir. | Media. | Bajo: formas exactas. | — | Expr | Nueva |
| `P2-ORT-02` | ORT | m antes de b/p | Tanbién. Tanpoco. Siempe. Honbre. Nonbre. → También. Tampoco. Siempre. Hombre. Nombre. | Media. | Bajo: formas exactas. | — | Expr | Nueva |
| `P2-ORT-03` | ORT | g/j en palabras frecuentes | Jente. Elejir. Cojer. Dirijir. Exijir. Protejer. Recojer. → Gente. Elegir. Coger. Dirigir. Exigir. Proteger. Recoger. | Media. | Bajo: formas exactas. | — | Expr | Nueva |
| `P2-ORT-04` | ORT | h muda y palabras homófonas con h | Estoy ablando. Abría que ir. Vamos haber. La honda del mar. La hola del mar. El huso del teléfono. El hasta de la bandera. → Estoy hablando. Habría que ir. Vamos a ver. La onda del mar. La ola del mar. El uso del teléfono. El asta de la bandera. | Media. | Medio: hay que distinguir homófonos. | — | Expr | Nueva |
| `P2-ORT-05` | ORT | s/z/c en pares homófonos | La caza está en el pueblo. Cocer un botón. La cima del abismo. → La casa está en el pueblo. Coser un botón. La sima del abismo. | Media. | Medio: pares válidos; contexto. | POS | Expr | Nueva |

#### Estilo (anglicismo)

| ID | Cat. | Regla | Incorrecto → correcto | Por qué importa / frecuencia | Riesgo de FP | Necesita | Impl. | Estado |
|---|---|---|---|---|---|---|---|---|
| `P2-ANG-01` | ANG | email → correo electrónico | Enviar un email. → Enviar un correo electrónico. | Alta en textos laborales. | Medio: «email» es un préstamo extendido. | — | Weir | Nueva |
| `P2-ANG-02` | ANG | feedback → comentarios | Recibí feedback. → Recibí comentarios. | Alta. | Medio: registro técnico. | — | Weir | Nueva |
| `P2-ANG-03` | ANG | meeting → reunión | Tengo un meeting. → Tengo una reunión. | Alta. | Medio. | — | Weir | Nueva |
| `P2-ANG-04` | ANG | deadline → fecha límite | El deadline es mañana. → La fecha límite es mañana. | Alta. | Medio. | — | Weir | Nueva |
| `P2-ANG-05` | ANG | workshop → taller | Un workshop de escritura. → Un taller de escritura. | Media. | Bajo/Medio. | — | Weir | Nueva |
| `P2-ANG-06` | ANG | brainstorming → lluvia de ideas | Hacer brainstorming. → Hacer una lluvia de ideas. | Media. | Bajo/Medio. | — | Weir | Nueva |
| `P2-ANG-07` | ANG | link → enlace | Enviar un link. → Enviar un enlace. | Alta. | Medio: «link» es común en tecnología. | — | Weir | Nueva |
| `P2-ANG-08` | ANG | online → en línea | Estar online. → Estar en línea. | Alta. | Medio. | — | Weir | Nueva |
| `P2-ANG-09` | ANG | click → clic | Hacer click. → Hacer clic. | Alta. | Bajo. | — | Weir | Nueva |
| `P2-ANG-10` | ANG | mouse → ratón | El mouse no funciona. → El ratón no funciona. | Media. | Medio: «mouse» es común en tecnología. | — | Weir | Nueva |


---

## 5. Justificación de las 30 principales

Estas son las primeras treinta inversiones, en orden de prioridad. Algunas son
conjuntos porque los pares individuales comparten un mismo modelo de disparador
y un mismo arnés de pruebas.

1. **Acentuación general (P0-ACC-16..19).** Los errores de acento son el
   problema ortográfico del español más visible en todos los registros. Un léxico
   curado puede publicarse rápido; un silabificador lo generaliza después sin
   cambiar la regla que ve el usuario.
2. **Núcleo de la tilde diacrítica (P0-ACC-01..09).** Nueve pares de monosílabos
   concentran una gran parte de los errores de acentuación cotidianos. La
   mayoría tiene contextos locales estables (artículo + sustantivo, preposición +
   pronombre, verbo en segunda persona), así que el riesgo de falsos positivos es
   bajo.
3. **Acentos interrogativos en preguntas indirectas (P0-ACC-10..14).** `No sé que
   hacer` es extremadamente común y muy estigmatizado. El conjunto de disparadores
   (`no sé`, `dudar`, `preguntar`, `decir`, `no importa`) es finito y comprobable.
4. **`por qué` / `porque` / `porqué` / `por que` (P0-ACC-15).** Cuatro formas, una
   de las confusiones más frecuentes del español. Un modelo de contexto pequeño
   rinde en todo tipo de texto.
5. **Dequeísmo (P0-PRE-01).** Fuerte valoración social, y la regla existente de
   20 verbos (120 formas) es una buena base. Se le escapan los casos copulativos y
   de oración sustantiva como `parece de que` y `es posible de que`.
6. **Queísmo (P0-PRE-02..03).** Más frecuente que el dequeísmo y menos
   estigmatizado, así que un corrector que solo trata el dequeísmo parece
   asimétrico. Ampliarlo a verbos pronominales y verbos de régimen.
7. **Concordancia sujeto-verbo (P0-AGR-01, P0-AGR-09).** Gramática central,
   frecuente en escritura rápida y muy visible. Incluir los verbos del tipo
   gustar (`me gusta las manzanas` → `me gustan las manzanas`), que son un error
   de aprendices de alta frecuencia. Necesita un etiquetador POS de español o un
   léxico de formas verbales.
8. **`la gente` y sustantivos colectivos (P0-AGR-02..03).** Muy comunes en
   noticias y prosa cotidiana. Una pequeña lista léxica de colectivos atrapa la
   mayoría de los casos.
9. **Concordancia del `se` impersonal (P0-AGR-04).** `Se vende casas` es un error
   clásico y muy visible en anuncios y carteles. El patrón es local y comprobable.
10. **`han habido` / `habían` / `hubieron` (P0-AGR-05).** El `haber` impersonal es
    un paradigma cerrado. Las reglas existentes cubren `habían` y `hubieron`;
    añadir `han habido` completa el conjunto.
11. **Desajuste pronombre-verbo (P0-AGR-06).** `Yo son`, `tú soy`, `ustedes es`
    son comunes en escritura de aprendices y de niños. Una tabla pequeña de
    pronombre + verbo es barata y precisa.
12. **Verbos irregulares (P0-VER-01..02).** `sabo`, `haiga`, `andé`, `dijé` son
    errores de alta prominencia. Las sustituciones por forma exacta son seguras y
    fáciles.
13. **Participios irregulares (P0-VER-03).** `rompido`, `escribido`, `abrido` son
    comunes en escritura infantil e informal. Una lista cerrada es muy precisa.
14. **Segunda persona `-stes` (P0-VER-04).** `dijistes` es una de las formas no
    estándar más reconocibles. Una regla cerrada de sufijo es segura.
15. **Condicional `si` + condicional (P0-VER-09).** `Si tendría` está estigmatizado
    y es frecuente en el habla informal. El patrón es local y de alto valor.
16. **Subjuntivo tras voluntad/emoción (P1-VER-11).** `Espero que vienes` es un
    error gramatical central. Una lista de verbos disparadores más una
    comprobación de modo es factible cuando exista un etiquetador de español.
17. **Fundamentos de ser/estar (P1-VER-01..02).** Alto impacto para aprendices y
    prosa editada. Empezar por profesiones, nacionalidad, origen, estados
    transitorios y ubicación de personas/cosas, no por pares de adjetivos
    lexicalizados.
18. **Colocaciones con haber/tener (P1-VER-04).** `Soy 20 años` y `Tengo frío`
    son clásicos. Una lista de colocaciones es de bajo riesgo y alta frecuencia.
19. **Fundamentos de por/para (P1-PRE-01).** Finalidad frente a causa/intercambio
    es un problema central para aprendices. Restringir a contextos claros
    (`gracias por`, `trabajo para`, `cambio por`).
20. **`a ver` / `haber` (P0-HOM-01).** Uno de los errores de homófonos más
    comunes del español. `SpanishHaberSi` cubre `haber si/ver`; el trabajo
    restante es la dirección inversa y más marcos.
21. **`ahí` / `hay` / `ay` (P0-HOM-02).** Tres formas de alta frecuencia con
    sintaxis distinta. `SpanishHayAhi` cubre `hay` + verbo locativo; añadir
    `ahí muchos` → `hay muchos` y la interjección `ay`.
22. **`haya` / `halla` / `allá` (P0-HOM-03).** Muy común. Necesita contexto, pero
    las tres formas ocupan posiciones sintácticas diferentes.
23. **`vaya` / `valla` / `baya` (P0-HOM-04).** Confusión común de
    sustantivo/verbo/fruta. Los determinantes y las pistas de subjuntivo separan
    la mayoría de los casos.
24. **Ubicación de eventos con `ser` (P1-VER-03).** `La fiesta está en casa` → `La
    fiesta es en casa` es una regla local de alto valor que complementa la
    ubicación de personas/cosas y es común en prosa de aprendices y traducida.
25. **`tubo` / `tuvo` (P0-HOM-06).** Alta frecuencia. Sustantivo frente a
    pretérito es fácil con pistas locales.
26. **Signos de apertura y cierre (P0-PUN-01, P0-PUN-05).** Ambas direcciones
    están ya implementadas. Ampliarlas a signos mixtos (`¿¡...!?`) y a preguntas
    entrecomilladas.
27. **Coma vocativa (P0-PUN-02).** Muy visible en correo y chat. Una pequeña
    lista de saludos/tratamientos cubre la mayoría de los casos sin un
    reconocedor completo de nombres.
28. **Coma decimal (P0-PUN-04).** Alto valor para el español técnico y
    administrativo. Hacerla consciente del dialecto porque México usa
    habitualmente el punto.
29. **Meses/días y gentilicios (P0-CAP-01..03).** Los meses y días ya están
    implementados; los gentilicios y nacionalidades son la parte totalmente nueva.
30. **`en base a` / `de acuerdo a` / `en relación a` (P0-PRE-06).** Extremadamente
    común en prosa de negocios. Son sugerencias de estilo de bajo riesgo con
    formas preferidas claras.

---

## 6. Hoja de ruta de implementación

### Fase 1 — Cobertura determinista (1–2 semanas)

Objetivo: 45–55 reglas. Son las más seguras y visibles.

- Pares de tilde diacrítica: `él/el`, `tú/tu`, `mí/mi`, `sé/se`, `dé/de`,
  `té/te`, `sí/si`, `más/mas`, `aún/aun`.
- Marcos de homófonos: `a ver/haber`, `ahí/hay/ay`, `haya/halla/allá`,
  `vaya/valla/baya`, `echo/hecho`, `tubo/tuvo`.
- Ampliaciones de puntuación y mayúsculas: signos de apertura, coma vocativa,
  coma de enumeración, coma decimal, meses/días/estaciones, idiomas/gentilicios.
- Paradigmas cerrados: presente/pretérito/participios irregulares, `-stes`,
  `-ieron`, apócope, `han habido`, `has/haz`, `ves/ve`.
- Un primer lote de anglicismos y estilo, solo como sugerencia.

La mayoría son compatibles con Weir o son reglas `Expr` sencillas. No deberían
necesitar trabajo nuevo en el motor.

### Fase 2 — Morfología y concordancia (2–4 semanas)

Objetivo: el bloque de concordancia más el léxico de acentuación.

- Validar y ampliar la nueva morfología nominal en lugar de empezar desde cero.
  `tools/spanish_nominals.tsv` ya aporta 3,371 lemas de sustantivo y 1,359 lemas
  de adjetivo; auditar los conflictos y mantener `spanish_morphology.txt` como la
  anulación curada a mano.
- Añadir una tabla de paradigma verbal del español: infinitivo, persona, número,
  tiempo, modo, participio, gerundio. `VerbData` no tiene actualmente paradigma
  del español.
- Construir el motor de concordancia: sujeto-verbo, determinante-sustantivo,
  sustantivo-adjetivo (incluidos los adjetivos predicativos),
  cuantificador-sustantivo, sustantivos colectivos, `se` impersonal.
- Construir un léxico de acentuación de 2,000–5,000 palabras a partir del
  diccionario más datos de frecuencia. Esto cubre P0-ACC-16..19 sin
  silabificador.
- Añadir un silabificador del español solo después de que el léxico demuestre las
  formas de las reglas.

### Fase 3 — Gramática con mucho contexto (4–6 semanas)

Objetivo: el bloque de contexto P1.

- Sustituir o complementar el etiquetador Brill del inglés con un etiquetador POS
  de español o un etiquetador basado en léxico. Hasta entonces, usar solo listas
  de palabras de clase cerrada y pistas sintácticas locales.
- Publicar dequeísmo/queísmo completos: verbos de cognición/habla, casos
  copulativos, oraciones sustantivas, verbos pronominales, verbos de régimen y
  las familias de conjunciones fijas.
- Publicar ser/estar, haber/tener, por/para, subjuntivo, gerundio y
  leísmo/laísmo/loísmo con disparadores conservadores y alta cobertura de
  pruebas.
- Añadir un campo de confianza o una distinción `LintKind::Style`/`Regionalism`
  para que las reglas con mucho contexto puedan ser sugerencias en lugar de
  diagnósticos duros.

### Fase 4 — Estilo, regional y precisión (continua)

- Anglicismos, redundancia, nominalización, `ser` pasivo, abuso de `el cual`.
- Reglas de consistencia regional, condicionadas por `Dialect::Spain`, `Mexico`,
  `Argentina`; nunca marcar una variante regional como error.
- Ajuste de falsos positivos contra un corpus mayor; añadir muestras limpias por
  dialecto y registro.

---

## 7. Trabajo de datos e infraestructura

### 7.1 Morfología

La base de morfología nominal ya no es el principal bloqueo: en el commit
`6da9bfae` el diccionario tiene 10,243 entradas marcadas de la semilla curada a
mano y 11,342 superficies nominales (6,765 superficies de sustantivo y 4,577
superficies de adjetivo). El trabajo restante es:

1. Auditar los datos derivados de kaikki y el tratamiento conservador de
   conflictos; mantener `spanish_morphology.txt` como la anulación curada a mano.
2. Conservar la atribución CC BY-SA 4.0 y mantener los datos derivados separados
   del código fuente Apache-2.0, como exige `tools/SPANISH_MORPHOLOGY.md`.
3. Añadir una tabla de paradigma verbal del español: infinitivo, persona, número,
   tiempo, modo, participio, gerundio. No inferir la conjugación española desde
   el `VerbData` del inglés.
4. Ampliar el motor de concordancia a adjetivos predicativos, cuantificadores,
   colectivos y `se` impersonal; los metadatos por sí solos no aportan sintaxis.

### 7.2 Etiquetado POS

`Document::parse` llama a `brill_tagger()` en cada oración, y el modelo es de
inglés. Los tokens del español reciben etiquetas del inglés. Esto sirve para un
experimento tosco de fragmentación, pero no para reglas de `ser/estar`,
subjuntivo o concordancia. Opciones:

- Entrenar un etiquetador Brill/UPOS de español y cambiar el modelo detrás de una
  comprobación de idioma.
- Usar un léxico de clase cerrada + reglas de sufijos para las reglas que solo
  necesitan distinciones de pronombre/verbo/artículo.
- Mantener desactivadas las reglas dependientes de POS hasta que el etiquetador
  esté validado en español.

### 7.3 Silabación

Un silabificador del español necesita análisis de ataque-núcleo-coda, tablas de
diptongos/triptongos, reglas de hiato y asignación de acento. Eso es un módulo
aparte. Durante el primer año, un léxico de acentuación curado más una lista de
«errores conocidos» basta para P0. Usar la silabación para generalizar y para
palabras nuevas, no como requisito previo.

### 7.4 Léxicos

Construir archivos de datos pequeños y revisables en lugar de incrustar arrays
largos en Rust:

- `homophones.tsv`: forma incorrecta, forma correcta, contexto izquierdo/derecho,
  ejemplo.
- `anglicisms.tsv`: préstamo, español preferido, registro, dominio.
- `regionalisms.tsv`: forma, dialecto, forma local preferida, marca de error.
- `absolute_adjectives.txt`: `óptimo`, `perfecto`, `único`, `excelente`, etc.
- `collective_nouns.txt`: `equipo`, `grupo`, `gente`, `familia`, `gobierno`,
  `ejército`, `público`, etc.
- `subjunctive_triggers.txt`: voluntad, emoción, evaluación, negación, finalidad,
  temporal futuro, `como si`.
- `dequeismo_triggers.txt` / `queismo_triggers.txt`: verbo, preposición
  requerida, ejemplo, excepciones.
- `preposition_regime.tsv`: verbo, preposición incorrecta, preposición correcta.

### 7.5 Condicionamiento por dialecto

`Dialect` ya distingue `Spain`, `Mexico` y `Argentina`. Usarlo para:

- `coger` frente a `tomar` (tabú en partes de América).
- `ordenador` / `computadora`, `móvil` / `celular`, `coche` / `carro`,
  `conducir` / `manejar`.
- `a por` (normal en España, marcado en América).
- `de acuerdo a` (común en América; `de acuerdo con` preferido en prosa
  cuidada).
- Coma decimal frente a punto, separador de miles.
- `vosotros` / `ustedes`, voseo.

**Política:** una variante regional no es un error gramatical. Si la regla se
activa, debe ser `Regionalism`/`Style` y solo sugerencia, con el dialecto de
destino nombrado en el mensaje.

---

## 8. Política de falsos positivos y evaluación

### 8.1 Reglas estrictas

1. **Nunca marcar una variante aceptada como error.** Esto incluye el leísmo de
   persona masculino, `solo` sin acento, `este/éste` sin acento, `guion` sin
   acento, `a por` en España, `coger` en España, `vosotros`/`ustedes` y el voseo.
2. **Usar el `LintKind` adecuado.** `Agreement`, `Grammar`, `Punctuation`,
   `Spelling` y `Typo` son diagnósticos. Los pleonasmos como `subir arriba`
   pertenecen a `Redundancy`. `Style`, `Regionalism`, `Readability` y la mayoría
   de las reglas `Enhancement` son sugerencias.
3. **Preferir un disparador estrecho a una heurística amplia.** `aun no + verbo`
   es mejor que «todo `aun`»; `depende en` es mejor que «todo verbo + en».
4. **No apilar lints.** Si `¿Porque no vienes?` activa las reglas de signo de
   apertura, acento y `porque`, publicar un solo diagnóstico con la corrección
   combinada o suprimir las de menor prioridad.
5. **Mensajes en español.** El mensaje que ve el usuario debe decir qué escribir
   y por qué, en una frase corta. Mantener la descripción de la regla aparte.
6. **Las sugerencias conservan mayúsculas y acentos.** Usar
   `Suggestion::replace_with_match_case` y probar contextos en mayúscula/inicio.

### 8.2 Pruebas

AGENTS.md exige al menos 15 pruebas por regla nueva: verdaderos positivos,
falsos positivos y verdaderos negativos. Añadir:

- Una oración limpia por regla a `jacinto-core/tests/corpus/`.
- Una oración casi coincidente por regla (la construcción que no debe
  activarse).
- Una muestra de dialecto por regla regional.
- Una muestra en mayúscula/posición inicial por regla sensible a mayúsculas.
- Una prueba de «no doble lint» para reglas solapadas.

El corpus actual es de solo 329 palabras repartidas en cuatro archivos oro (más
un README). Antes de un conjunto de reglas de este tamaño, ampliarlo a al menos
2,000–3,000 palabras con:

- prosa formal (noticias/ensayo),
- chat/correo informal,
- texto técnico/administrativo,
- texto de recetas/viajes/instrucciones,
- muestras de España, México y Argentina.

### 8.3 Evaluación

No hay telemetría en tiempo de ejecución y no debería haberla. Evaluar en
diferido:

- Densidad de lints por cada 1,000 palabras en un corpus reservado.
- Precisión sobre una muestra anotada manualmente de 300–500 oraciones.
- Aceptación de sugerencias en un pequeño estudio de usuarios.
- Presupuesto de regresión: ningún lint nuevo en el corpus limpio salvo que se
  documente.
- Interruptor de desactivación por regla en `default_config.json`; reglas P2
  desactivadas por defecto.

---

## 9. Qué no hacer

- No portar reglas gramaticales ni datos léxicos del inglés.
- No copiar el texto de reglas, los mensajes ni los ejemplos de LanguageTool.
  Los ejemplos de aquí son originales; escribir otros nuevos para cada
  implementación.
- No tratar las variantes regionales, los anglicismos ni las preferencias de
  estilo como errores gramaticales duros.
- No quedarse en la morfología nominal: añadir paradigmas verbales, concordancia
  del predicado y un etiquetador POS de español.
- No confiar en el etiquetador Brill del inglés para el POS del español.
- No añadir un mapa de teclas por defecto en el plugin de Neovim; publicar
  comandos y ejemplos.
- No ampliar el alcance a VS Code, navegadores, wasm/npm, escritorio ni otros
  editores.

---

## Apéndice A — Inventario de reglas existentes

Las 32 reglas registradas en el commit `6da9bfae` se listan en §2.1. El recuento
totalmente nuevo del resumen ejecutivo excluye las filas `Existe` y cuenta las
filas `Ampliar` como trabajo.

## Apéndice B — Referencias

- Real Academia Española y Asociación de Academias de la Lengua Española.
  *Diccionario panhispánico de dudas* (DPD), 2.ª ed.: entradas y artículos sobre
  `dequeísmo`, `queísmo`, `leísmo`, `laísmo`, `loísmo`, `haber`, `se`, `solo`,
  `guion`, `a por`, `en base a`, `de acuerdo a`.
- Real Academia Española y Asociación de Academias de la Lengua Española.
  *Ortografía de la lengua española* (2010): tilde diacrítica, interrogativos,
  mayúsculas, números, comillas, rayas.
- FundéuRAE (Fundación del Español Urgente): recomendaciones de estilo sobre
  `en base a`, `de acuerdo a`, `a nivel de`, `el cual`, anglicismos y prosa
  administrativa.
- CORPES XXI / CREA: evidencia de frecuencia y registro para la priorización.
- ASALE, *Diccionario de americanismos*: variantes regionales.
- Código fuente de Jacinto: `jacinto-core/src/linting/spanish/`,
  `jacinto-core/src/linting/lint_group/mod.rs`,
  `jacinto-core/src/weir/`, `jacinto-core/src/dict_word_metadata.rs`,
  `tools/build_spanish_dictionary.py`, `tools/spanish_morphology.txt`,
  `jacinto-core/tests/corpus.rs`.

*Todos los ejemplos en español y las descripciones de reglas de este informe son
originales y se escribieron para este catálogo; no se reprodujo texto de reglas
propietario.*
