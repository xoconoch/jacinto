# Etiquetado POS y segmentación de sintagmas nominales del español para Jacinto

Informe de investigación, 2026-12-04. No se modificó ningún archivo del
repositorio. Todos los experimentos se ejecutaron fuera del repositorio, en
`/tmp/opencode/research/pos/`.

> **Estado de implementación (2026-12):** la recomendación se adoptó. `esMorph`
> 0.7.0 está integrado en `jacinto-core/src/pos.rs` a través de
> `MorphInfo`, que expone POS, género, número, persona, modo, tiempo y forma no
> finita. El etiquetador Brill de inglés ya no se usa para etiquetar español en
> tiempo de ejecución.

## Resumen

1. **El pipeline actual está metiendo modelos de inglés en un producto en
   español.** `jacinto-brill` incorpora un etiquetador/chunker Brill inglés y un
   chunker Burn BiLSTM inglés. Sobre AnCora en español, el etiquetador
   incorporado obtiene un **17,4% de precisión UPOS** y devuelve `None` para el
   48,8% de los tokens. Cualquier regla que empiece a usar `pos_tag` hoy quedaría
   contaminada. Esto debe corregirse antes de exponer el trabajo POS a las
   reglas.

2. **Reentrenar Brill sobre UD Spanish-AnCora es factible, pero no basta con las
   plantillas actuales.** El formato del modelo y las plantillas de rasgos son
   neutrales respecto al idioma; los bloqueos son la preparación de datos
   (tokens multipalabra), unos pocos errores de Unicode/índices y plantillas de
   rasgos débiles. Un reentrenamiento de 40 épocas sobre la partición de train
   completa de AnCora obtiene **91,1% UPOS en dev (91,1% en test)**, solo +1,1
   puntos sobre la línea base de la etiqueta más frecuente y muy por debajo del
   95%+ que suele esperarse de un etiquetador Brill. El modelo ocupa 0,9 MB de
   JSON y no necesita ninguna dependencia de runtime nueva, pero su techo está
   limitado por el `None` para palabras fuera de vocabulario (los parches de
   Brill no pueden crear una etiqueta donde la base no tiene ninguna) y por la
   falta de rasgos de sufijo.

3. **Ya existe un etiquetador nativo para español y es mucho mejor.** `esMorph`
   (Rust puro, código MIT, diccionario CC BY-SA 4.0, 4 MB) obtiene **98,0% UPOS
   en AnCora** y, a diferencia de Brill, devuelve rasgos de género, número,
   persona, tiempo, modo y forma verbal. Se ejecuta a ~189k tokens/s en contexto
   y añade ~12,5 MB de memoria residente. Es joven (0.7.0, publicado por primera
   vez en 2026-11), pero encaja mejor con la necesidad real de Jacinto: la
   concordancia y las construcciones verbales necesitan morfología, no solo una
   etiqueta UPOS.

4. **No integres Stanza, FreeLing ni spaCy en runtime.** Son descargas de modelos
   de entre 20 MB y 642 MB, además de runtimes de Python/C++; los modelos de
   español de spaCy son GPL-3.0 y FreeLing es AGPL-3.0, lo que plantea conflictos
   de licencia con la distribución Apache-2.0 de Jacinto. UDPipe es más pequeño,
   pero sus modelos son de uso no comercial y con licencia de treebank. Estas
   herramientas solo merecen la pena en tiempo de compilación para generar un
   léxico.

5. **La segmentación de sintagmas nominales no necesita un modelo neuronal ni un
   chunker Brill reentrenado.** El chunker Brill se estanca en 85,3% de precisión
   por token / 53,3% de F1 de span exacto. Una heurística determinista de "racha
   nominal UPOS que contiene una cabeza sustantivo/pronombre" alcanza 81,7% de
   precisión por token y **73,8% de F1 de span exacto** con etiquetas gold, y
   **71,9%** de extremo a extremo con etiquetas de esMorph, sin ningún modelo.
   Usa la heurística para v0.1; replantea un chunker aprendido solo si las reglas
   necesitan límites más finos de SP/coordinación.

**Recomendación.** El reentrenamiento de Brill no alcanzó el umbral del 93,5%
(91,1% en dev), así que no lo conviertas en el etiquetador principal. Para v0.1,
integra **esMorph** tras un trait `PosTagger`, conserva el modelo Brill como
alternativa controlada por feature flag, sustituye el chunker Burn por el chunker
POS determinista y usa las etiquetas/rasgos en un puñado de reglas de alta
precisión. La única razón para publicar primero el reentrenamiento de Brill es
una restricción estricta de "ninguna dependencia nueva"; en ese caso acepta ~91%
UPOS, añade un adivinador de sufijos para OOV y rasgos de sufijo antes de esperar
que mejore, y limita las reglas de v0.1 a homófonos de clase cerrada y a la
concordancia determinante/adjetivo. Después de v0.1, amplía los rasgos de esMorph
a la concordancia sujeto-verbo, ser/estar, *se* pasivo/impersonal, perífrasis y
concordancia del participio.

---

## 1. Qué existe hoy

### 1.1 Modelo de datos

`jacinto-core/src/dict_word_metadata.rs` ya tiene los enganches correctos:

```rust
pub struct DictWordMetadata {
    // ... noun/pronoun/verb/adjective/... data ...
    pub gender: Option<Gender>,                 // Spanish addition
    pub grammatical_number: Option<GrammaticalNumber>, // Spanish addition
    pub np_member: Option<bool>,                // chunker output
    pub pos_tag: Option<UPOS>,                  // tagger output
}
```

`TokenKind::Word(Option<DictWordMetadata>)` guarda esto por cada token de
palabra, y `DictWordMetadata::infer_pos_tag()` deriva un UPOS a partir de
metadatos de diccionario no ambiguos (p. ej. `noun: Some` + `is_proper: None` →
`NOUN`).

`jacinto-core/src/patterns/upos_set.rs` ya expone un patrón `UPOSSet` que
coincide con `metadata.pos_tag`. Ninguna regla del español lo usa todavía.

### 1.2 Flujo en runtime

`Document::parse()` en `jacinto-core/src/document.rs` (líneas ~175-212) hace, para
cada oración:

1. Construir `token_strings` a partir de cada token que no sea espacio en blanco.
2. `brill_tagger().tag_sentence(&token_strings)` → `Vec<Option<UPOS>>`.
3. `burn_chunker().chunk_sentence(&token_strings, &token_tags)` → `Vec<bool>`.
4. Para cada `TokenKind::Word`, buscar metadatos del diccionario y asignar:
   ```rust
   inner.pos_tag = token_tags[ti].or_else(|| inner.infer_pos_tag());
   inner.np_member = Some(np_flags[ti]);
   ```

Dos consecuencias importantes:

- **Solo las palabras presentes en el diccionario reciben metadatos.** Si la
  búsqueda devuelve `None`, `*meta = found_meta` descarta la etiqueta. Los
  nombres/verbos OOV nunca reciben `pos_tag`.
- **La etiqueta estadística gana sobre el diccionario.** `token_tags[ti].or_else(...)`
  significa que un etiquetador (actualmente inglés) anula `infer_pos_tag()` incluso
  cuando el diccionario no es ambiguo. Esto es exactamente lo contrario de lo
  correcto para las palabras conocidas.

`np_member` actualmente solo lo consume `Document::iter_nominal_phrases`
(y el comando `nominal-phrases` de la CLI) y el patrón obsoleto `NominalPhrase`;
ninguna regla gramatical del español lo usa todavía. `pos_tag` solo lo usan el
comando `annotate` de la CLI y `UPOSSet`; ninguna regla del español usa `UPOSSet`
todavía. Ambos son enganches por explotar.

### 1.3 Crates de modelos

`jacinto-brill/src/lib.rs` incorpora:

- `trained_tagger_model.json` — etiquetador Brill inglés, 660 KB, 201 parches,
  diccionario de frecuencias de 26.900 palabras.
- `trained_chunker_model.json` — chunker Brill inglés, 53 KB, 200 parches.
- `finished_chunker/model.mpk` + `vocab.json` — chunker Burn BiLSTM inglés,
  806 KB + 628 KB.

`jacinto-cli` tiene subcomandos con `--features training`:

```sh
jacinto-cli train-brill-tagger  <output> <epochs> <datasets...> [--candidate-selection-chance]
jacinto-cli train-brill-chunker <output> <epochs> <datasets...> [--candidate-selection-chance]
jacinto-cli train-burn-chunker  <output> <epochs> <datasets...> --test-file ... --dim ... --dropout ... --lr ...
```

### 1.4 Daño medido del etiquetador inglés

Evaluación sobre UD Spanish-AnCora dev (54k tokens, tokens multipalabra
fusionados para coincidir con el lexer de Jacinto):

