# 🚀 Algoritmos Puros / Algorithms Pure — Rust

Implementaciones de la [Fase 1 — Algoritmos Puros](https://yorche3.github.io/programming_languages/ROADMAP/#fase-1--algoritmos-puros--algorithms-pure-) en **Rust**: ordenamientos elementales, estructuras de datos propias, ordenamientos óptimos y distribuidos, y búsqueda.

Los módulos de esta fase trabajan sobre **`Vec` mutables**, que se ordenan *in-place* y se devuelven. Un `Vec<i32>` no admite `null`, así que la ausencia no es representable en la firma de `naive_sort`; `efficient_sort` sí la distingue con `Option`, porque su especificación exige separar `absent` de `[]` y la restricción del lenguaje lo autoriza.

---

## 📂 Módulos / Modules

| Módulo | Especificación | Enfoque | Tests | Estado |
|--------|---------------|---------|:-----:|:------:|
| [`naive_sort/`](naive_sort/) | [05_Naive_Sort](https://yorche3.github.io/programming_languages/core/algorithms/05_Naive_Sort/) | `cargo test` + `cargo clippy` | 21 | ✅ |
| [`data_structures_basics/`](data_structures_basics/) | [06_Data_Structures_Basics](https://yorche3.github.io/programming_languages/core/algorithms/06_Data_Structures_Basics/) | `cargo test` + `cargo clippy` | 22 | ✅ |
| [`data_structures_advanced/`](data_structures_advanced/) | [07_Data_Structures_Advanced](https://yorche3.github.io/programming_languages/core/algorithms/07_Data_Structures_Advanced/) | `cargo test` + `cargo clippy` | 23 | ✅ |
| [`efficient_sort/`](efficient_sort/) | [08_Efficient_Sort](https://yorche3.github.io/programming_languages/core/algorithms/08_Efficient_Sort/) | `cargo test` + `cargo clippy` | 18 | ✅ |

---

## 📁 Estructura / Structure

```text
algorithms/
├── naive_sort/                  # 05_Naive_Sort
│   ├── Cargo.toml               # Paquete y [lib] naive_sort
│   ├── Cargo.lock
│   ├── .gitignore               # Ignora target/
│   ├── src/
│   │   ├── lib.rs               # pub mod naive_sort;
│   │   └── naive_sort.rs        # 3 funciones del contrato
│   ├── tests/
│   │   └── naive_sort_tests.rs  # 3 tests × 7 casos
│   └── README.md
├── data_structures_basics/      # 06_Data_Structures_Basics
│   ├── Cargo.toml               # Paquete y [lib] data_structures_basics
│   ├── Cargo.lock
│   ├── .gitignore               # Ignora target/
│   ├── src/
│   │   ├── lib.rs               # Raíz de la biblioteca
│   │   └── data_structures_basics/
│   │       ├── mod.rs           # Reexporta Node, LinkedList, Stack, Queue
│   │       ├── node.rs          # Celda enlazada compartida
│   │       ├── linked_list.rs   # Lista enlazada simple
│   │       ├── stack.rs         # Pila LIFO
│   │       └── queue.rs         # Cola FIFO
│   ├── tests/
│   │   └── data_structures_basics_tests.rs  # 22 tests unitarios
│   └── README.md
├── data_structures_advanced/    # 07_Data_Structures_Advanced
│   ├── Cargo.toml               # Paquete y [lib] data_structures_advanced
│   ├── Cargo.lock
│   ├── .gitignore               # Ignora target/
│   ├── src/
│   │   ├── lib.rs               # Raíz de la biblioteca
│   │   └── data_structures_advanced/
│   │       ├── mod.rs           # Reexporta Node, TreeNode, BinaryTree, GraphNode, Graph
│   │       ├── node.rs          # Celda simple sin enlaces
│   │       ├── tree_node.rs     # Nodo de árbol binario con left/right
│   │       ├── binary_tree.rs   # Árbol binario de búsqueda
│   │       ├── graph_node.rs    # Vértice de grafo con vecinos ordenados
│   │       └── graph.rs         # Grafo dirigido con registro canónico
│   ├── tests/
│   │   └── data_structures_advanced_tests.rs  # 23 tests de integración
│   └── README.md
└── efficient_sort/              # 08_Efficient_Sort
    ├── Cargo.toml               # Paquete y biblioteca sin [lib] explícito
    ├── Cargo.lock
    ├── .gitignore               # Ignora target/
    ├── src/
    │   ├── lib.rs               # pub mod efficient_sort;
    │   └── efficient_sort.rs    # 4 ordenamientos, RedBlackNode/RedBlackTree y superficie de prueba
    ├── tests/
    │   └── efficient_sort_tests.rs  # 18 tests de integración
    └── README.md
```

---

## 🛠️ Patrón común / Common Pattern

| Característica | Descripción |
|---------------|-------------|
| **Runtime** | Rust 1.98+ (edición 2024); la librería se compila con `cargo` |
| **CLI** | `cargo test`, ejecutado desde la raíz del proyecto |
| **Andamiaje** | ✅ `cargo init --lib` (comando de la guía), el mismo que usa [`foundations/numbers/`](../foundations/numbers/); genera solo la librería, sin `main` de ejemplo |
| **Framework de tests** | El integrado de Rust (`#[test]` + `assert_eq!`), sin dependencias externas |
| **Runner** | `cargo test` descubre `tests/*.rs` (suite de integración) y los `#[cfg(test)]` de `src/`; no hay `run_tests.rs` |
| **Separación** | `src/` (librería) ↔ `tests/` (suites de integración que consumen la API pública) |
| **Módulo fuente** | Un módulo por fichero (`src/naive_sort.rs`) expuesto desde `src/lib.rs` con `pub mod` |
| **API** | Una función por algoritmo: `pub fn <algoritmo>(arr: Vec<i32>) -> Vec<i32>` en `naive_sort`; `efficient_sort` usa `Option<&mut [i32]>` para quick y heap (in-place) y `Option<&[i32]> → Option<Vec<i32>>` para merge y árbol (secuencia nueva) |
| **Naming** | `snake_case` idéntico al de la especificación (`selection_sort`), que además es la convención de Rust |
| **Mutabilidad** | El `Vec` se recibe por valor y se reordena *in-place* en su propio búfer; la suite ordena una copia (`to_vec()`) por caso. En `efficient_sort`, quick y heap comparten el slice recibido y merge y el árbol devuelven un `Vec` distinto sin tocar la entrada |
| **Nulabilidad** | `Vec<i32>` no admite `null`: la ausencia no es representable en la firma de `naive_sort` y se omite. `efficient_sort` la representa con `Option`, la única excepción de Fase 1 autorizada por restricción del lenguaje para distinguir `absent` de `present([])` |
| **Mensajes de aserción** | `assert_eq!(actual, expected, "{} should sort {}", algorithm, description)` con el mensaje del contrato |
| **Verificación estática** | `cargo clippy --all-targets -- -D warnings` (clippy trata los warnings como errores) |
| **Artefactos** | `target/` (y `Cargo.lock`, que sí se versiona como en `numbers/`) — `target/` ignorado por el `.gitignore` |
| **Particularidades** | Rangos exclusivos (`0..n-1`, `0..n-i-1`) para los `for` del pseudocódigo; `usize` obliga a reescribir el `j >= 0` de `insertion_sort` como `j > 0 && arr[j-1] > key`; el intercambio es `Vec::swap` |

---

## 🚀 Compilación rápida / Quick Build

```bash
# Naive Sort Tests
cd naive_sort
cargo clippy --all-targets -- -D warnings
cargo test

# Data Structures Basics Tests
cd ../data_structures_basics
cargo clippy --all-targets -- -D warnings
cargo test

# Data Structures Advanced Tests
cd ../data_structures_advanced
cargo clippy --all-targets -- -D warnings
cargo test

# Efficient Sort Tests
cd ../efficient_sort
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## ▶️ Siguiente / Next

👉 Continúa con los módulos pendientes de esta fase en el [Roadmap](https://yorche3.github.io/programming_languages/ROADMAP/).

👉 Continue with the pending modules of this phase in the [Roadmap](https://yorche3.github.io/programming_languages/ROADMAP/).

---

*[← Volver a Core](../README.md)*

*🌐 [github.com/yorche3/programming_languages](https://github.com/yorche3/programming_languages) · [GitHub Pages](https://yorche3.github.io/programming_languages/)*
