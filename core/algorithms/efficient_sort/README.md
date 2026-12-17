# Efficient Sort — Rust

Implementación de la especificación
[08_Efficient_Sort](../../../../docs/core/algorithms/08_Efficient_Sort.md)
en **Rust**, con un crate de biblioteca de Cargo y pruebas de integración
ejecutadas por `cargo test`.

**ES:** Cuatro ordenamientos escritos a mano —Quick (Hoare, pivote central),
Merge (top-down), Heap (max-heap plano) y un árbol rojo-negro LLRB 2-3 con
contador de duplicados—, el `Node` propio del árbol y la superficie mínima de
paso e inspección (`heap_build`, `sift_down` y los `rb_*`) que la especificación
autoriza cuando la suite vive en una unidad separada. No se invoca `sort` ni
`sort_by` de la biblioteca estándar.

**EN:** Four hand-written sorts —Quick (Hoare, middle pivot), Merge (top-down),
Heap (flat max-heap) and a counted LLRB 2-3 red-black tree—, the tree's own
`Node`, and the minimal step and inspection surface (`heap_build`, `sift_down`
and the `rb_*` helpers) the specification authorises when the suite lives in a
separate unit. No standard-library `sort` or `sort_by` is called.

---

## 📂 Archivos y estructura / Files & Structure

**ES:** El layout es el de Cargo: la biblioteca en `src/` y la suite como
*crate* de pruebas de integración en `tests/`. `lib.rs` solo declara el
submódulo y `efficient_sort.rs` contiene las cuatro operaciones, el nodo y los
inspectores, igual que en `naive_sort`, la base de módulos con solo funciones.

**EN:** The layout is Cargo's: the library under `src/` and the suite as an
integration test crate under `tests/`. `lib.rs` only declares the submodule and
`efficient_sort.rs` holds the four operations, the node and the inspectors, as
in `naive_sort`, the base for function-only modules.

| Archivo / Directorio | Propósito / Purpose |
|---|---|
| `src/lib.rs` | Raíz del crate: `pub mod efficient_sort;`. / Crate root: `pub mod efficient_sort;`. |
| `src/efficient_sort.rs` | Las cuatro operaciones del contrato, `RedBlackNode`/`RedBlackTree`, los ayudantes privados y la superficie de prueba. / The four contract operations, `RedBlackNode`/`RedBlackTree`, the private helpers and the test surface. |
| `tests/efficient_sort_tests.rs` | Suite de integración: 18 tests en tres grupos (orden y propiedad, heap, árbol) y sus ayudantes compartidos. / Integration suite: 18 tests in three groups (sorting and ownership, heap, tree) plus their shared helpers. |
| `Cargo.toml` | Manifiesto: `name`, `version = "0.1.0"`, `edition = "2024"` y `[dependencies]` vacía. / Manifest: `name`, `version = "0.1.0"`, `edition = "2024"` and an empty `[dependencies]`. |
| `Cargo.lock` | Resolución de dependencias; no hay ninguna. / Dependency resolution; there are none. |
| `.gitignore` | Ignora `target/`. / Ignores `target/`. |
| `README.md` | Este documento. / This document. |

```text
efficient_sort/
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
├── src/
│   ├── efficient_sort.rs
│   └── lib.rs
└── tests/
    └── efficient_sort_tests.rs
```

**Desviación de ubicación / Location deviation:** la especificación propone
`src/efficient_sort.ext`, `test/efficient_sort_test.ext` y `test/run_tests.ext`.
Aquí el código es `src/efficient_sort.rs`, la suite es
`tests/efficient_sort_tests.rs` —en plural, como la base `naive_sort`— y **no
hay `run_tests`**: Cargo compila las pruebas de integración desde `tests/` y
`cargo test` descubre y ejecuta el *crate* completo. / The specification
proposes `src/efficient_sort.ext`, `test/efficient_sort_test.ext` and
`test/run_tests.ext`. Here the code is `src/efficient_sort.rs`, the suite is
`tests/efficient_sort_tests.rs` —plural, like the `naive_sort` base— and there
is **no `run_tests`**: Cargo builds integration tests from `tests/` and
`cargo test` discovers and runs the whole crate.

---

## 🛠️ Enfoque y construcción / Approach & Build

**ES:** El proyecto conserva la estructura de biblioteca de Cargo
(`Cargo.toml` + `src/lib.rs`, la que genera `cargo init --lib`) y el andamiaje
del repositorio añadió `tests/`, `.gitignore` y el archivo del módulo. No hay
dependencias externas ni *features*: se compila y se prueba con el propio
toolchain, y la suite solo usa la API pública del *crate*.

**EN:** The project keeps Cargo's library structure (`Cargo.toml` +
`src/lib.rs`, the one `cargo init --lib` generates) and the repository scaffold
added `tests/`, `.gitignore` and the module file. There are no external
dependencies or features: it builds and tests with the toolchain alone, and the
suite only uses the crate's public API.

### Inicialización / Initialization

```bash
cargo init --lib   # estructura del crate que conserva el andamiaje / crate structure kept by the scaffold
```

---

## 📄 Configuración clave / Key Configuration

**ES:** `Cargo.toml` declara solo `[package]` —nombre, versión y
`edition = "2024"`— y una sección `[dependencies]` vacía. No hay `[lib]` (el
punto de entrada es el `src/lib.rs` por defecto), ni `[dev-dependencies]` ni
perfiles propios: la suite usa `assert!`, `assert_eq!` y `assert_ne!` del
preludio.

**EN:** `Cargo.toml` declares only `[package]` —name, version and
`edition = "2024"`— plus an empty `[dependencies]` section. There is no `[lib]`
(the entry point is the default `src/lib.rs`), no `[dev-dependencies]` and no
custom profiles: the suite uses `assert!`, `assert_eq!` and `assert_ne!` from
the prelude.

```toml
[package]
name = "efficient_sort"
version = "0.1.0"
edition = "2024"

[dependencies]
```

**ES:** Las compuertas estáticas del módulo son `cargo fmt --check` (el
verificador declarado en el catálogo del repositorio) y
`cargo clippy --all-targets -- -D warnings`, que también analiza el *crate* de
pruebas.

**EN:** The module's static gates are `cargo fmt --check` (the checker declared
in the repository catalogue) and `cargo clippy --all-targets -- -D warnings`,
which also analyses the test crate.

---

## 🚀 Compilación y ejecución / Build & Run

```bash
cargo build                                  # compilación / build
cargo fmt --check                            # formato / formatting
cargo clippy --all-targets -- -D warnings    # compuerta estática / static gate
cargo test                                   # suite / tests
```

**Salida real / Actual output:**