| Modelo | Precisión UPOS | Tasa de `None` |
|---|---:|---:|
| Etiquetador Brill inglés incorporado | **17,40%** | 48,80% |
| Línea base de etiqueta más frecuente entrenada en AnCora train | **89,96%** | 4,8% |

El modelo inglés etiqueta el `la` español como `PROPN`, `es` como `None`, `grande`
como `NOUN`, etc. No solo es inútil: es activamente peor que no tener etiquetador.

---

## 2. Opción A — reentrenar el etiquetador/chunker Brill existente

### 2.1 ¿Hasta qué punto el código es agnóstico al idioma?

**Formato del modelo:** totalmente agnóstico al idioma.

```json
{
  "base": { "mapping": { "word": "UPOS", ... } },
  "patches": [
    { "from": "PRON", "to": "SCONJ",
      "criteria": { "Combined": { ... } } }
  ]
}
```

El formato del chunker es el mismo, pero `base.counts` es una tabla de
verosimilitud de SN `UPOS -> isize` y los parches invierten un booleano.

**Plantillas de rasgos** (`jacinto-pos-utils/src/patch_criteria.rs`):

| Criterio | Significado | ¿Específico del idioma? |
|---|---|---|
| `WordIsTaggedWith { relative, is_tagged }` | el token en el desplazamiento tiene UPOS | No |
| `AnyWordIsTaggedWith { max_relative, is_tagged }` | cualquier token de la ventana tiene UPOS | No (pero ver bug) |
| `SandwichTaggedWith { prev, post }` | los vecinos tienen UPOS | No |
| `WordIs { relative, word }` | identidad exacta de palabra | No, pero solo ASCII |
| `NounPhraseAt { is_np, relative }` | solo chunker | No |
| `Combined { a, b }` | conjunción | No |

La generación de candidatos (`brill_tagger/patch.rs`, `brill_chunker/patch.rs`)
también usa solo UPOS e identidad de palabra. Nada en el formato JSON ni en las
plantillas asume inglés. Las partes específicas del idioma son los datos de
entrenamiento, la alineación del tokenizador y un puñado de contracciones
inglesas codificadas a mano (`"n't"`, `"'ll"`, ...).

**Debilidades para el español:**

- Sin rasgos de sufijo/prefijo/mayúsculas. El español es morfológicamente rico;
  `-ción`, `-mente`, `-ado/-ido`, `-ar/-er/-ir` y las terminaciones de
  persona/número son exactamente las señales que necesita un etiquetador Brill.
  La implementación inglesa las omite; el etiquetador Brill original inglés usaba
  rasgos de sufijo.
- `FreqDict` guarda solo la única etiqueta más frecuente por palabra. No puede
  representar "que = PRON o SCONJ" ni "la = DET o PRON", así que el etiquetador
  base colapsa el 10% de los tipos / 50,4% de los tokens a una única conjetura.
  Una base de conjunto de candidatos o HMM sería más fuerte.
- `WordIs` usa `eq_ignore_ascii_case` y `zip` sin comprobar longitud: "casa"
  coincide con "casamiento" y `Él`/`él` no coinciden. Hay que corregirlo antes de
  entrenar español.
- `AnyWordIsTaggedWith` itera `min..max` (exclusivo), así que `max_relative: 1`
  comprueba solo el propio token. Error de off-by-one.
- La fusión de contracciones inglesas está codificada a mano en los bucles de
  entrenamiento tanto del etiquetador como del chunker. Es inofensiva para texto
  español, pero no aborda el problema real del español: los tokens multipalabra
  de UD (`del`, `al`, `dárselo`, `hacerlo`).
- `UPOS::from_conllu` descarta `X`; AnCora usa `X` para un puñado de tokens
  (3 en train) y ningún `PART`. Es despreciable, pero merece un comentario/test.
- Mapeo del tagset: AnCora usa 16 etiquetas UPOS (todas menos `PART`); GSD usa 17
  (incluidos `PART` y `X`). `UPOS` en `jacinto-pos-utils` no tiene `X`, y
  `from_conllu(X)` devuelve `None`. Para las reglas del español esto está bien
  (X/PART son raros/extranjeros), pero si añades `X` después, ten en cuenta que
  el chunker Burn codifica a mano un embedding UPOS de 20 filas y debe
  reentrenarse; el formato de Brill no se ve afectado.

### 2.2 Datos y licencias

| Conjunto de datos | Oraciones | Tokens | UPOS | Licencia | Uso |
|---|---:|---:|---|---|---|
| UD Spanish-AnCora train | 14.287 | 459.539 | manual, convertido | **CC BY 4.0** | entrenamiento |
| UD Spanish-AnCora dev | 1.654 | 54.256 | manual | CC BY 4.0 | ajuste/eval |
| UD Spanish-AnCora test | 1.721 | 54.455 | manual | CC BY 4.0 | eval final |
| UD Spanish-GSD | 16.013 | 423.258 | manual, convertido | **CC BY-SA 4.0** | opcional, share-alike |
| Corpus AnCora raw | — | — | — | originalmente GNU; metadatos UD ahora CC BY 4.0 | comprobar atribución |

Los metadatos UD de AnCora dicen CC BY 4.0; el README de GitHub todavía conserva
la frase antigua de "licencia GNU heredada". Usa los metadatos/changelog de UD (la
v2.9 pasó a CC BY 4.0), conserva la cita de Taulé et al. 2008 y añade una entrada
en `THIRD_PARTY_LICENSES`/`NOTICE`. Si se mezcla GSD, el modelo o léxico combinado
puede heredar CC BY-SA 4.0; para un v0.1 limpio, entrena solo con AnCora.

No se necesita ninguna lista de frecuencias adicional para el etiquetador. Un
corpus sin etiquetar más grande solo ayuda al `FreqDict`; los 34,5k tipos de
AnCora ya cubren el 95,3% de sus propios tokens de test, y el diccionario de 122k
de Jacinto aporta formas extra (pero esas formas todavía necesitan etiquetas de
AnCora, esMorph o un adivinador de sufijos).

### 2.3 La tokenización es el verdadero problema de datos

UD AnCora contiene 12.558 tokens multipalabra (1.095 tipos) en train: `del`, `al`,
`hacerlo`, `dárselo`, `convertirse`, etc. `rs-conllu` los devuelve como entradas
`TokenID::Range` *además de* las palabras sintácticas. El código de entrenamiento
actual no los omite ni los fusiona:

- `BrillTagger::epoch` añade la forma superficial del rango con `upos = None` y
  luego añade `de`/`el` por separado. El contexto de los parches ve un token
  extra; la alineación entre tokens y etiquetas se desplaza.
- `np_extraction::get_children` compara `TokenID::Single(i)` con `i - 1 == of_node`,
  asumiendo que el índice del vector de tokens es igual a ID-1. Los tokens de
  rango y vacíos rompen esa suposición. Como la mayoría de las oraciones de AnCora
  contienen al menos un token de rango, las etiquetas gold de SN usadas para
  entrenar el chunker son con frecuencia incorrectas.

Corrección concreta: una capa de normalización en `conllu_utils` que:

1. Descarte las filas `TokenID::Empty`.
2. Fusione cada `Range(s, e)` en un solo token con la forma superficial del rango
   y el UPOS/rasgos/cabeza de la primera palabra sintáctica.
3. Renumere los tokens simples de forma secuencial y reescriba las cabezas a los
   nuevos IDs.

Esto produce un flujo de tokens que coincide con el lexer de Jacinto (`del` es una
palabra, `hacerlo` es una palabra) y hace correcta la extracción de SN. También es
la entrada correcta para el chunker Burn si alguna vez se reentrena.

### 2.4 Resultados medidos de Brill

Configuración del experimento: AnCora train; base `FreqDict`; parches Brill; 1%
de muestreo de candidatos; rasgo `threaded` para la puntuación de candidatos.
Evaluado tanto sobre tokens sintácticos de UD como sobre tokens fusionados que
coinciden con el lexer de Jacinto. Modelo escrito como JSON.

| Configuración | Dev UPOS | Test UPOS | Notas |
|---|---:|---:|---|
| Solo `FreqDict` (etiqueta más frecuente) | 89,96% | — | 95,3% de cobertura conocida; 50,4% de tokens ambiguos |
| Brill, 1 época (subconjunto de 3k oraciones) | 79,77% | — | infraentrenado / 15% OOV; no representativo |
| **Brill, 40 épocas (train completo, tokenización UD)** | **91,09%** | **91,07%** | 40 parches, base de 34.556 palabras |
| Brill, 40 épocas (tokenización Jacinto fusionada) | 89,92% | 89,91% | `del`/clíticos quedan OOV |
| Modelo inglés incorporado | 17,40% | — | debe eliminarse |

