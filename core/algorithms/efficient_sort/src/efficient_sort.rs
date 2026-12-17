// efficient_sort — Quick, Merge, Heap y árbol rojo-negro LLRB 2-3.
//
// Especificación: docs/core/algorithms/08_Efficient_Sort.md
// Guía por familias: docs/implementations/08_Efficient_Sort.md
//
// Contrato: las cuatro operaciones reciben `Option<&[i32]>` (o
// `Option<&mut [i32]>`) y devuelven la secuencia en orden ascendente
// conservando todas las repeticiones. `None` es la entrada ausente y devuelve
// `None`; la entrada vacía es una salida presente, distinta de la ausencia. No
// se invoca `sort`/`sort_by` ni otra rutina de ordenamiento de la biblioteca
// estándar y no hay pánicos de validación.
//
// Propiedad y mutación (V1 sistemas, familia F4):
//   `quick_sort` y `heap_sort` ordenan in-place sobre el slice recibido y
//   devuelven ese mismo slice; `merge_sort` y `red_black_tree_sort` devuelven un
//   `Vec` nuevo y no modifican la entrada.
//
// Superficie de prueba (Vía B): `heap_build`, `sift_down` y los `rb_*` son las
// ayudas mínimas de paso e inspección de solo lectura que la especificación
// autoriza cuando las pruebas viven en una unidad separada (`tests/`).

/// Color del enlace que une un nodo con su padre (LLRB).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Black,
}

/// Nodo propio del módulo: clave, multiplicidad positiva de la clave, color del
/// enlace entrante y los dos hijos. LLRB no necesita enlaces al padre.
pub struct RedBlackNode {
    key: i32,
    count: usize,
    color: Color,
    left: Option<Box<RedBlackNode>>,
    right: Option<Box<RedBlackNode>>,
}

impl RedBlackNode {
    fn new(key: i32) -> Self {
        Self {
            key,
            count: 1,
            color: Color::Red,
            left: None,
            right: None,
        }
    }
}

/// Árbol LLRB 2-3 que usa `red_black_tree_sort`: raíz opcional y nada más. Es
/// una estructura interna; la API pública de dominio son las cuatro funciones
/// de ordenamiento.
pub struct RedBlackTree {
    root: Option<Box<RedBlackNode>>,
}

// --- Quick Sort ------------------------------------------------------------

/// Quick Sort in-place (Hoare, pivote en el índice central).
///
/// `None` → `None`; en cualquier otro caso devuelve `Some` con el **mismo**
/// slice ya ordenado. El pivote se elige de nuevo en cada subproblema y la
/// recursión solo baja por la partición menor: la pila queda en $O(\log n)$.
pub fn quick_sort(arr: Option<&mut [i32]>) -> Option<&mut [i32]> {
    let arr = arr?;
    if arr.len() > 1 {
        let high = arr.len() - 1;
        quick_sort_help(arr, 0, high);
    }
    Some(arr)
}

// Se itera sobre la partición mayor y se recurre sobre la menor: la pila queda
// acotada por O(log n) aunque el tiempo siga siendo O(n²) en el peor caso.
fn quick_sort_help(arr: &mut [i32], low: usize, high: usize) {
    let mut low = low;
    let mut high = high;
    while low < high {
        let p = partition(arr, low, high);
        if p - low < high - p - 1 {
            quick_sort_help(arr, low, p);
            low = p + 1;
        } else {
            quick_sort_help(arr, p + 1, high);
            high = p;
        }
    }
}

// Hoare: devuelve una frontera `p` con low <= p < high (no la posición final
// del pivote). El pivote está en el índice central y no cambia durante la
// partición.
fn partition(arr: &mut [i32], low: usize, high: usize) -> usize {
    let pivot = arr[low + (high - low) / 2];
    let mut i = low;
    let mut j = high;
    loop {
        while i < high && arr[i] < pivot {
            i += 1;
        }
        while j > low && arr[j] > pivot {
            j -= 1;
        }
        if i >= j {
            return j;
        }
        arr.swap(i, j);
        i += 1;
        j -= 1;
    }
}

// --- Merge Sort ------------------------------------------------------------