```text
$ cargo build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s

$ cargo fmt --check
(sin salida: sin diferencias / no output: no differences)

$ cargo clippy --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s

$ cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.03s
     Running unittests src/lib.rs (target/debug/deps/efficient_sort-7025f75add9d4161)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/efficient_sort_tests.rs (target/debug/deps/efficient_sort_tests-3a9a20c1765ea08c)

running 18 tests
test absent_input_is_absent_output ... ok
test absent_is_distinct_from_empty_zero_and_minus_one ... ok
test heap_extraction_keeps_invariants ... ok
test heap_build_makes_max_heap ... ok
test heap_sort_cases ... ok
test merge_sort_cases ... ok
test quick_sort_cases ... ok
test red_black_tree_sort_cases ... ok
test sift_down_invalid_calls_are_absent_without_mutation ... ok
test sift_down_restores_heap_from_root ... ok
test sorts_preserve_frequencies ... ok
test tree_combined_rotations ... ok
test tree_counts_for_duplicates ... ok
test tree_empty_has_no_root ... ok
test tree_left_rotation ... ok
test tree_propagation_ascending ... ok
test tree_propagation_descending ... ok
test tree_right_rotation_and_colors ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests efficient_sort

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Acta del sprint / Sprint evidence record:
[`rust.md`](../../../../docs/evidence/algorithms/efficient_sort/rust.md).

---

## 🧠 Algoritmos y operaciones / Algorithms & Operations

| Operación / Operation | Entrada → salida / Input → output | Complejidad / Complexity | Notas / Notes |
|---|---|---|---|
| `quick_sort` | `Option<&mut [i32]> → Option<&mut [i32]>` | $O(n \log n)$ promedio / average, $O(n^2)$ peor / worst; pila $O(\log n)$ / stack | Hoare, pivote en el índice central; **in-place**, devuelve el mismo slice. Itera la partición mayor y recurre la menor. / Hoare, middle-index pivot; **in-place**, returns the same slice. Iterates the larger partition and recurses on the smaller one. |
| `merge_sort` | `Option<&[i32]> → Option<Vec<i32>>` | $O(n \log n)$ en todos los casos / in all cases; memoria viva $O(n)$ / peak memory | Top-down; devuelve un `Vec` **nuevo** y no toca la entrada. Estable: en empate gana la izquierda. / Top-down; returns a **new** `Vec` and leaves the input untouched. Stable: left wins ties. |
| `heap_sort` | `Option<&mut [i32]> → Option<&mut [i32]>` | $O(n \log n)$ peor / worst; auxiliar $O(1)$ | Max-heap plano sobre el propio slice con `sift_down` iterativo; **in-place**, mismo slice. / Flat max-heap over the slice with iterative `sift_down`; **in-place**, same slice. |
| `red_black_tree_sort` | `Option<&[i32]> → Option<Vec<i32>>` | Construcción $O(n \log(d+1))$, emisión $\Theta(n)$ | LLRB 2-3 con contador por clave; `Vec` **nuevo** sin tocar la entrada. / Counted LLRB 2-3; **new** `Vec`, input untouched. |
| `heap_build` *(superficie de prueba / test surface)* | `&mut [i32] → ()` | $O(n)$ | Construcción bottom-up del max-heap sobre el slice; un slice vacío queda intacto. / Bottom-up max-heap build on the slice; an empty slice stays empty. |
| `sift_down` *(superficie de prueba / test surface)* | `&mut [i32], n, root → Option<&mut [i32]>` | $O(\log n)$ | Restaura el max-heap en `[0, n)`; `None` sin mutar si `root >= n` o `n > arr.len()`. / Restores the max-heap on `[0, n)`; `None` without mutating if `root >= n` or `n > arr.len()`. |
| `rb_insert` / `rb_to_sequence` *(superficie de prueba / test surface)* | `&mut RedBlackTree, i32 → ()` / `&RedBlackTree → Vec<i32>` | $O(\log(d+1))$ / $\Theta(n)$ | Inserción completa (repara y ennegrece la raíz) y emisión in-order; los inspectores `rb_root`, `rb_key`, `rb_count`, `rb_is_red`, `rb_left` y `rb_right` son de solo lectura. / Completed insertion (repairs and blackens the root) and in-order emission; the `rb_root`, `rb_key`, `rb_count`, `rb_is_red`, `rb_left` and `rb_right` inspectors are read-only. |

**ES:** `d` es el número de claves distintas y `n` el de valores. Quick, heap y
merge trabajan sobre `i32`; `None` es la entrada ausente y nunca un código de
éxito o fallo. Quick y heap comparten el slice recibido; merge y árbol siempre
devuelven un `Vec` distinto, también para `[]` y `[x]`.

**EN:** `d` is the number of distinct keys and `n` the number of values. Quick,
heap and merge work on `i32`; `None` is absent input and never a success or
failure code. Quick and heap share the received slice; merge and the tree always
return a different `Vec`, even for `[]` and `[x]`.

### Quick Sort: separar antes de ordenar / Separate before sorting

**ES:** El pivote no fija posiciones: solo separa valores menores y mayores. La
partición de Hoare mantiene un prefijo con valores `<= pivot`, un sufijo con
valores `>= pivot` y una región pendiente entre ambos; los dos índices avanzan
también en igualdad, así que los duplicados no bloquean el proceso. Al cruzarse
los índices no queda región pendiente, y el valor devuelto `p` es una
**frontera** (`low <= p < high`), no la posición final del pivote: por eso
`quick_sort_help` recurre en `[low, p]` y `[p+1, high]`. El pivote está en un
índice interior (`mid < high` siempre que `high > low`), así que `p < high` y
`high - p - 1` nunca se sale del rango de `usize`. Termina porque cada
subproblema es estrictamente menor, y la recursión solo sobre la partición menor
acota la pila a $O(\log n)$ aunque el tiempo siga siendo $O(n^2)$ en el peor
caso.

**EN:** The pivot fixes no positions: it only separates smaller and larger
values. Hoare's partition keeps a prefix with values `<= pivot`, a suffix with
values `>= pivot`, and a pending region between them; both indices advance even
on equality, so duplicates cannot stall the process. Once the indices cross, no
pending region remains, and the returned value `p` is a **boundary**
(`low <= p < high`), not the pivot's final position: that is why
`quick_sort_help` recurses on `[low, p]` and `[p+1, high]`. The pivot sits at an
inner index (`mid < high` whenever `high > low`), so `p < high` and
`high - p - 1` never leave `usize`'s range. It terminates because every
subproblem is strictly smaller, and recursing only on the smaller partition
bounds the stack to $O(\log n)$ even though time remains $O(n^2)$ in the worst
case.

**ES:** Ejemplo trazado con el código: `[2, 3, 1]` elige el pivote `3` en el
índice `1`; la partición intercambia `3` y `1`, deja `[2, 1, 3]` y devuelve
`p = 1` (`[2, 1 | 3]`). El subproblema `[2, 1]` elige el pivote `2` en el índice
`0` y devuelve `p = 0` (`[1 | 2]`). El resultado es `[1, 2, 3]` sin fusión,
porque todo lo izquierdo es `<=` todo lo derecho.

**EN:** Worked example from the code: `[2, 3, 1]` chooses pivot `3` at index `1`;
the partition swaps `3` and `1`, leaves `[2, 1, 3]` and returns `p = 1`
(`[2, 1 | 3]`). Subproblem `[2, 1]` chooses pivot `2` at index `0` and returns
`p = 0` (`[1 | 2]`). The result is `[1, 2, 3]` with no merge, because everything
on the left is `<=` everything on the right.

### Merge Sort: ordenar antes de unir / Sort before joining

**ES:** Merge divide por tamaño hasta piezas trivialmente ordenadas y resuelve
**unir dos secuencias ya ordenadas**. Entre las dos cabezas, la menor es el
mínimo pendiente global, porque cada cabeza es el mínimo de su parte. La
invariante de la fusión: la salida escrita está ordenada y contiene exactamente
los elementos consumidos. Tomar la izquierda en igualdad conserva el orden
relativo de apariciones iguales (estabilidad). La división por mitades da
$\log_2 n$ niveles con $O(n)$ trabajo cada uno, así que el tiempo es
$O(n \log n)$ en todos los casos; la salida auxiliar evita desplazar elementos
pendientes a cambio de memoria lineal. La implementación reserva con
`Vec::with_capacity` y rellena con `push` y `extend_from_slice`, de modo que no
hay reasignaciones intermedias: la asignación acumulada es $O(n \log n)$ y la
memoria viva máxima, $O(n)$.

**EN:** Merge divides by size until pieces are trivially ordered, then solves
**joining two already sorted sequences**. Between the two heads, the smaller one
is the global remaining minimum, since each head is its part's minimum. The
merge invariant: the written output is ordered and contains exactly the consumed
items. Choosing the left head on equality preserves the relative order of equal
occurrences (stability). Halving yields $\log_2 n$ levels with $O(n)$ work
each, so time is $O(n \log n)$ in all cases; auxiliary output avoids shifting
pending items at the cost of linear memory. The implementation reserves with
`Vec::with_capacity` and fills with `push` and `extend_from_slice`, so there are
no intermediate reallocations: cumulative allocation is $O(n \log n)$ and peak
live memory is $O(n)$.

**ES:** Ejemplo trazado: `[4, 1, 3, 2]` se parte en `[4, 1]` y `[3, 2]`; cada
mitad se ordena en `[1, 4]` y `[2, 3]`; `merge` elige `1`, `2`, `3` y `4`. La
implementación copia con `to_vec()` en el caso base, también para 0 y 1
elemento, así que la entrada nunca se modifica.

**EN:** Worked example: `[4, 1, 3, 2]` splits into `[4, 1]` and `[3, 2]`; each
half sorts to `[1, 4]` and `[2, 3]`; `merge` chooses `1`, `2`, `3`, then `4`. The
implementation copies with `to_vec()` in the base case, also for 0 and 1
element, so the input is never modified.

### Heap Sort: conservar solo el orden necesario / Retain only the needed order

**ES:** Un heap no ordena todos los valores entre sí: garantiza que cada padre
de un max-heap sea `>=` sus hijos, y por transitividad la raíz es el máximo. El
árbol es **completo**, así que se guarda implícitamente en el slice con hijos
`2i + 1` y `2i + 2` (acceso y escritura $O(1)$ reales, sin `Box`). `sift_down`
recibe subárboles hijos que ya son heaps; si el padre es menor que el **mayor**
de sus hijos, intercambiarlos repara ese nivel y deja el posible defecto solo
más abajo. `heap_build` empieza en el último padre (`n / 2 - 1`) y baja hasta
`0`: cuesta $O(n)$ porque la mayoría de los nodos son hojas.

**EN:** A heap does not order all values against one another: it ensures every
max-heap parent is `>=` its children, and by transitivity the root is the
maximum. The tree is **complete**, so it is stored implicitly in the slice at
child indices `2i + 1` and `2i + 2` (real $O(1)$ access and updates, no `Box`).
`sift_down` receives child subtrees that are already heaps; if the parent is
smaller than its **larger** child, swapping them repairs that level and leaves
any defect only below. `heap_build` starts at the last parent (`n / 2 - 1`) and
walks down to `0`: it costs $O(n)$ because most nodes are leaves.

**ES:** Al ordenar, la raíz máxima se intercambia con el último elemento activo
y el heap se reduce; `sift_down` restaura el prefijo. La invariante es «prefijo
heap, sufijo ordenado, todo valor del prefijo `<=` todo valor del sufijo».
Ejemplo trazado: `heap_build([2, 1, 3])` deja `[3, 1, 2]`; tras las dos
extracciones, `heap_sort([2, 1, 3])` deja `[1, 2, 3]`. Cada extracción cuesta
$O(\log n)$ y hay $n - 1$, total $O(n \log n)$; `sift_down` es iterativo, así
que el auxiliar es $O(1)$. No se usa in-order: el heap `[3, 1, 2]` daría
`1, 3, 2`.

**EN:** While sorting, the maximum root is swapped with the last active item and
the heap shrinks; `sift_down` restores the prefix. The invariant is “heap prefix,
sorted suffix, every prefix value `<=` every suffix value.” Worked example:
`heap_build([2, 1, 3])` leaves `[3, 1, 2]`; after the two extractions,
`heap_sort([2, 1, 3])` leaves `[1, 2, 3]`. Each extraction costs $O(\log n)$ and
there are $n - 1$, totaling $O(n \log n)$; `sift_down` is iterative, so
auxiliary space is $O(1)$. In-order is not used: heap `[3, 1, 2]` would yield
`1, 3, 2`.

### Rojo-negro LLRB: ordenar enlaces sin formar una cadena / Order links without forming a chain

**ES:** Un ABB impone orden entre subárboles, pero una entrada creciente puede
formar una cadena. LLRB 2-3 interpreta un enlace rojo izquierdo como dos nodos
binarios unidos en un nodo lógico de dos claves; los enlaces negros separan esos
nodos. Insertar en rojo conserva la altura negra y puede crear temporalmente un
enlace derecho rojo o dos rojos consecutivos; las tres reparaciones los
normalizan: rotar a la izquierda sube el enlace derecho, rotar a la derecha
reorganiza dos rojos izquierdos y cambiar colores divide el nodo lógico temporal
y propaga la reparación. Al cerrar cada inserción se pinta negra la raíz. La
invariante final: raíz negra, sin rojo-rojo, sin enlace rojo derecho, igual
altura negra en todos los caminos y orden ABB en todo el subárbol.

**EN:** A BST imposes subtree ordering, but increasing input can form a chain.
LLRB 2-3 treats a red left link as two binary nodes joined into a logical
two-key node; black links separate those nodes. Inserting red preserves black
height and may temporarily create a red right link or two consecutive reds; the
three repairs normalise them: a left rotation lifts the right link, a right
rotation reorganises two left reds, and a colour flip splits the temporary
logical node and propagates the repair. Each completed insertion blackens the
root. Final invariant: black root, no red-red links, no red right link, equal
black height on every path, and BST order over the whole subtree.

**ES:** Cada clave distinta crea un `RedBlackNode` con `key`, `count`
(multiplicidad positiva), `color`, `left` y `right`; un duplicado solo
incrementa `count`. Ejemplo trazado con la ejecución real: insertar `1` deja
raíz negra `1`; insertar `2` crea un enlace derecho rojo y la rotación izquierda
produce raíz negra `2` con hijo izquierdo rojo `1`; insertar `3` cambia los
colores y deja raíz negra `2` con los dos hijos negros `1` y `3`. Con
`[2, 2, 1, 3, 2]` la raíz es `2` con `count = 3` y los hijos `1` y `3` negros; la
emisión in-order escribe `[1, 2, 2, 2, 3]`. Emitir cuesta $\Theta(n)$ (un `push`
por valor, $O(1)$ amortizado); construir cuesta $O(n \log(d+1))$ y con `n`
valores y `d` claves hay $O(d)$ nodos.

**EN:** Each distinct key creates a `RedBlackNode` with `key`, `count` (positive
multiplicity), `color`, `left` and `right`; a duplicate only increments `count`.
Worked example from the real run: inserting `1` leaves black root `1`; inserting
`2` creates a red right link and the left rotation yields black root `2` with
red left child `1`; inserting `3` flips colours and leaves black root `2` with
two black children `1` and `3`. With `[2, 2, 1, 3, 2]` the root is `2` with
`count = 3` and children `1` and `3` black; the in-order emission writes
`[1, 2, 2, 2, 3]`. Emission costs $\Theta(n)$ (one `push` per value, $O(1)$
amortised); building costs $O(n \log(d+1))$ and with `n` values and `d` keys
there are $O(d)$ nodes.

### Qué significa «eficiente» aquí / What “efficient” means here

**ES:** Los cuatro algoritmos garantizan $O(n \log n)$ salvo el peor caso de
Quick, que el pivote central determinista no evita. Heap es el único con
auxiliar $O(1)$; merge es el único estable; el árbol añade $O(d)$ nodos a cambio
de emitir la secuencia ordenada con las multiplicidades ya agrupadas. Ninguno
compara claves restando (solo `<`, `>` e igualdad), así que no hay desbordes de
`i32` en las comparaciones.

**EN:** All four algorithms guarantee $O(n \log n)$ except Quick's worst case,
which a deterministic middle pivot does not avoid. Heap is the only one with
$O(1)$ auxiliary space; merge is the only stable one; the tree adds $O(d)$ nodes
in exchange for emitting the sorted sequence with multiplicities already
grouped. None compares keys by subtracting them (only `<`, `>` and equality), so
there is no `i32` overflow in comparisons.

---

## 🧩 Decisiones de diseño / Design decisions

| Decisión / Decision | Alternativa considerada / Alternative | Razón / Reason |
|---|---|---|
| Hoare con pivote central, tal como el pseudocódigo / Hoare with a middle pivot, as in the pseudocode | Lomuto | Hoare no mueve el pivote a su posición final y su frontera encaja con la recursión del contrato; Lomuto obliga a excluir el pivote y a cambiar los límites. / Hoare does not move the pivot to its final position and its boundary matches the contract recursion; Lomuto requires excluding the pivot and changing the bounds. |
| Recurrir sobre la partición menor e iterar sobre la mayor / Recurse on the smaller partition, iterate on the larger | Recursión simple en ambas partes / Plain recursion on both parts | Acota la pila a $O(\log n)$ sin cambiar el tiempo; la alternativa puede apilar $O(n)$ llamadas. / Bounds the stack to $O(\log n)$ without changing time; the alternative can stack $O(n)$ calls. |
| `Option<&mut [i32]>` como entrada y salida de `quick_sort` y `heap_sort` | `Vec<i32>` por valor, como en `naive_sort` | El contrato de 08 pide ordenar in-place y devolver la misma secuencia; el slice prestado expresa esa identidad sin mover el búfer ni clonar, y el préstamo mutable impide que la suite lea la entrada mientras el algoritmo la escribe. / The 08 contract requires sorting in place and returning the same sequence; the borrowed slice expresses that identity without moving the buffer or cloning, and the mutable borrow stops the suite from reading the input while the algorithm writes it. |
| `Option<&[i32]>` → `Option<Vec<i32>>` en `merge_sort` y `red_black_tree_sort` | `&mut Vec<i32>` como parámetro de salida / `&mut Vec<i32>` as an out parameter | El contrato pide una secuencia nueva sin tocar la entrada; un `Vec` propio garantiza que no hay alias con la entrada. / The contract requires a new sequence without touching the input; an owned `Vec` guarantees there is no alias with the input. |
| Heap plano sobre el slice (`2i + 1`, `2i + 2`) | Heap con `Box<RedBlackNode>` o lista enlazada | El acceso y la escritura son $O(1)$ reales; la especificación prohíbe degradar el heap a una estructura indexada por recorrido. / Access and updates are truly $O(1)$; the specification forbids degrading the heap to a traversal-indexed structure. |
| LLRB mutable con `Option<Box<RedBlackNode>>` (V1) | Okasaki u LLRB persistente (V2) | Rust es de la familia F4 (sistemas modernos) y el árbol es interno a una llamada: no se comparte entre operaciones, así que la mutación con `Box` no obliga a reconstruir el camino. / Rust belongs to family F4 (modern systems) and the tree is internal to one call: it is not shared across operations, so `Box` mutation does not require rebuilding the path. |
| Vía B: `heap_build`, `sift_down` y los `rb_*` públicos | Vía A: `#[cfg(test)]` dentro de `src/` | La suite es un *crate* de integración en `tests/` y solo ve lo público; la especificación autoriza esta vía y prohíbe sustituir la comprobación por un booleano opaco en `src/`. / The suite is an integration crate in `tests/` and only sees public items; the specification authorises this path and forbids replacing the check with an opaque boolean in `src/`. |
| Suite en `tests/` | Módulo `#[cfg(test)]` dentro de `src/` | El *crate* de integración solo puede llamar a la API pública, así que las pruebas no dependen de campos ni ayudantes internos; es el uso que Cargo documenta para probar la API de una biblioteca. / The integration crate can only call the public API, so tests depend on no internal fields or helpers; it is the use Cargo documents for testing a library's API. |
| Alias `InPlaceSort` y `CopySort` en la suite | `#[allow(clippy::type_complexity)]` | `cargo clippy --all-targets -- -D warnings` marca los tipos función anidados de las tablas de casos; el alias los nombra sin silenciar el lint, que sigue activo para el resto del archivo. / `cargo clippy --all-targets -- -D warnings` flags the nested function types of the case tables; the alias names them without silencing the lint, which stays active for the rest of the file. |