La ganancia de +1,1 puntos con 40 parches es pequeña porque la base ya devuelve
`None` para el 4,8% de los tokens (OOV) y los parches Brill solo pueden cambiar
una etiqueta existente. Incluso con parches perfectos, la arquitectura actual
toca techo cerca del 95%; llegar a él requiere un adivinador de OOV y rasgos de
sufijo.

Fuera de dominio, la brecha se amplía: sobre UD Spanish-PUD (texto estilo
Wikipedia), el mismo modelo Brill obtiene **85,29%** (7,6% de `None`), mientras que
esMorph obtiene **93,63%** en el mismo archivo. Las frecuencias de palabras de
Brill ajustadas a AnCora no se transfieren al vocabulario nuevo; el diccionario y
el adivinador de sufijos de esMorph sí.

La precisión por etiqueta en dev es desigual: ADP 100%, DET 99,5%, CCONJ 99,8%,
AUX 98,3%, ADV 97,0%, NUM 96,4%, VERB 95,0%, NOUN 94,0%, PRON 91,3%, ADJ 88,2%,
SCONJ 83,9%, PROPN 82,5%. Por tanto, las reglas de homófonos de clase cerrada
(`el/él`, `mi/mí`, `se/sé`, `de/dé`) son viables incluso con un 91% global; las
distinciones adjetivo/nombre propio y la concordancia sujeto-verbo no lo son. La
mayor confusión individual es `que` (PRON vs SCONJ), que provoca la mayor parte
del error de SCONJ; no construyas reglas de `queísmo` solo con UPOS.

Coste y tamaño del entrenamiento:

| Métrica | Valor |
|---|---|
| Tokens de entrenamiento | 469.669 (brutos incl. rangos) / 453.040 (limpios) |
| Grupo de candidatos por época al 1% | 47.336 |
| Tiempo por época (20 núcleos, threaded) | 37 s |
| 40 épocas | ~25 min |
| Monohilo | ~2,5 h |
| Tamaño del modelo (FreqDict de 34.556 palabras + 40 parches) | **897 KB JSON** |
| Inferencia | < 1 ms/oración típica |

La precisión en dev del modelo de 40 épocas es **91,09%**, por debajo del umbral
del 93,5%. Esto es una cota inferior: usa el flujo de entrenamiento actual sin
normalizar (con tokens de rango incluidos). Un reentrenamiento
normalizado/fusionado debería recuperar aproximadamente un punto en la evaluación
fusionada, pero no cerrar la brecha de siete puntos con esMorph. No lo publiques
como etiquetador principal para reglas gramaticales sin más trabajo de rasgos.

**Por qué el techo no es más alto con las plantillas actuales:** el 50,4% de los
tokens son tipos ambiguos; la base no tiene conjunto de candidatos; las palabras
OOV (4,8% de dev) nunca pueden recibir etiqueta; y no hay rasgos de sufijo. Añadir
los criterios `WordEndsWith`/`WordStartsWith`, un adivinador de sufijos/mayúsculas
para OOV y una base de 2-3 candidatos es el trabajo mínimo necesario para llegar a
mediados de los 90. Eso son varios días de trabajo y aun así es improbable que
iguale el 98% de esMorph.

### 2.5 Resultados del chunker Brill

Las etiquetas gold de SN se extrajeron con la heurística de dependencias del
repositorio tras fusionar los tokens multipalabra (constituyentes: `det`, `amod`,
`nummod`, `compound`, `fixed`, `flat`, `acl`, `aux:pass`; raíces:
`NOUN/PROPN/PRON`).

| Chunker | Precisión por token | P/R/F1 de tokens de SN | P/R/F1 de span exacto | Modelo |
|---|---:|---:|---:|---:|
| Base `UPOSFreqDict` | 79,51% | 69,76 / 64,39 / 66,97 | 29,92 / 45,45 / 36,09 | 0,4 KB |
| Brill, 15 parches | 84,34% | 74,98 / 77,25 / 76,10 | 46,45 / 62,57 / 53,32 | 5,8 KB |
| Brill, 25 parches | 85,3% (solo token; span no remedido) | — | — | ~10 KB |
| Racha POS determinista, etiquetas gold | 81,69% | 63,85 / 99,68 / 77,84 | 61,94 / 91,11 / **73,75** | solo código |
| Racha POS determinista, etiquetas esMorph | 80,90% | 63,15 / 97,98 / 76,80 | 60,57 / 88,32 / **71,86** | solo código |
| Todos los UPOS nominales, etiquetas gold | 78,79% | 60,38 / 99,69 / 75,21 | 56,40 / 91,11 / 69,67 | solo código |

La regla determinista es simple:

> Una racha contigua maximal de `DET|NUM|ADJ|NOUN|PROPN|PRON` es un SN si
> contiene al menos un `NOUN|PROPN|PRON`; en caso contrario se descarta.

Sobrepredecir la pertenencia a SN (precisión ~64%), pero su recall de span exacto
es del 91% y el F1 de span es del 74%, mucho mejor que el chunker aprendido. Para
el linting, sobrepredecir dentro de un SN candidato es menos peligroso que perder
el SN por completo, siempre que las reglas solo afirmen concordancia cuando el
rasgo de la cabeza es conocido. Si se necesita mayor precisión, añade "las rachas
deben empezar con DET/NUM/ADJ o una cabeza" y detente en
`ADP/VERB/SCONJ/CCONJ/PUNCT`.

De extremo a extremo, el F1 de span de la heurística sigue la calidad del
etiquetador: 54,1% con el etiquetador débil de 1 época, **64,2% con el etiquetador
Brill de 40 épocas**, **71,9% con etiquetas esMorph** y 73,8% con etiquetas gold.
Incluso el número de extremo a extremo de Brill supera el 53,3% del chunker Brill;
esMorph queda a 2 puntos del techo de etiquetas gold y no requiere ningún chunker
entrenado.

**Veredicto:** no reentrenes el chunker Burn para v0.1. Necesitaría las mismas
correcciones de tokenización, probablemente horas de entrenamiento con CPU y
~1,4 MB de modelo/vocab para un resultado que una heurística POS de 30 líneas
supera en F1 de span. Reentrena el chunker Brill solo si se quiere un modelo
aprendido compacto para comparar (ocupa 6-10 KB).

---

## 3. Opción B — integrar un etiquetador de español offline

### 3.1 Comparación

| Opción | Licencia | Huella | UPOS español (AnCora / PUD / COSER) | Runtime | Esfuerzo de integración | Veredicto |
|---|---|---|---|---:|---|---|---|
| **Reentrenamiento Brill (AnCora)** | código Apache-2.0; datos AnCora CC BY 4.0 | modelo 0,9 MB, 0 deps | 91,09 / 85,29 / n/a | Rust, <1 ms/oración | 3-4 días (prep. de datos + correcciones) | Alternativa |
| **esMorph 0.7** | código MIT; diccionario CC BY-SA 4.0 | crate 4 MB, 12,5 MB RAM | **98,01 / 92,94 / 93,33** (GSD 94,80) | Rust puro, 189k tok/s | 2-3 días | **Recomendado v0.1** |
| Stanza | model card Apache-2.0; licencias de datos heredadas | POS 21,9-44,3 MB; pipeline completo 642 MB zip; 578 MB-1,6 GB RAM | 98,96 / 93,26 / 93,64 (GSD 95,40) | Python + PyTorch | 5-10 días (sidecar/IPC) | Solo en tiempo de compilación |
| spaCy `es_core_news_sm` | código MIT; **modelos GPL-3.0** | 12 MB (sm), 40 MB (md), 541 MB (lg); Python | 97,08 / 90,94 / 90,03 | Python | 5-10 días | Rechazar (GPL) |
| FreeLing 4.2 | **AGPL-3.0** | instalación ~1,1 GB; 771 MB datos es+común | ~97% (Carreras 2004); moderno similar | FFI C++/sidecar | 5-10 días | Rechazar (AGPL/tamaño) |
| UDPipe 2 | código MPL-2.0; modelos no comerciales/treebank | modelo 20,2 MB | 99,05 / 97,10 (GSD; texto crudo) | FFI C++ (`udpipe-rs`) | 3-5 días | Posible pero riesgo de licencia/FFI |
| Solo diccionario | datos del repo | léxico ~0,5-1 MB | 90,0 (más frecuente) | Rust, µs | 1-2 días | No basta solo; buen complemento |

Notas:

- **esMorph** es el destacado. Es un analizador morfológico del español, no solo
  un etiquetador: devuelve lema, UPOS y rasgos UD (Gender, Number, Person, Tense,
  Mood, VerbForm, ...), maneja clíticos (`dámelo` → VERB + `da`/`me`/`lo`),
  contracciones (`del` → ADP), palabras desconocidas por sufijo/paradigma y
  ordena los análisis con un pequeño BiLSTM de contexto. Comprobamos
  puntualmente `La casa blanca es grande .`, `Del dicho al hecho hay mucho trecho .`,
  `Dámelo ahora .`, `Él es mi amigo , el mío .` y `No sé si sí .`; todos los
  tokens recibieron el UPOS y los rasgos de género/número esperados. Su
  diccionario se construye a partir de Wiktionary + AnCora + GSD. Es Rust puro
  (deps: `fst`, `memmap2`, `anyseg` opcional), arranca en 3,7 ms y añade 12,5 MB
  de RSS. Sus debilidades son la madurez (0.7.0, primera publicación 2026-11-10,
  1 mantenedor, 74 descargas) y la licencia CC BY-SA 4.0 del diccionario.
- **Stanza** tiene una precisión excelente, pero el runtime es inviable para un
  LSP de editor. Además arrastra un pipeline por defecto de 642 MB; el modelo
  solo-POS ocupa 21,9 MB, pero sigue necesitando Python + PyTorch. Úsalo solo en
  un script de compilación si necesitas anotar una lista grande de palabras.
- **spaCy**: los modelos de español son explícitamente GPL-3.0 en la página del
  modelo (porque se entrenan en AnCora). Distribuirlos con un binario Apache-2.0
  es un riesgo de licencia que requiere una revisión de cumplimiento GPL. Incluso
  el modelo `sm` de 12 MB necesita CPython.
- **FreeLing** es AGPL-3.0 y ~1 GB instalado. La licencia lo hace poco adecuado
  para un editor Apache-2.0 distribuido.
- **UDPipe 2** es técnicamente atractivo (20 MB, 99% UPOS), pero el modelo se
  distribuye "gratis para uso no comercial" / bajo términos específicos de
  treebank, y `udpipe-rs` requiere un toolchain de C++. No merece la pena frente
  a esMorph.
- **nlprule** tiene soporte de español, pero es experimental, usa el
  tagset/desambiguación de LanguageTool (no UD) y sus binarios son LGPL. Es un
  motor de reglas gramaticales, no una solución POS para español.

### 3.2 Qué significa "integración"

Para esMorph:

```rust
// jacinto-core/src/pos/esmorph_tagger.rs (new)
static DICT: LazyLock<esmorph::Dictionary> =
    LazyLock::new(|| esmorph::Dictionary::bundled().expect("esMorph dictionary"));

pub fn tag(sentence: &[String]) -> Vec<Option<PosTag>> {
    let Ok(analyses) = DICT.analyze_sentence(sentence) else {
        return vec![None; sentence.len()];
    };
    analyses.iter().map(|per_token| {
        let first = per_token.first()?;
        let ud = DICT.ud_tag(first.ud)?;
        Some(PosTag {
            upos: ud.pos().parse().ok()?,
            features: UdFeatures::from_esmorph(ud),
            confidence: first.prob as f32,
            source: PosSource::Esmorph,
        })
    }).collect()
}
```

La API devuelve `Vec<Vec<Analysis>>` por oración (varios análisis por token, el
mejor primero); usa el primer análisis y, opcionalmente, un umbral de confianza
(p. ej. 0,8) para las reglas que afirman errores. `Dictionary::open(path)` permite
distribuir el diccionario de 4 MB como archivo sidecar en lugar de incrustarlo, lo
que deja más limpia la frontera de los datos CC BY-SA.

Para Stanza/spaCy/FreeLing/UDPipe en runtime, la integración requeriría un proceso
sidecar (JSON por stdin/stdout), gestión del ciclo de vida del proceso, empaquetado
y latencia de arranque; nada de eso se justifica por la ganancia de precisión
frente a esMorph.

**El uso en tiempo de compilación es distinto.** Un etiquetador de Python/C++ puede
ejecutarse una vez sobre AnCora, una lista de palabras o un corpus español para
producir un léxico `forma -> UPOS/rasgos`, que luego se distribuye como datos. Eso
evita dependencias de runtime y mantiene pequeño el binario. El coste es un
toolchain de compilación (Python/PyTorch o C++), una revisión de licencias de las
salidas del modelo y menor calidad en palabras aisladas (sin contexto). Dado que
AnCora ya aporta 34,5k formas etiquetadas y esMorph aporta un léxico de 4 MB con
rasgos, una pasada de Stanza/UDPipe en tiempo de compilación solo merece la pena si
necesitas cobertura para un vocabulario mucho mayor y aceptas la maquinaria extra.
Los datos AGPL de FreeLing no deberían usarse así.

---

## 4. Opción C — etiquetado basado en diccionario / basado en reglas

### 4.1 Qué aporta ya el diccionario

El diccionario curado tiene ~122k entradas. 10.243 entradas llevan marcas de
morfología (`N` sustantivo, `A` adjetivo, `M/F`, `S/P`). Eso es el 8,3% de las
entradas, pero el **26,5% de los tokens de test de AnCora**; los sustantivos están
marcados en un 78,5%, los adjetivos en un 49,8%. `infer_pos_tag()` ya devuelve
`NOUN`/`ADJ` para esas. Las reglas existentes de concordancia
determinante/adjetivo dependen exactamente de esto.

Cobertura por UPOS en test de AnCora:

| UPOS | Tokens | En el diccionario | Con morfología marcada |
|---|---:|---:|---:|
| NOUN | 9.541 | 95,8% | 78,5% |
| ADP | 8.317 | 100% | 45,4% (normalmente como sustantivo/adjetivo homógrafo) |
| DET | 8.058 | 100% | 0,8% |
| VERB | 4.663 | 88,5% | 4,0% |
| PROPN | 3.971 | 68,2% | 19,7% |
| ADJ | 3.518 | 90,9% | 49,8% |
| PRON | 2.428 | 100% | 0,2% |
| ADV | 1.805 | 98,9% | 2,2% |
| CCONJ | 1.416 | 100% | 0,3% |
| AUX | 1.305 | 100% | 4,4% |
| SCONJ | 1.245 | 100% | 0,0% |

Las palabras de clase cerrada están todas *en* el diccionario pero sin anotar.
Añadir marcas POS para determinantes, pronombres, preposiciones, conjunciones,
adverbios y auxiliares es una tarea de datos pequeña y de alto valor: unos pocos
cientos de tipos cubren ~40% de los tokens. Los verbos están en el diccionario en
un 88,5%, pero solo un 4% anotados; añadir marcas de verbo desde AnCora cubre la
mayoría de los tokens de verbo.

### 4.2 Línea base de etiqueta más frecuente

Entrenar un `FreqDict` sobre AnCora train da **89,96% dev / ~90,0% test** de
precisión UPOS con un 95,3% de cobertura de vocabulario. Ese es el techo honesto
para una búsqueda puramente en diccionario con una etiqueta por forma. El 10%
restante es ambigüedad (el 50,4% de los tokens tienen más de una etiqueta posible)
y OOV.

Si las formas ambiguas se dejan sin etiquetar (varias marcas → `infer_pos_tag`
devuelve `None`), la precisión sube pero cae la cobertura; las reglas se vuelven
conservadoras, lo cual es aceptable para el linting. Espera aproximadamente un
85-90% de etiquetas utilizables sin contexto.

### 4.3 Híbrido: léxico + Brill + chunks deterministas

El mejor diseño ligero no es "solo diccionario" ni "solo Brill":

1. Construye un léxico POS/morfología del español a partir de AnCora (34,5k formas,
   15k con género/número). Guárdalo como un sidecar compacto FST/JSON, no como
   marcas del diccionario.
2. En tiempo de parseo, consulta el léxico. Si la forma tiene un único análisis
   (no ambigua), úsalo directamente; esto cubre la mayoría de los
   sustantivos/adjetivos y todas las palabras de clase cerrada.
3. Si la forma es ambigua u OOV, pregunta al etiquetador Brill. El etiquetador
   solo tiene que resolver el 50% difícil de los tokens, así que sus errores
   importan menos.
4. Ejecuta el chunker POS determinista sobre las etiquetas finales.
5. Alimenta `pos_tag`, `np_member`, género/número/persona/tiempo en los metadatos.

Esto es más código que cualquiera de los dos enfoques por separado
(aproximadamente 3-4 días), pero da la mejor precisión por byte y mantiene el
runtime sin dependencias. También ofrece una costura natural para cambiar a
esMorph más adelante.

### 4.4 Desambiguación basada en reglas para homófonos

Un pequeño conjunto de palabras de clase cerrada provoca la mayoría de los errores
de homófonos. Se pueden resolver sin un etiquetador estadístico, usando POS +
contexto local:

| Par | Señal |
|---|---|
| `el` (DET) vs `él` (PRON) | el acento es léxico; la etiqueta difiere; `él` nunca va seguido de un sustantivo |
| `mi` (DET) vs `mí` (PRON) | `mí` va tras una preposición; `mi` precede a un sustantivo |
| `tu` (DET) vs `tú` (PRON) | `tú` es pronombre sujeto / tras preposición; `tu` precede a un sustantivo |
| `te` (PRON) vs `té` (NOUN) | `té` es un sustantivo (bebida); `te` es un clítico |
| `se` (PRON) vs `sé` (VERB) | `sé` es `saber` en primera persona; `se` precede a un verbo de 3.ª persona o a un clítico |
| `de` (ADP) vs `dé` (VERB) | `dé` es `dar` en subjuntivo; `de` es una preposición |
| `mas` (CCONJ) vs `más` (ADV) | `mas` = "pero"; `más` = "más" |
| `si` (SCONJ) vs `sí` (PRON/ADV) | `sí` es afirmativo/reflexivo; `si` introduce una oración |
| `aun` vs `aún` | `aún` = "todavía" antes de un verbo; `aun` = "incluso" |
| `porque` (SCONJ) vs `por qué` (ADP+PRON) vs `porqué` (NOUN) | secuencia POS y acento |

Estas reglas son baratas, de alta precisión y no necesitan un etiquetador del 98%.
Sí necesitan una distinción fiable entre `DET/PRON/ADP/SCONJ/VERB`, que un
diccionario + unas pocas comprobaciones de contexto pueden aportar.

---

## 5. Cómo llegan las etiquetas a `TokenKind::Word` — diseño de integración

### 5.1 Ruta actual (a corregir)

```
Document::new
  -> parser.parse
  -> Document::parse(dictionary)
       -> brill_tagger().tag_sentence(&token_strings)
       -> burn_chunker().chunk_sentence(...)
       -> for each TokenKind::Word:
            found_meta = dictionary.get_word_metadata(word)
            if Some(meta):
                meta.pos_tag = tag.or_else(meta.infer_pos_tag())
                meta.np_member = Some(np_flag)
            *meta = found_meta
```

### 5.2 Correcciones necesarias

1. **Crear metadatos para palabras OOV cuando exista una etiqueta.**
   ```rust
   let mut found_meta = dictionary.get_word_metadata(word).map(Cow::into_owned)
       .or_else(|| token_tags[ti].map(|_| DictWordMetadata::default()));
   ```
   De lo contrario, los nombres propios y los verbos desconocidos nunca reciben
   `pos_tag`.

2. **Preferir el diccionario cuando no sea ambiguo.**
   ```rust
   inner.pos_tag = inner.infer_pos_tag().or(token_tags[ti]);
   ```
   Una etiqueta estadística debe rellenar huecos, no anular hechos léxicos
   conocidos. Para las entradas ambiguas del diccionario, `infer_pos_tag()`
   devuelve `None`, así que el etiquetador sigue decidiendo.

3. **Guardar rasgos, no solo UPOS.** Añade un `PosFeatures` compacto a
   `DictWordMetadata` (o a una tabla lateral paralela en `Document`):
   ```rust
   pub struct PosFeatures {
       pub person: Option<Person>,
       pub number: Option<GrammaticalNumber>,
       pub tense: Option<Tense>,
       pub mood: Option<Mood>,
       pub verb_form: Option<VerbForm>,
       pub confidence: u8,
   }
   ```
   `gender` y `grammatical_number` ya existen; reutilízalos.

4. **Hacer `np_member` independiente de la búsqueda en el diccionario.**
   Asígnalo desde el chunker POS para cada token de palabra, incluso si los
   metadatos eran `None` (en tal caso, crea metadatos por defecto).

5. **Proteger la indexación.** `token_tags[ti]` / `np_flags[ti]` asumen que todos
   los tokens que no son espacio en blanco están en la entrada del etiquetador.
   `ParagraphBreak`, `Unlintable`, los encabezados, etc. no son espacio en blanco;
   verifica que se filtran o se manejan para que un documento largo no pueda
   provocar un panic. Prefiere un `get(ti)` con un valor de reserva.

6. **Corregir `infer_pos_tag()` para nombres propios.** Añade `PROPN` cuando
   `is_proper_noun()` es verdadero y luego también añade `NOUN` porque `is_noun()`
   es verdadero para cualquier `noun: Some(_)`. Entonces `exactly_one()` falla, así
   que una entrada del diccionario marcada como propio nunca infiere `PROPN`.
   Trata `PROPN` como una especialización de `NOUN` en lugar de un segundo
   candidato. Esto importa en cuanto el léxico empiece a marcar nombres propios.

7. **Exponer un trait de etiquetador estable.** Hoy `jacinto-core` importa
   `jacinto_brill::{Tagger, brill_tagger}` directamente. Introduce:
   ```rust
   pub trait PosTagger: Send + Sync {
       fn tag_sentence(&self, sentence: &[String]) -> Vec<Option<PosTag>>;
   }
   ```
   Entonces Brill y esMorph son intercambiables, y los tests pueden usar un
   etiquetador falso.

8. **Manejar los tokens multipalabra en inferencia.** El lexer de Jacinto produce
   `del`, `al`, `dámelo`, `hacerlo` como palabras únicas. Un modelo Brill entrenado
   con UD los verá como OOV a menos que el corpus de entrenamiento se fusione o se
   aplique un pequeño separador de contracciones/clíticos antes del etiquetado.
   esMorph los maneja de forma nativa.

### 5.3 Cómo consumen las etiquetas las reglas

API existente:

```rust
let meta = token.kind.as_word()?.as_ref()?;
if meta.pos_tag == Some(UPOS::NOUN) { ... }
```

API de patrones:

```rust
SequenceExpr::default()
    .then(UPOSSet::new(&[UPOS::DET]))
    .t_ws()
    .then(UPOSSet::new(&[UPOS::ADJ, UPOS::NOUN]));
```

`UPOSSet` ya existe; añade constructores/constantes de conveniencia (p. ej.
`UPOSSet::nominal()`, `UPOSSet::verb_like()`) y úsalo en `SequenceExpr`. El patrón
`NominalPhrase` está marcado como obsoleto en favor de `np_member`; usa
`document.iter_nominal_phrases()` o un nuevo `PosChunker`.

---

## 6. Reglas que pueden usar etiquetas

### 6.1 Reglas existentes y qué cambia

| Regla | Mecanismo actual | Con POS/SN | Impacto |
|---|---|---|---|
| `SpanishDeterminerAgreement` | artículo + siguiente palabra; requiere metadatos de sustantivo | artículo + `ADJ*` + sustantivo dentro del SN; omitir adverbios | capta `la gran casa`, `el nuevo problema`; menos falsos positivos |
| `SpanishAdjectiveAgreement` | sustantivo+adj adyacentes en un bloque de puntuación | sustantivo + adj en cualquier parte del SN; usar `pos_tag` + género/número | capta `casa muy bonita`; se amplía más allá de las 10k formas marcadas |
| `SpanishElAgua` / excepciones femeninas/masculinas | listas de sustantivos codificadas a mano | `NOUN` + femenino + `a` inicial tónica (necesita información de acento) | generaliza más allá de las listas |
| `SpanishTuAccent` | `tu` + lista de verbos codificada a mano | `tu` DET vs `tú` PRON; cualquier VERB tras `tú` | menos omisiones |
| `SpanishMiAccent` | `mi` + listas de preposiciones/seguidores | `mi` DET vs `mí` PRON | menos omisiones |
| `SpanishTeTilde` | `te` + listas de determinantes/verbos | `te` PRON vs `té` NOUN | menos omisiones |
| `SpanishSeQue` | literal `se que` al inicio de oración | `se` PRON + `que` SCONJ; comprobar persona/número del verbo | evita el falso positivo en el `se` pasivo |
| `SpanishAunNo` | `aun no` + 40 verbos codificados a mano | `aun` ADV + `no` ADV + VERB/AUX | generaliza |
| `SpanishSinoSiNo` | `sino` + verbos codificados a mano | `sino` CCONJ vs `si no` SCONJ+ADV | generaliza |
| `SpanishPorqueQuestion` | patrones literales | `porque` SCONJ vs `por qué` ADP+PRON | menos falsos positivos |
| `SpanishQueismo` / `Dequeismo` | listas de verbos | VERB + `de que`; la transitividad sigue siendo necesaria | incremental |
| `SpanishPronounOrder` | listas de clíticos | PRON + PRON | ya es léxico; las etiquetas ayudan a desambiguar `se` |
| `SpanishHabemos` / `HabianImpersonal` / `Hubieron` | formas literales | AUX/VERB + SN siguiente vs participio | reduce falsos positivos |