/// Merge Sort top-down y estable.
///
/// `None` → `None`; en cualquier otro caso devuelve un `Vec` **nuevo** con los
/// valores ordenados sin tocar la entrada, también para 0 y 1 elemento.
/// $O(n \log n)$ en todos los casos y $O(n)$ de memoria auxiliar.
pub fn merge_sort(arr: Option<&[i32]>) -> Option<Vec<i32>> {
    arr.map(merge_sort_slice)
}

// Divide por mitades hasta piezas trivialmente ordenadas y fusiona.
fn merge_sort_slice(arr: &[i32]) -> Vec<i32> {
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    let mid = arr.len() / 2;
    let left = merge_sort_slice(&arr[..mid]);
    let right = merge_sort_slice(&arr[mid..]);
    merge(&left, &right)
}

// Fusión manual estable: en caso de empate gana la izquierda.
fn merge(left: &[i32], right: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let mut i = 0;
    let mut j = 0;
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);
    result
}

// --- Heap Sort -------------------------------------------------------------

/// Heap Sort con max-heap plano sobre el propio slice.
///
/// `None` → `None`; en cualquier otro caso devuelve `Some` con el **mismo**
/// slice ordenado. $O(n \log n)$ peor y $O(1)$ de memoria auxiliar.
pub fn heap_sort(arr: Option<&mut [i32]>) -> Option<&mut [i32]> {
    let arr = arr?;
    let n = arr.len();
    if n > 1 {
        heap_build(arr);
        let mut last = n - 1;
        while last > 0 {
            arr.swap(0, last);
            sift_down(arr, last, 0);
            last -= 1;
        }
    }
    Some(arr)
}

/// Construcción bottom-up del max-heap plano sobre `arr`: $O(n)$. Devuelve el
/// mismo array reordenado; un slice vacío se deja intacto.
pub fn heap_build(arr: &mut [i32]) {
    let n = arr.len();
    let mut i = n / 2;
    while i > 0 {
        i -= 1;
        sift_down(arr, n, i);
    }
}

/// Restaura el max-heap sobre el prefijo `arr[..n]` descendiendo desde `root`.
///
/// Precondición: `root < n <= arr.len()`. Si no se cumple devuelve `None` sin
/// mutar el array; `heap_build` y `heap_sort` solo la llaman con límites
/// válidos. Coste $O(\log n)$ e iterativo (sin pila).
pub fn sift_down(arr: &mut [i32], n: usize, root: usize) -> Option<&mut [i32]> {
    if n > arr.len() || root >= n {
        return None;
    }
    let half = n / 2;
    let mut current = root;
    while current < half {
        let mut largest = current;
        let left = 2 * current + 1;
        if arr[left] > arr[largest] {
            largest = left;
        }
        let right = left + 1;
        if right < n && arr[right] > arr[largest] {
            largest = right;
        }
        if largest == current {
            break;
        }
        arr.swap(current, largest);
        current = largest;
    }
    Some(arr)
}

// --- Árbol rojo-negro LLRB (2-3) -------------------------------------------

/// Ordena insertando cada valor en un LLRB 2-3 con contador y emitiendo las
/// claves in-order.
///
/// `None` → `None`; en cualquier otro caso devuelve un `Vec` **nuevo** (también
/// para 0 y 1 elemento) y no toca la entrada. Construir cuesta
/// $O(n \log(d + 1))$ con `d` claves distintas y emitir $\Theta(n)$.
pub fn red_black_tree_sort(arr: Option<&[i32]>) -> Option<Vec<i32>> {
    let arr = arr?;
    let mut tree = rb_empty();
    for &value in arr {
        rb_insert(&mut tree, value);
    }
    Some(rb_to_sequence(&tree))
}

/// Árbol vacío (raíz ausente): punto de partida de la superficie de prueba.
pub fn rb_empty() -> RedBlackTree {
    RedBlackTree { root: None }
}

/// Inserción completa: inserta `value`, repara el camino y pinta la raíz de
/// negro. Una clave repetida solo incrementa su contador.
pub fn rb_insert(tree: &mut RedBlackTree, value: i32) {
    tree.root = llrb_insert(tree.root.take(), value);
    if let Some(root) = tree.root.as_deref_mut() {
        root.color = Color::Black;
    }
}