---

## 🔀 Adaptaciones idiomáticas / Idiomatic adaptations

| Especificación / Specification | Adaptación / Adaptation | Justificación / Justification |
|---|---|---|
| `absent` conceptual | `Option::None` | Rust no tiene nulo en un tipo de valor y `None` distingue la ausencia de `Some(vec![])`; es la representación de ausencia que la tabla de nombres del lenguaje fija y la Fase 1 admite por restricción. / Rust has no null in a value type, and `None` tells absence apart from `Some(vec![])`; it is the absence representation the language's names table fixes and Phase 1 admits by restriction. |
| `container efficient_sort` con procedimientos | `pub mod efficient_sort` con funciones libres | Rust expresa un conjunto de procedimientos sin estado como módulo con funciones públicas. / Rust expresses a stateless procedure collection as a module with public functions. |
| Contenedores V1 pasados por referencia | `&mut [i32]` y `&[i32]` | El slice es la vista prestada de un `Vec` o de una constante; el préstamo mutable marca la propiedad in-place de quick y heap y el inmutable, la de merge y árbol. / A slice is the borrowed view of a `Vec` or a constant; the mutable borrow marks quick and heap in-place ownership and the immutable one marks merge and tree ownership. |
| `copy_sequence(arr)` | `arr.to_vec()` y `Vec::with_capacity` + `push` | Copia del contenedor con coste lineal; `to_vec()` cubre el caso base de 0 y 1 elemento y `with_capacity` evita reasignaciones en la fusión. / Container copy at linear cost; `to_vec()` covers the 0- and 1-element base case and `with_capacity` avoids reallocations in the merge. |
| `swap(arr, i, j)` | `arr.swap(i, j)` | Intercambio $O(1)$ del slice estándar. / Standard slice $O(1)$ swap. |
| `NIL` (hoja conceptual negra) | `Option<Box<RedBlackNode>>` con `None` | El enlace ausente no tiene nodo; `is_red(None)` es `false` y nunca se leen campos de `None`. / An absent link has no node; `is_red(None)` is `false` and no fields of `None` are ever read. |
| `RED` / `BLACK` | `enum Color { Red, Black }` privado | Dos valores sin cadena; el enum es privado porque el color se observa con `rb_is_red`. / Two string-free values; the enum is private because colour is observed through `rb_is_red`. |
| `Node` con `key`, `count`, `color`, `left`, `right` | `pub struct RedBlackNode` con campos privados | Los campos se leen solo con los inspectores `rb_key`, `rb_count`, `rb_is_red`, `rb_left` y `rb_right`; no se importa ningún nodo de los módulos 06/07. / Fields are read only through the `rb_key`, `rb_count`, `rb_is_red`, `rb_left` and `rb_right` inspectors; no node is imported from modules 06/07. |
| `llrb_insert(node, value)` que devuelve la raíz | `fn llrb_insert(Option<Box<RedBlackNode>>, i32) -> Option<Box<RedBlackNode>>` privado | El subárbol se posee con `Box` y se devuelve la raíz nueva; el color de la raíz lo fija `rb_insert` tras la inserción completa. / The subtree is owned through `Box` and the new root is returned; `rb_insert` sets the root colour after the completed insertion. |
| Rotaciones expuestas como extra | No expuestas: `rotate_left` y `rotate_right` son privadas | El contrato no pide una API pública de rotaciones; las invariantes se verifican tras cada inserción completa, que es lo que exige la especificación. / The contract does not ask for a public rotation API; invariants are checked after each completed insertion, as the specification requires. |
| Ayudas de inspección de la Vía B | `rb_empty`, `rb_insert`, `rb_to_sequence`, `rb_root`, `rb_key`, `rb_count`, `rb_is_red`, `rb_left`, `rb_right` públicos | La suite vive en otro *crate* y no ve los campos privados; la especificación exige declarar esta superficie mínima de solo lectura. / The suite lives in another crate and cannot see private fields; the specification requires declaring this minimal read-only surface. |
| Ubicación esperada `src/{modulo}.ext`, `test/{modulo}_test.ext`, `test/run_tests.ext` | `src/efficient_sort.rs`, `tests/efficient_sort_tests.rs`, sin `run_tests` | Cargo compila la biblioteca desde `src/lib.rs` y las pruebas de integración desde `tests/`; `cargo test` descubre y ejecuta todos los *targets*. / Cargo builds the library from `src/lib.rs` and integration tests from `tests/`; `cargo test` discovers and runs every target. |
| Dominio de enteros | `i32` | Los enteros del contrato son los representables por el tipo; el compilador impide otros tipos, así que no hay validación en tiempo de ejecución. / The contract's integers are those the type represents; the compiler rejects other types, so there is no runtime validation. |