### 6.2 Reglas nuevas desbloqueadas

| Regla | Patrón | Etiquetas/rasgos requeridos |
|---|---|---|
| Concordancia sujeto-verbo | SN sujeto + verbo finito | `Person`, `Number` en ambos |
| Selección `ser`/`estar` | cópula + adjetivo | `AUX/VERB`, semántica del adjetivo (léxica) |
| `haber` impersonal | `haber` 3sg + SN (sin participio) | `AUX`, `VERB`, SN |
| `se` pasivo vs impersonal | `se` + verbo 3sg/3pl + SN | `PRON`, `Person`, `Number` |
| Perífrasis | `ir a` + INF, `tener que` + INF, `acabar de` + INF, `estar` + GER | `AUX/VERB`, `ADP/SCONJ`, `VerbForm` |
| Concordancia del participio | `ser/estar` + participio + SN | `Gender`, `Number`, `VerbForm=Part` |
| Orden/estilo sustantivo-adjetivo | adjetivo antes/después del sustantivo | `ADJ`, `NOUN`, `np_member` |
| Distancia determinante + sustantivo | `DET` ... `NOUN` dentro del SN | `DET`, `NOUN`, `np_member` |
| Homófonos | ver §4.4 | `DET/PRON/ADP/SCONJ/VERB/NOUN` |

Empieza por reglas de alta precisión que solo afirmen cuando todos los rasgos son
conocidos: concordancia del determinante a través de adjetivos, concordancia del
adjetivo dentro del SN, `el/él`, `mi/mí`, `tu/tú`, `se/sé`, `de/dé`, `mas/más`,
`si/sí`. Deja la concordancia sujeto-verbo y la concordancia del participio para
cuando los rasgos sean fiables (esMorph o un léxico AnCora revisado).

---

## 7. Tabla comparativa (resumen)

| Enfoque | Precisión (UPOS AnCora) | Modelo/huella | Licencia | Deps de runtime | Esfuerzo | ¿v0.1? |
|---|---:|---|---|---|---:|---|
| Reentrenar Brill (código actual) | **91,1%** AnCora / **85,3%** PUD | 0,9 MB JSON | Apache + datos CC BY 4.0 | ninguna | 3-4 d | Solo alternativa (no pasa el umbral) |
| Brill + rasgos de sufijo + adivinador OOV + léxico | ~94-96% (est.) | 1,5-2 MB | igual | ninguna | 7-10 d | Si hay restricción de no dependencias |
| esMorph | **98,0%** | 4 MB datos, 12,5 MB RAM | MIT + dict CC BY-SA 4.0 | Rust puro | 2-3 d | **Sí — recomendado** |
| Stanza | 98,96% | 21,9-642 MB + PyTorch | model card Apache / datos treebank | Python | 5-10 d | No (solo en compilación) |
| spaCy sm | 97,08% | 12 MB + CPython | modelos GPL-3.0 | Python | 5-10 d | No (GPL) |
| FreeLing | ~97% | ~1,1 GB | AGPL-3.0 | C++ | 5-10 d | No (AGPL/tamaño) |
| UDPipe 2 | 99,05% | 20 MB | MPL + modelo no comercial | FFI C++ | 3-5 d | No (licencia/FFI) |
| Solo diccionario | 90,0% | léxico 0,5-1 MB | repo/AnCora | ninguna | 1-2 d | Solo complemento |
| Chunker Brill | 84,3% token / 53,3% span | 6-10 KB | Apache | ninguna | 1 d | No (la heurística es mejor) |
| Heurística de racha POS | 81,7% token / 73,8% span (gold); 71,9% span con esMorph | solo código | — | ninguna | 0,5 d | **Sí** |

---

## 8. Ruta recomendada

### 8.0 Matriz de decisión

| Si v0.1 debe… | Elige |
|---|---|
| maximizar la precisión y minimizar el código total | **esMorph** (98,0% vs 91,1%, rasgos incluidos, 4 MB) |
| publicar construcciones verbales, ser/estar, *se* pasivo/impersonal, concordancia del participio | **esMorph** (Brill no puede aportar persona/tiempo/modo de forma fiable) |
| evitar una dependencia joven 0.x | reentrenamiento Brill ahora, esMorph tras un feature flag después |
| publicar solo reglas de concordancia + homófonos, con cero dependencias nuevas | reentrenamiento Brill + léxico AnCora + chunker POS |
| mantenerse solo Apache-2.0 a nivel de binario | reentrenamiento Brill (los datos AnCora son CC BY 4.0; conserva la atribución) |

### 8.1 v0.1 recomendado — esMorph + chunker determinista

1. **Elimina los modelos ingleses.** Sustituye el chunker Burn en
   `Document::parse` por la heurística POS (o banderas todas falsas hasta que
   llegue) de inmediato; el chunker inglés produce sinsentidos, y el pipeline
   actual de `Document::parse` cuesta ~0,7 s por cada 2.600 palabras de extremo a
   extremo.
2. **Añade esMorph tras un trait.** Fija `esmorph = "=0.7.0"`. Carga
   `Dictionary::bundled()` (o un sidecar vía `Dictionary::open`) una vez en un
   `LazyLock`; llama a `analyze_sentence` por oración; toma el primer análisis;
   mapea `ud_tag(...).pos()` a `UPOS` y copia Gender/Number/Person/Tense/Mood/
   VerbForm a los metadatos. Mantén un umbral de confianza para las reglas que
   afirman errores.
3. **Sustituye el chunker por la heurística determinista de racha POS**
   (`PosChunker`), que supera al chunker Brill en F1 de span exacto y no cuesta
   nada.
4. **Corrige `Document::parse`** para que las palabras OOV reciban
   metadatos/etiquetas, los hechos del diccionario ganen a las etiquetas
   estadísticas cuando no haya ambigüedad, y `np_member` se asigne a todos los
   tokens de palabra.
5. **Publica 4-6 reglas de alta precisión** en la primera pasada: concordancia del
   determinante a través de adjetivos, concordancia del adjetivo dentro del SN,
   `el/él`, `mi/mí`, `tu/tú`, `se/sé`. Cada regla afirma solo cuando el rasgo de
   la cabeza es conocido y la confianza es alta.
6. **Conserva Brill como alternativa controlada por feature flag.** No borres el
   crate todavía; si esMorph causa problemas, cambia la implementación de
   `PosTagger`.

Resultado esperado: ~98% UPOS en texto tipo AnCora, ~93% en PUD/COSER fuera de
dominio, morfología completa para la concordancia y una superficie de
mantenimiento mucho menor que un pipeline Brill ajustado a mano.

### 8.2 v0.1 alternativo — reentrenamiento Brill, aceptar ~91%

Elige esto solo si una dependencia nueva es inaceptable. Entonces:

1. Reentrena Brill sobre AnCora con las correcciones de tokenización/Unicode de
   abajo; 40 épocas dan 91,1% en dev. Entrena 100-200 épocas y añade rasgos de
   sufijo + un adivinador de OOV si necesitas mediados de los 90; presupuesta 7-10
   días.
2. Añade un léxico de morfología derivado de AnCora para género/número (15k
   formas) y POS de clase cerrada. Estos son los datos que las reglas de
   concordancia realmente necesitan.
3. Sustituye el chunker por `PosChunker`.
4. Corrige `Document::parse` como se indica arriba.
5. Publica solo reglas de alta precisión: concordancia determinante/adjetivo con
   morfología conocida, y homófonos de clase cerrada (`el/él`, `mi/mí`, `tu/tú`,
   `se/sé`, `de/dé`, `mas/más`, `si/sí`). No intentes la concordancia sujeto-verbo
   ni la concordancia del participio con un 91% UPOS.
6. Condiciona el lanzamiento a un corpus revisado a mano: ningún falso positivo
   nuevo en `jacinto-core/tests/corpus/`.

### 8.3 Después de v0.1

1. Amplía el trait `PosTagger` y `PosTag { upos, features, confidence, source }`
   introducidos en v0.1.
2. Usa esMorph (o un léxico de rasgos AnCora revisado) para género, número,
   persona, tiempo, modo y forma verbal.
3. Añade concordancia sujeto-verbo, ser/estar, `se` impersonal/pasivo, perífrasis
   y concordancia del participio, cada una con umbrales de confianza y 15+ tests.
4. Considera un chunker de SN aprendido solo si las reglas necesitan límites de
   SP/coordinación que la heurística POS no puede expresar. Entrénalo con SN de
   AnCora extraídos correctamente, no con la extracción defectuosa actual.
5. Añade un arnés de evaluación (`jacinto-cli eval-pos`, `eval-chunker`) a CI para
   que las actualizaciones de modelos se midan, no se adivinen.