/// Recorrido in-order: emite cada clave tantas veces como se insertó. $O(n)$.
pub fn rb_to_sequence(tree: &RedBlackTree) -> Vec<i32> {
    let mut result = Vec::new();
    append_in_order(tree.root.as_deref(), &mut result);
    result
}

/// Inspector de solo lectura: raíz del árbol, o `None` si está vacío.
pub fn rb_root(tree: &RedBlackTree) -> Option<&RedBlackNode> {
    tree.root.as_deref()
}

/// Inspector de solo lectura: clave del nodo.
pub fn rb_key(node: &RedBlackNode) -> i32 {
    node.key
}

/// Inspector de solo lectura: multiplicidad de la clave.
pub fn rb_count(node: &RedBlackNode) -> usize {
    node.count
}

/// Inspector de solo lectura: `true` si el enlace que llega al nodo es rojo.
pub fn rb_is_red(node: &RedBlackNode) -> bool {
    node.color == Color::Red
}

/// Inspector de solo lectura: hijo izquierdo, o `None` en una hoja.
pub fn rb_left(node: &RedBlackNode) -> Option<&RedBlackNode> {
    node.left.as_deref()
}

/// Inspector de solo lectura: hijo derecho, o `None` en una hoja.
pub fn rb_right(node: &RedBlackNode) -> Option<&RedBlackNode> {
    node.right.as_deref()
}

// `NIL` es una hoja conceptual negra: no es un nodo y nunca se leen sus campos.
fn is_red(node: Option<&RedBlackNode>) -> bool {
    node.is_some_and(|node| node.color == Color::Red)
}

fn opposite(color: Color) -> Color {
    match color {
        Color::Red => Color::Black,
        Color::Black => Color::Red,
    }
}

// Inserción LLRB 2-3 recursiva, sin enlaces al padre. Devuelve la raíz del
// subárbol, que puede ser roja: ennegrecer la raíz corresponde a `rb_insert`.
fn llrb_insert(node: Option<Box<RedBlackNode>>, value: i32) -> Option<Box<RedBlackNode>> {
    let Some(mut node) = node else {
        return Some(Box::new(RedBlackNode::new(value)));
    };
    if value < node.key {
        node.left = llrb_insert(node.left.take(), value);
    } else if value > node.key {
        node.right = llrb_insert(node.right.take(), value);
    } else {
        node.count += 1;
    }
    if is_red(node.right.as_deref()) && !is_red(node.left.as_deref()) {
        node = rotate_left(node);
    }
    if is_red(node.left.as_deref())
        && is_red(node.left.as_deref().and_then(|left| left.left.as_deref()))
    {
        node = rotate_right(node);
    }
    if is_red(node.left.as_deref()) && is_red(node.right.as_deref()) {
        flip_colors(&mut node);
    }
    Some(node)
}

// Las rotaciones presuponen el hijo correspondiente rojo, como garantiza
// `llrb_insert`; si faltara, el nodo se devuelve intacto en vez de entrar en
// pánico.
fn rotate_left(mut node: Box<RedBlackNode>) -> Box<RedBlackNode> {
    let Some(mut child) = node.right.take() else {
        return node;
    };
    node.right = child.left.take();
    child.color = node.color;
    node.color = Color::Red;
    child.left = Some(node);
    child
}

fn rotate_right(mut node: Box<RedBlackNode>) -> Box<RedBlackNode> {
    let Some(mut child) = node.left.take() else {
        return node;
    };
    node.left = child.right.take();
    child.color = node.color;
    node.color = Color::Red;
    child.right = Some(node);
    child
}

// Cambio de colores: el nodo pasa a rojo y sus dos hijos rojos a negros.
fn flip_colors(node: &mut RedBlackNode) {
    node.color = opposite(node.color);
    if let Some(left) = node.left.as_deref_mut() {
        left.color = opposite(left.color);
    }
    if let Some(right) = node.right.as_deref_mut() {
        right.color = opposite(right.color);
    }
}

// Emisión in-order con `push` (O(1) amortizado), sin concatenar listas.
fn append_in_order(node: Option<&RedBlackNode>, result: &mut Vec<i32>) {
    let Some(node) = node else {
        return;
    };
    append_in_order(node.left.as_deref(), result);
    for _ in 0..node.count {
        result.push(node.key);
    }
    append_in_order(node.right.as_deref(), result);
}