---

## 🚨 Indicadores de fallo / Failure indicators

| Operación / Operation | Situación de fallo / Failure situation | Indicador / Indicator | Ejemplo / Example |
|---|---|---|---|
| `quick_sort`, `merge_sort`, `heap_sort`, `red_black_tree_sort` | Entrada ausente / Absent input | `None` | `quick_sort(None)` → `None`; `merge_sort(None)` → `None` |
| `sift_down` | Límites inválidos: `root >= n` o `n > arr.len()` / Invalid bounds | `None`, sin mutar el slice / without mutating the slice | `sift_down(&mut [9, 8, 7, 6], 5, 0)` → `None`; `sift_down(&mut [9, 8, 7, 6], 2, 2)` → `None` |
| `sift_down` | Llamada válida que no necesita intercambios / Valid call needing no swaps | `Some(slice)` | `sift_down(&mut [9, 8, 7, 6], 4, 3)` → `Some(…)` |
| `heap_build` | Slice vacío / Empty slice | No es fallo: `()` y el slice sigue vacío / Not a failure: `()` and the slice stays empty | `heap_build(&mut [])` |
| `rb_root` | Árbol vacío / Empty tree | `None` | `rb_root(&rb_empty())` → `None` |
| `rb_left`, `rb_right` | Hoja / Leaf | `None` | `rb_left(hoja)` → `None` |
| Valores fuera del contrato | Enteros no representables en `i32` / Integers not representable in `i32` | No representable: lo impide el tipo / Not representable: the type prevents it | El compilador lo rechaza / The compiler rejects it |