---

## 9. Pasos concretos de integración y cambios de archivos

### 9.1 Datos y entrenamiento (ruta Brill)

| Archivo | Cambio |
|---|---|
| `tools/fetch_ancora.py` (nuevo) | Descargar UD Spanish-AnCora train/dev/test; verificar CC BY 4.0; cachear bajo `.cache/ancora/`; no commitear nunca el conllu. |
| `tools/prepare_ancora.py` (nuevo) | Fusionar los tokens multipalabra `TokenID::Range`, descartar nodos vacíos, renumerar IDs, reescribir cabezas; emitir `ancora_train_merged.conllu`, `ancora_dev_merged.conllu`, `ancora_test_merged.conllu`. |
| `tools/build_spanish_pos.py` (nuevo) | Ejecutar `jacinto-cli train-brill-tagger` / `train-brill-chunker`; evaluar en dev/test; escribir `jacinto-brill/trained_tagger_model.es.json` y `trained_chunker_model.es.json`; emitir `tools/spanish_pos_lexicon.tsv`. |
| `tools/spanish_pos_lexicon.tsv` (nuevo, generado) | `form<TAB>UPOS<TAB>Gender<TAB>Number<TAB>Person<TAB>Tense<TAB>Mood<TAB>VerbForm<TAB>count` desde AnCora train. Conserva la cabecera de licencia/cita en el archivo. |
| `tools/spanish_morphology.txt` | Opcional: añadir entradas de alta confianza del léxico para sustantivos/adjetivos; conserva el archivo curado existente como capa editorial. |
| `justfile` | Añadir recetas `pos-es` (fetch + prepare + train + eval) y `pos-eval`. |
| `.gitignore` | Ignorar `.cache/ancora/` y los conllu generados. |

### 9.2 `jacinto-pos-utils`

| Archivo | Cambio |
|---|---|
| `src/conllu_utils.rs` | Añadir `iter_sentences_normalized` / `NormalizedSentence` que fusione rangos, descarte nodos vacíos y proporcione un mapeo `id -> index`. Conserva el iterador antiguo por compatibilidad. |
| `src/chunker/np_extraction.rs` | Usar el mapa de IDs en lugar de `i - 1 == of_node`; tomar un conjunto de constituyentes configurable; conjunto español por defecto `det/amod/nummod/compound/fixed/flat` (revisar `acl`/`aux:pass`). |
| `src/patch_criteria.rs` | `WordIs` con conciencia de Unicode e igualdad de longitud; corregir la inclusividad de `AnyWordIsTaggedWith`; añadir los criterios `WordEndsWith`, `WordStartsWith`, `IsCapitalized`. |
| `src/tagger/brill_tagger/mod.rs` | Eliminar la lista de contracciones inglesas; usar el iterador normalizado; mantener parches/formato sin cambios. |
| `src/chunker/brill_chunker/mod.rs` | Lo mismo; opcionalmente añadir una partición `train_with_eval`. |
| `src/chunker/pos_chunker.rs` (nuevo) | `PosChunker` que implementa `Chunker`: racha nominal-UPOS maximal que contiene una cabeza; configurable. |
| `src/lib.rs` | Exportar `PosChunker`, los helpers de `PatchCriteria` si hace falta. |
| `Cargo.toml` | Ninguna dependencia nueva salvo que se añadan rasgos de sufijo (no se requiere ninguna). |

### 9.3 `jacinto-brill`

| Archivo | Cambio |
|---|---|
| `src/lib.rs` | `include_str!` del JSON del etiquetador/chunker español; eliminar o poner tras feature flag los includes de Burn; mantener los nombres `brill_tagger()`/`brill_chunker()`. |
| `trained_tagger_model.json` | Sustituir por el modelo español (o añadir `.es.json` y actualizar el include). |
| `trained_chunker_model.json` | Sustituir por el chunker Brill español si se conserva; en caso contrario, borrar y usar `PosChunker`. |
| `finished_chunker/` | Borrar el modelo/vocab Burn inglés (o moverlo tras un feature `english` hasta que se elimine el código). |
| `Cargo.toml` | Eliminar las dependencias relacionadas con `burn` de `jacinto-pos-utils` si se elimina el chunker Burn; esto es una gran ganancia en tiempo de compilación. |

### 9.4 `jacinto-core`

| Archivo | Cambio |
|---|---|
| `src/pos/mod.rs` (nuevo) | Trait `PosTagger`, `PosTag { upos, features, confidence, source }`, `UdFeatures` (person/number/tense/mood/verb_form) y un adaptador `tag_sentence` que devuelve `Vec<Option<PosTag>>`. |
| `src/pos/esmorph_tagger.rs` (nuevo) | `LazyLock<esmorph::Dictionary>`, `analyze_sentence`, `ud_tag`, string→`UPOS`, mapeo de rasgos, umbral de confianza. |
| `src/document.rs` | Sustituir `burn_chunker()` por `PosChunker` o `brill_chunker()`; crear metadatos para palabras OOV; precedencia `infer_pos_tag().or(tag)`; proteger la indexación; asignar `np_member` a todas las palabras. |
| `src/dict_word_metadata.rs` | Añadir `PosFeatures` (person/number/tense/mood/verb_form/confidence) o un campo compacto `pos_features`; añadir helpers `from_upos`/`merge`; conservar `gender`/`grammatical_number`. |
| `src/patterns/upos_set.rs` | Añadir constantes/constructores (`nominal()`, `verb_like()`, `function_word()`); quizá `UPOSSet::from_slice`. |
| `src/patterns/nominal_phrase.rs` | Marcar como obsoleto/eliminar en favor de `np_member` + `PosChunker`; actualizar los docs. |
| `src/linting/spanish/determiner_agreement.rs` | Usar chunks de SN y `pos_tag` para encontrar el sustantivo cabeza a través de los adjetivos. |
| `src/linting/spanish/adjective_agreement.rs` | Usar chunks de SN y POS de cabeza/adjetivo; admitir adjetivo no adyacente. |
| `src/linting/spanish/*.rs` | Añadir reglas de homófonos (`el_el.rs`, `mi_mi.rs`, `tu_tu.rs`, `se_se.rs`, `de_de.rs`, `mas_mas.rs`, `si_si.rs`) o ampliar las existentes. |
| `src/linting/spanish/mod.rs` | Registrar los módulos nuevos y los re-exports. |
| `src/linting/lint_group/mod.rs` | Añadir reglas a `new_curated` y a la lista de habilitadas del español. |
| `default_config.json` | Añadir entradas/descripciones para las reglas nuevas. |
| `Cargo.toml` | Si se usa esMorph: añadir `esmorph = { version = "=0.7.0" }` (diccionario incrustado) y un feature `pos-esmorph`; en caso contrario, sin cambios. |

### 9.5 `jacinto-cli`

| Archivo | Cambio |
|---|---|
| `src/main.rs` | Añadir subcomandos `EvalPos` / `EvalChunker` (solo dev) que carguen un modelo y una partición conllu/TSV e impriman precisión/P/R/F1. Útil para CI y actualizaciones de modelos. |
| `src/annotate.rs` | Imprimir UPOS + rasgos + confianza, para que `annotate --annotation-type upos` sea una herramienta de depuración real. |

### 9.6 Documentación, licencias, tests

| Archivo | Cambio |
|---|---|
| `ARCHITECTURE.md` | Documentar el pipeline POS, la procedencia de los modelos y la costura Brill→esMorph. |
| `README.md` | Mencionar el modelo POS del español y la atribución CC BY 4.0. |
| `THIRD_PARTY_LICENSES.md` / `NOTICE` (nuevo) | AnCora CC BY 4.0 + cita de Taulé et al. 2008; esMorph CC BY-SA 4.0 si se usa; GSD CC BY-SA si se usa. |
| `jacinto-core/tests/corpus/*.md` | Añadir prosa limpia con concordancia, homófonos, perífrasis; mantener `MAX_LINTS = 0`. |
| `jacinto-core/src/linting/spanish/<rule>.rs` | 15+ tests por regla: verdaderos positivos, falsos positivos, verdaderos negativos. |
| `editors/nvim/tests/smoke.lua` | Actualizar si cambia el comportamiento del LSP o los diagnósticos. |

### 9.7 Orden de trabajo sugerido

1. **Detener la hemorragia (0,5 d):** eliminar el chunker Burn inglés de
   `Document::parse` y hacer que `pos_tag` no anule los hechos del diccionario.
   Añadir un test de regresión de que `casa` → `NOUN` y `La` no es `PROPN`.