**ES:** `None` representa solo ausencia; nunca es un estado booleano de
éxito/fallo ni un centinela numérico. El vacío válido es `Some(vec![])` en merge
y árbol y `Some(&mut [])` en quick y heap. Ninguna operación lanza pánico de
validación.

**EN:** `None` represents absence only; it is never a boolean success/failure
state nor a numeric sentinel. A valid empty result is `Some(vec![])` in merge
and the tree and `Some(&mut [])` in quick and heap. No operation panics on
validation.

---

## ✅ Cobertura de pruebas / Test coverage

**ES:** Unidad y variante: una sola variante del contrato, la mutable de Rust
(`&mut [i32]` / `&[i32]`). Grupo lógico → archivo → runner: los cuatro
algoritmos comparten la tabla `sort_cases()` (`tests/efficient_sort_tests.rs:28`)
y los grupos *sorting and ownership*, *heap invariants* y *red-black tree
invariants* viven en `tests/efficient_sort_tests.rs`; el runner es `cargo test`,
que ejecuta la biblioteca, el *crate* de pruebas y los *doctests* y propaga los
fallos. Cada fila es un caso de la especificación; las líneas apuntan a la
función de prueba.

**EN:** Unit and variant: a single contract variant, Rust's mutable one
(`&mut [i32]` / `&[i32]`). Logical group → file → runner: the four algorithms
share the `sort_cases()` table (`tests/efficient_sort_tests.rs:28`) and the
*sorting and ownership*, *heap invariants* and *red-black tree invariants* groups
live in `tests/efficient_sort_tests.rs`; the runner is `cargo test`, which runs
the library, the test crate and the doctests and propagates failures. Each row
is a specification case; line numbers point at the test function.