2. **Adaptador esMorph (1 d):** fijar 0.7.0, cargar el diccionario, mapear los
   primeros análisis + rasgos a `PosTag`, cablearlo a través de un trait
   `PosTagger`, mantener Brill tras un feature flag.
3. **PosChunker (0,5 d):** implementar + tests + sustituir `burn_chunker`.
4. **Reglas (1-2 d):** actualizaciones de concordancia determinante/adjetivo; 4-6
   reglas de homófonos; puerta de corpus limpio; 15+ tests por regla.
5. **Solo si se rechaza la dependencia:** hacer la ruta Brill en su lugar — prep.
   de datos (1 d), entrenar/evaluar (0,5 d), léxico (1 d), mejoras de
   sufijo/OOV (3-5 d), luego las mismas reglas.
6. **Evaluación en CI (0,5 d):** añadir los comandos `eval-pos`/`eval-chunker` y un
   pequeño fixture para que los futuros cambios de modelo se midan.

---

## 10. Riesgos y preguntas abiertas

1. **Tokenización de la evaluación.** Nuestros números de 98,2% esMorph / Brill
   usan la tokenización gold de UD fusionada a palabras tipo Jacinto. El lexer de
   Jacinto difiere en puntuación, números, URLs y algunos clíticos. Una evaluación
   justa de extremo a extremo debería tokenizar el texto crudo de AnCora con el
   parser de Jacinto y proyectar las etiquetas gold sobre esos tokens. Espera unos
   pocos puntos menos.
2. **Ambigüedad de licencia de AnCora.** Los metadatos UD dicen CC BY 4.0; el
   README de GitHub todavía menciona la licencia GNU heredada. Conserva la
   atribución y una nota de licencia; si distribuyes un modelo entrenado con
   AnCora, documenta la fuente y la cita. GSD es CC BY-SA 4.0; evita mezclarlo
   salvo que el share-alike sea aceptable.
3. **Madurez de esMorph.** 0.7.0, publicado por primera vez el 2026-11-10, un
   mantenedor. Fija la versión exacta, envuélvelo y mantén una alternativa. Su
   diccionario es CC BY-SA 4.0; distribúyelo como archivo separado e incluye la
   licencia.
4. **Sesgo de género/género textual.** AnCora es prensa; las precisiones en
   PUD/COSER bajan a ~93%. La prosa de usuario (chat, correo, ficción) puede ser
   más difícil. Las reglas deben ser conservadoras y estar condicionadas por la
   confianza.
5. **Cobertura de rasgos en AnCora.** Solo el 36,5% de los tokens tienen
   Gender+Number (sustantivos/adjetivos/determinantes/pronombres). Un léxico de
   AnCora cubre el 71% de los tokens nominales; el resto necesita reglas de sufijo
   o esMorph.
6. **Definición de extracción de SN.** Incluir `acl` y `aux:pass` en los
   constituyentes del SN puede sobreextender las oraciones de relativo/pasivas.
   Revisa el conjunto para el español antes de entrenar un chunker o de usar
   `np_member` para la concordancia.
7. **Rendimiento.** El `Document::parse` actual tarda ~0,7 s para 2.600 palabras
   con el chunker Burn (parser + etiquetador + chunker). Sustituirlo por un
   chunker POS debería llevarlo a decenas de milisegundos; mídelo en cada cambio,
   ya que el LSP reparsea en cada edición.
8. **Manejo de la ambigüedad.** Una única `pos_tag` por token oculta la
   incertidumbre. Para las reglas que afirman errores, guarda la confianza y exige
   un umbral alto (especialmente para `que`, `se`, `la`, `como`).

---

## Apéndice A — Detalles de medición

- Datos: UD Spanish-AnCora v2.18 (2026-05-15), conllu de train/dev/test de
  `UniversalDependencies/UD_Spanish-AnCora`.
- Recuentos: 14.287 / 1.654 / 1.721 oraciones; 459.539 / 54.256 / 54.455 tokens
  sintácticos; 34.556 tipos en train.
- Base Brill: `FreqDictBuilder` sobre train, etiqueta más frecuente por forma en
  minúsculas.
- Entrenamiento Brill: `jacinto-cli` y un crate temporal `train_brill` con los
  rasgos `training,threaded` de `jacinto-pos-utils`; 1% de muestreo de candidatos;
  37 s/época en 20 núcleos; 40 épocas, 47.336 parches candidatos inspeccionados por
  época, modelo final de 897 KB.
- Evaluación: conllu de dev/test convertido a TSV `word|gold`, tokens multipalabra
  fusionados al UPOS de la primera palabra sintáctica para la pasada tipo Jacinto,
  y palabras sintácticas sin fusionar para la pasada con tokenización UD;
  `BrillTagger::tag_sentence`; `None` contado como incorrecto. Brill: 91,09% dev /
  91,07% test UD; 89,92% dev fusionado; 85,29% en UD Spanish-PUD. Solo base:
  89,96% dev UD / 88,77% dev fusionado. esMorph: 93,63% en PUD.
- esMorph: 0.7.0, `Dictionary::bundled()`, `analyze_sentence`, primer análisis,
  `ud_tag(...).pos()`; mismo TSV de test fusionado; 52.454 tokens, 98,20% (2,66 s
  bajo carga; 0,38 s en reposo).
- Chunker: pertenencia gold a SN desde `np_extraction` tras fusionar los tokens
  multipalabra; chunker Brill entrenado con 453.040 tokens limpios; 15 parches;
  eval sobre 53.476 tokens de dev.
- Heurística: racha contigua maximal `DET|NUM|ADJ|NOUN|PROPN|PRON` que contiene
  `NOUN|PROPN|PRON`. Con etiquetas gold: 81,69% token / 73,75% F1 de span exacto;
  con las etiquetas Brill de 40 épocas: 78,87% token / 64,20% F1 de span exacto;
  con etiquetas esMorph: 80,90% token / 71,86% F1 de span exacto.

## Apéndice B — Comandos de reproducción

```sh
# 1. Fetch the treebank (CC BY 4.0; keep the LICENSE/README alongside it)
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-train.conllu
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-dev.conllu
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-test.conllu

# 2. Build the training CLI
nix develop --command cargo build --release -p jacinto-cli --features training

# 3. Train a Brill tagger (40 epochs is a quick gate; 100-200 for production)
./target/release/jacinto-cli train-brill-tagger \
  --candidate-selection-chance 0.01 \
  /tmp/spanish_tagger.json 40 /tmp/es_ancora-ud-train.conllu

# 4. Train a Brill chunker if you want the comparison model
./target/release/jacinto-cli train-brill-chunker \
  --candidate-selection-chance 0.002 \
  /tmp/spanish_chunker.json 15 /tmp/es_ancora-ud-train.conllu

# 5. The full-train 40-epoch measurement in this report used a temp crate that
#    enables jacinto-pos-utils features "training,threaded" (rayon candidate
#    scoring); the stock CLI is single-threaded and takes ~2.5 h instead of ~25 min.
```

La evaluación usó un pequeño crate temporal (`/tmp/opencode/research/pos/eval_tagger`)
que carga el modelo JSON, lee un TSV `word|gold`, llama a `BrillTagger::tag_sentence`
y cuenta `None` como incorrecto. El repositorio debería incorporar un comando
`jacinto-cli eval-pos` apropiado en lugar de depender de scripts ad hoc.

## Apéndice C — Ubicaciones clave del código

| Tema | Ubicación |
|---|---|
| Campos de metadatos POS/chunk | `jacinto-core/src/dict_word_metadata.rs:73-75` |
| Parseo/etiquetado/chunk de oración | `jacinto-core/src/document.rs:175-212` |
| Patrón `UPOSSet` | `jacinto-core/src/patterns/upos_set.rs` |
| Iterador de sintagmas nominales | `jacinto-core/src/document.rs:308` |
| Incrustación del modelo Brill | `jacinto-brill/src/lib.rs:9-57` |
| Entrenamiento Brill | `jacinto-pos-utils/src/tagger/brill_tagger/mod.rs:262` |
| Plantillas de parches Brill | `jacinto-pos-utils/src/tagger/brill_tagger/patch.rs` |
| Entrenamiento del chunker Brill | `jacinto-pos-utils/src/chunker/brill_chunker/mod.rs:256` |
| Chunker Burn | `jacinto-pos-utils/src/chunker/burn_chunker.rs` |
| Extracción de SN | `jacinto-pos-utils/src/chunker/np_extraction.rs` |
| Cargador de conllu | `jacinto-pos-utils/src/conllu_utils.rs` |
| Comandos de entrenamiento de la CLI | `jacinto-cli/src/main.rs:139-183, 540-578` |
| Reglas del español | `jacinto-core/src/linting/spanish/` |
| Registro de reglas | `jacinto-core/src/linting/lint_group/mod.rs:278-310` |