| Caso de la especificación / Specification case | Cubierto / Covered | Prueba / Test | Notas / Notes |
|---|---|:--:|---|
| Secuencia desordenada / Unordered sequence | Sí / Yes | `quick_sort_cases` (:155), `heap_sort_cases` (:160), `merge_sort_cases` (:165), `red_black_tree_sort_cases` (:170) | `sort_cases()` (:31) alimenta los cuatro; orden, longitud y frecuencias. / Feeds all four; order, length and frequencies. |
| Secuencia con duplicados / Sequence with duplicates | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:35) conserva las dos apariciones de `4`. / Keeps both occurrences of `4`. |
| Todos iguales / All equal | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:38), caso límite de la partición Hoare. / Hoare partition edge case. |
| Ascendente / Ascending | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:40). |
| Secuencia ordenada inversamente / Reverse-ordered sequence | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:44). |
| Secuencias de tamaño impar y par / Odd and even sized sequences | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:48-51): `[3, 1, 2]` y `[4, 2, 1, 3]`. |
| Secuencia con negativos / Sequence with negatives | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:55); comparación usual con `-5 < -2 < 0`. / Ordinary comparison with `-5 < -2 < 0`. |
| Dos elementos / Two elements | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:59-63): `[2, 1]`, `[1, 2]` y `[1, 1]`. |
| Negativos repetidos / Repeated negatives | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:67): `[-1, 0, -1]`. |
| Un solo elemento y vacía / Single element and empty | Sí / Yes | los cuatro `*_cases` | `sort_cases()` (:71-72); incluye identidad de quick y heap y contenedor nuevo en merge y árbol. / Includes quick/heap identity and a new container in merge and tree. |
| Entrada ausente, distinta de vacío presente / Absent input, distinct from present empty | Sí / Yes | `absent_input_is_absent_output` (:202), `absent_is_distinct_from_empty_zero_and_minus_one` (:218) | `None` frente a `[]`, `[0]` y `[-1]`. / `None` versus `[]`, `[0]` and `[-1]`. |
| Ordenamiento y propiedad / Sorting and ownership | Sí / Yes | `run_in_place_cases` (:91), `run_copy_cases` (:122), `sorts_preserve_frequencies` (:175) | Quick y heap conservan el puntero; merge y árbol no mutan y devuelven otro `Vec`. / Quick and heap keep the pointer; merge and tree do not mutate and return another `Vec`. |
| Invariantes del heap tras construir / Heap invariants after build | Sí / Yes | `heap_build_makes_max_heap` (:277) | `padre >= hijos` con tamaños pares e impares (nodo con solo hijo izquierdo). / `parent >= children` with even and odd sizes (node with only a left child). |
| Invariantes del heap en cada extracción / Heap invariants on each extraction | Sí / Yes | `heap_extraction_keeps_invariants` (:306) | Prefijo heap, sufijo ordenado y prefijo `<=` sufijo tras cada paso. / Heap prefix, sorted suffix and prefix `<=` suffix after each step. |
| `sift_down` desde la raíz / `sift_down` from the root | Sí / Yes | `sift_down_restores_heap_from_root` (:334) | `[1, 9, 8, 5, 6, 7]` queda como max-heap. / Becomes a max-heap. |
| `sift_down` con límites inválidos / `sift_down` invalid bounds | Sí / Yes | `sift_down_invalid_calls_are_absent_without_mutation` (:349) | `None` y array intacto en los cuatro casos. / `None` and intact array in all four cases. |
| Árbol: rotación izquierda `[1, 2]` / Tree: left rotation | Sí / Yes | `tree_left_rotation` (:460) | Vía `run_tree_case` (:441) y `check_node` (:378). / Through `run_tree_case` and `check_node`. |
| Árbol: rotación derecha y colores `[3, 2, 1]` / Tree: right rotation and colours | Sí / Yes | `tree_right_rotation_and_colors` (:465) | Invariantes tras cada inserción. / Invariants after each insertion. |
| Árbol: rotaciones combinadas `[3, 1, 2]` / Tree: combined rotations | Sí / Yes | `tree_combined_rotations` (:470) | |
| Árbol: propagación `[1..7]` / Tree: propagation | Sí / Yes | `tree_propagation_ascending` (:475) | |
| Árbol: propagación inversa `[7..1]` / Tree: reverse propagation | Sí / Yes | `tree_propagation_descending` (:480) | |
| Árbol: contadores `[2, 2, 1, 3, 2]` / Tree: counters | Sí / Yes | `tree_counts_for_duplicates` (:485) | Un nodo por clave con su multiplicidad; in-order con repeticiones. / One node per key with its multiplicity; in-order with repeats. |
| Árbol vacío / Empty tree | Sí / Yes | `tree_empty_has_no_root` (:509) | `rb_root` es `None` y la suma de contadores es 0. / `rb_root` is `None` and the counter sum is 0. |

**ES:** Totales: **18 tests** en 1 archivo (36 invocaciones de macros de
aserción: 17 `assert!`, 18 `assert_eq!` y 1 `assert_ne!`); el comprobador de
invariantes del árbol (`check_node`, :378) se ejecuta tras **cada** inserción
completa desde `run_tree_case` (:441). `cargo test` informa `18 passed; 0
failed`, más dos *targets* sin casos (0 tests de unidad y 0 *doctests*).

**EN:** Totals: **18 tests** in 1 file (36 assertion macro invocations: 17
`assert!`, 18 `assert_eq!` and 1 `assert_ne!`); the tree invariant checker
(`check_node`, :378) runs after **every** completed insertion through
`run_tree_case` (:441). `cargo test` reports `18 passed; 0 failed`, plus two
targets with no cases (0 unit tests and 0 doctests).

---

## ⚠️ Limitaciones conocidas / Known limitations

| Limitación / Limitation | Impacto / Impact | Alternativa o plan / Workaround or plan |
|---|---|---|
| Pivote central determinista / Deterministic middle pivot | Quick conserva $O(n^2)$ en el peor caso, como advierte la especificación / Quick keeps $O(n^2)$ in the worst case, as the specification warns | Mediana de tres o pivote aleatorio son alternativas del lector; no se añaden para no cambiar el contrato. / Median-of-three or random pivots are reader alternatives; they are added only behind a contract change. |
| `Box` por nodo en el árbol LLRB / One `Box` per LLRB node | Muchas asignaciones pequeñas y peor localidad que un `Vec` de nodos / Many small allocations and worse locality than a node `Vec` | El nodo propio con hijos opcionales es la representación que pide el contrato; una arena cambiaría la propiedad de los subárboles. / The own node with optional children is the representation the contract requires; an arena would change subtree ownership. |
| Sin `run_tests` / No `run_tests` | El comando depende de Cargo (`cargo test`) / The command depends on Cargo (`cargo test`) | Cargo descubre `tests/` y el runner del repositorio (`rust_test.sh`) valida los resúmenes de cada *target*. / Cargo discovers `tests/` and the repository runner (`rust_test.sh`) validates each target's summaries. |
| Rotaciones no expuestas / Rotations not exposed | La suite no las llama directamente; las precondiciones se garantizan dentro de `llrb_insert` / The suite does not call them directly; preconditions are guaranteed inside `llrb_insert` | Las invariantes se comprueban tras cada inserción completa, que es lo que exige la especificación. / Invariants are checked after every completed insertion, which is what the specification requires. |
| Dominio `i32` / `i32` domain | No se ordenan enteros fuera de `i32` / Integers outside `i32` are not sorted | El contrato fija los enteros representables por el tipo; otros valores son un error de compilación. / The contract fixes the integers the type represents; other values are a compile error. |

---

## 📝 Notas de implementación / Implementation Notes

- **ES:** Propiedad: `quick_sort` y `heap_sort` reciben `Option<&mut [i32]>` y devuelven el **mismo** slice (`Some(arr)`), de modo que la suite compara el puntero antes y después; `merge_sort` y `red_black_tree_sort` devuelven un `Vec` nuevo y no reciben préstamo mutable, así que no pueden tocar la entrada.
  **EN:** Ownership: `quick_sort` and `heap_sort` take `Option<&mut [i32]>` and return the **same** slice (`Some(arr)`), so the suite compares the pointer before and after; `merge_sort` and `red_black_tree_sort` return a new `Vec` and take no mutable borrow, so they cannot touch the input.
- **ES:** Ausencia: `let arr = arr?;` devuelve `None` sin leer tamaño ni contenido; `None` nunca se usa como bandera de éxito. `is_red(node: Option<&RedBlackNode>)` responde `false` para `None` con `is_some_and`, sin leer campos de la hoja conceptual.
  **EN:** Absence: `let arr = arr?;` returns `None` before reading size or contents; `None` is never used as a success flag. `is_red(node: Option<&RedBlackNode>)` answers `false` for `None` through `is_some_and`, without reading fields of the conceptual leaf.
- **ES:** Préstamos y movimiento: `llrb_insert` consume `Option<Box<RedBlackNode>>` y usa `node.left.take()` para mover el hijo al hijo recursivo, `as_deref()` para inspeccionar sin mover y `as_deref_mut()` en `flip_colors`; no hay `unsafe`, `Rc` ni `RefCell`.
  **EN:** Borrows and moves: `llrb_insert` consumes `Option<Box<RedBlackNode>>` and uses `node.left.take()` to move the child into the recursive call, `as_deref()` to inspect without moving and `as_deref_mut()` in `flip_colors`; there is no `unsafe`, `Rc` or `RefCell`.
- **ES:** Rotaciones totales: `rotate_left` y `rotate_right` devuelven el nodo intacto si faltara el hijo que exige la precondición, en vez de entrar en pánico; `llrb_insert` solo las llama cuando ese hijo es rojo.
  **EN:** Total rotations: `rotate_left` and `rotate_right` return the node untouched if the child required by the precondition were missing, instead of panicking; `llrb_insert` only calls them when that child is red.
- **ES:** Recursión: `merge_sort_slice` baja $\log_2 n$ niveles, `llrb_insert` $O(\log(d+1))$ y `quick_sort_help` recurre solo la partición menor; Rust no garantiza TCO, pero ninguna de esas profundidades es lineal.
  **EN:** Recursion: `merge_sort_slice` goes $\log_2 n$ levels deep, `llrb_insert` $O(\log(d+1))$ and `quick_sort_help` recurses only on the smaller partition; Rust does not guarantee TCO, but none of those depths is linear.
- **ES:** Aritmética de índices: `sift_down` valida `root < n <= arr.len()` antes de calcular hijos y usa `n / 2` como cota del bucle, así que `2 * root + 1` siempre está dentro de `[0, n)`; en `quick_sort_help`, `p < high` está garantizado porque el pivote es un elemento de un índice interior, de modo que `high - p - 1` no desborda `usize`.
  **EN:** Index arithmetic: `sift_down` validates `root < n <= arr.len()` before computing children and uses `n / 2` as the loop bound, so `2 * root + 1` is always inside `[0, n)`; in `quick_sort_help`, `p < high` is guaranteed because the pivot is an element at an inner index, so `high - p - 1` cannot overflow `usize`.
- **ES:** Memoria: `merge` reserva con `Vec::with_capacity` y rellena con `push` y `extend_from_slice` (sin reasignaciones); `rb_to_sequence` emite con `push`, $O(1)$ amortizado; el árbol usa $O(d)$ nodos con `Box` que el propietario libera al salir de la función.
  **EN:** Memory: `merge` reserves with `Vec::with_capacity` and fills with `push` and `extend_from_slice` (no reallocations); `rb_to_sequence` emits with `push`, $O(1)$ amortised; the tree uses $O(d)$ `Box` nodes that their owner frees on return.
- **ES:** Superficie de prueba (Vía B): `heap_build`, `sift_down`, `rb_empty`, `rb_insert`, `rb_to_sequence` y los seis inspectores se declaran `pub` porque la suite es un *crate* de integración; la comprobación de invariantes (límites de ancestros, raíz negra, sin rojo-rojo, sin enlace rojo derecho, igual altura negra, contadores) vive en `tests/`, no en un booleano opaco dentro de `src/`.
  **EN:** Test surface (Path B): `heap_build`, `sift_down`, `rb_empty`, `rb_insert`, `rb_to_sequence` and the six inspectors are declared `pub` because the suite is an integration crate; invariant checking (ancestor bounds, black root, no red-red, no red right link, equal black height, counters) lives in `tests/`, not in an opaque boolean inside `src/`.
- **ES:** La suite exige que merge y árbol devuelvan «otro contenedor» comparando punteros, pero para `[]` **no** aplica: un `Vec` vacío no asigna memoria y todos comparten el puntero colgante `0x4` (`align_of::<i32>()`). Esa comprobación queda bajo `if !input.is_empty()` (:139), porque la especificación permite compartir los valores vacíos; la identidad in-place de quick y heap con `[]` sí se comprueba, ya que ambos lados son el mismo préstamo.
  **EN:** The suite requires merge and tree to return "another container" by comparing pointers, but for `[]` that does **not** apply: an empty `Vec` allocates nothing and all of them share the dangling pointer `0x4` (`align_of::<i32>()`). That check sits under `if !input.is_empty()` (:133), because the specification allows sharing empty values; quick and heap in-place identity with `[]` is still checked, since both sides are the same borrow.
- **ES:** Organización de pruebas: un archivo de integración con tres grupos (`sorting and ownership`, `heap invariants`, `red-black tree invariants`), una tabla `sort_cases()` compartida y ayudantes `run_in_place_cases`, `run_copy_cases`, `assert_max_heap`, `assert_sorted_suffix`, `sorted_copy`, `check_node`, `assert_tree_invariants` y `run_tree_case`.
  **EN:** Test organization: one integration file with three groups (`sorting and ownership`, `heap invariants`, `red-black tree invariants`), a shared `sort_cases()` table and the helpers `run_in_place_cases`, `run_copy_cases`, `assert_max_heap`, `assert_sorted_suffix`, `sorted_copy`, `check_node`, `assert_tree_invariants` and `run_tree_case`.
- **ES:** Compuertas: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (también sobre la suite) y `cargo test` se ejecutaron antes de documentar; el módulo no tiene avisos. Los alias `InPlaceSort` y `CopySort` (:77-78) eliminaron los dos avisos `clippy::type_complexity` de las tablas de funciones.
  **EN:** Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (including the suite) and `cargo test` ran before documenting; the module has no warnings. The `InPlaceSort` and `CopySort` aliases (:77-78) removed the two `clippy::type_complexity` warnings from the function tables.

**ES:** Este proyecto también está implementado en otros lenguajes. Explora el
repositorio principal para consultar las demás versiones.

**EN:** This project is also implemented in other languages. Explore the main
repository to see the other versions.

---

## 🔍 Checklist de validación / Validation checklist

- [x] **ES:** La suite nativa se ejecutó y su salida real está copiada en este README. / **EN:** The native suite ran and its real output is copied in this README.
- [x] **ES:** _Algoritmos y operaciones_ incluye explicación teórica (idea, invariantes, terminación, coste) y ejemplo razonado. / **EN:** _Algorithms & Operations_ includes theoretical explanation (idea, invariants, termination, cost) and a worked example.
- [x] **ES:** Cada caso de la especificación tiene su fila en _Cobertura de pruebas_. / **EN:** Every specification case has its row in _Test coverage_.
- [x] **ES:** Cada desviación del pseudocódigo, representación o ubicación esperada está en _Adaptaciones idiomáticas_. / **EN:** Every deviation from pseudocode, representation, or expected location is in _Idiomatic adaptations_.
- [x] **ES:** Cada operación con fallo posible y coste real/mutabilidad está en _Indicadores de fallo_ y _Algoritmos y operaciones_. / **EN:** Every fallible operation and actual cost/mutability is in _Failure indicators_ and _Algorithms & Operations_.
- [x] **ES:** No hay rutas absolutas del autor, credenciales ni salidas inventadas. / **EN:** There are no author absolute paths, credentials, or invented outputs.
- [x] **ES:** Los enlaces relativos resuelven dentro del repositorio y el documento es bilingüe. / **EN:** Relative links resolve inside the repository and the document is bilingual.
- [x] **ES:** Ninguna sección repite en bloque lo que ya dice la especificación. / **EN:** No section copies the specification verbatim.

---

## 📚 Referencias / References

| Tipo / Kind | Referencia / Reference |
|---|---|
| Especificación / Specification | [`08_Efficient_Sort.md`](../../../../docs/core/algorithms/08_Efficient_Sort.md) |
| Guía por familias / Family guide | [`08_Efficient_Sort.md`](../../../../docs/implementations/08_Efficient_Sort.md) |
| Primera base del lenguaje / First language reference | `data_structures_basics` — [`README.md`](../data_structures_basics/README.md) |
| Segunda base del lenguaje / Second language reference | `numbers` — [`README.md`](../../foundations/numbers/README.md) |
| Guía de inicialización / Initialisation guide | [`00_Project_Initialization_Guide.md`](../../../../docs/core/00_Project_Initialization_Guide.md) |
| Adaptaciones idiomáticas / Idiomatic adaptations | [`AGENT_Template.md`](../../../../docs/AGENT_Template.md) |
| Validación de la documentación / Documentation validation | [`WORKFLOW.md`](../../../../docs/WORKFLOW.md) |
| Documentación oficial del lenguaje / Language official docs | [The Rust Standard Library](https://doc.rust-lang.org/std/) |

---

*[← Volver a Algoritmos Puros](../README.md) · [↑ Inicio](../../../README.md)*

*🌐 [github.com/yorche3/programming_languages](https://github.com/yorche3/programming_languages) · [GitHub Pages](https://yorche3.github.io/programming_languages/)*
