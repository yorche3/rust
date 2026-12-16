// Casos de prueba de la especificación 08_Efficient_Sort.md
//
// Mapa: ordenamiento (4 algoritmos x 11 casos de la tabla) -> propiedad y
// aislamiento -> ausencia -> heap (heap_build/sift_down) -> árbol rojo-negro
// (inspectores de solo lectura; las invariantes se comprueban aquí, en `tests/`).
//
// Adecuaciones: `absent` se representa con `Option::None` (la entrada es
// `Option<&[i32]>`/`Option<&mut [i32]>`), que distingue `absent` de `present([])`.
// Quick/heap ordenan in-place y devuelven el mismo slice (se comprueba la
// identidad por puntero); merge/rojo-negro devuelven un `Vec` nuevo.

use efficient_sort::efficient_sort::{
    RedBlackNode, RedBlackTree, heap_build, heap_sort, merge_sort, quick_sort, rb_count, rb_empty,
    rb_insert, rb_is_red, rb_key, rb_left, rb_right, rb_root, rb_to_sequence, red_black_tree_sort,
    sift_down,
};

fn present<T>(value: Option<T>, name: &str, case: &str) -> T {
    assert!(
        value.is_some(),
        "{name} should return present in case {case}"
    );
    value.unwrap()
}

type SortCase = (&'static str, Vec<(Vec<i32>, Vec<i32>)>);

fn sort_cases() -> Vec<SortCase> {
    vec![
        (
            "unordered sequence",
            vec![(vec![12, 11, 13, 5, 6, 7], vec![5, 6, 7, 11, 12, 13])],
        ),
        (
            "sequence with duplicates",
            vec![(vec![4, 10, 3, 5, 1, 4], vec![1, 3, 4, 4, 5, 10])],
        ),
        ("all equal", vec![(vec![5, 5, 5], vec![5, 5, 5])]),
        (
            "ascending",
            vec![(vec![1, 2, 3, 4, 5], vec![1, 2, 3, 4, 5])],
        ),
        (
            "reverse-ordered sequence",
            vec![(vec![9, 8, 7, 6, 5, 4], vec![4, 5, 6, 7, 8, 9])],
        ),
        (
            "odd and even sized sequences",
            vec![
                (vec![3, 1, 2], vec![1, 2, 3]),
                (vec![4, 2, 1, 3], vec![1, 2, 3, 4]),
            ],
        ),
        (
            "sequence with negatives",
            vec![(vec![0, -5, 7, -2, 3], vec![-5, -2, 0, 3, 7])],
        ),
        (
            "two elements",
            vec![
                (vec![2, 1], vec![1, 2]),
                (vec![1, 2], vec![1, 2]),
                (vec![1, 1], vec![1, 1]),
            ],
        ),
        (
            "repeated negatives",
            vec![(vec![-1, 0, -1], vec![-1, -1, 0])],
        ),
        (
            "single element and empty",
            vec![(vec![1], vec![1]), (vec![], vec![])],
        ),
    ]
}

fn in_place_sorts() -> Vec<(&'static str, fn(Option<&mut [i32]>) -> Option<&mut [i32]>)> {
    vec![("quick_sort", quick_sort), ("heap_sort", heap_sort)]
}

fn copy_sorts() -> Vec<(&'static str, fn(Option<&[i32]>) -> Option<Vec<i32>>)> {
    vec![
        ("merge_sort", merge_sort),
        ("red_black_tree_sort", red_black_tree_sort),
    ]
}

fn run_in_place_cases(name: &str, sort: fn(Option<&mut [i32]>) -> Option<&mut [i32]>) {
    for (case, pairs) in sort_cases() {
        for (standard_input, standard_output) in pairs {
            let mut input = standard_input.clone();
            let ptr = input.as_ptr();
            let len = input.len();
            let result = sort(Some(input.as_mut_slice()));
            let out = present(result, name, case);
            assert_eq!(
                ptr,
                out.as_ptr(),
                "{name} should return the same sequence in case {case}"
            );
            assert_eq!(
                len,
                out.len(),
                "{name} should keep the length in case {case}"
            );
            assert_eq!(
                standard_output.as_slice(),
                &*out,
                "{name} should sort the sequence in case {case}"
            );
            assert_eq!(
                standard_output, input,
                "{name} should leave the input sorted in place in case {case}"
            );
        }
    }
}

fn run_copy_cases(name: &str, sort: fn(Option<&[i32]>) -> Option<Vec<i32>>) {
    for (case, pairs) in sort_cases() {
        for (standard_input, standard_output) in pairs {
            let input = standard_input.clone();
            let out = present(sort(Some(input.as_slice())), name, case);
            assert_eq!(
                standard_output, out,
                "{name} should return the sorted sequence in case {case}"
            );
            assert_eq!(
                standard_input, input,
                "{name} should not modify the input in case {case}"
            );
            // Un `Vec` vacío no asigna memoria: todos comparten el puntero
            // colgante `align_of::<i32>()` (0x4), así que la identidad física
            // del contenedor vacío no es observable y la especificación admite
            // compartir los valores vacíos.
            if !input.is_empty() {
                assert_ne!(
                    input.as_ptr(),
                    out.as_ptr(),
                    "{name} should return a new container in case {case}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Ordenamiento y propiedad
// ---------------------------------------------------------------------------

#[test]
fn quick_sort_cases() {
    run_in_place_cases("quick_sort", quick_sort);
}

#[test]
fn heap_sort_cases() {
    run_in_place_cases("heap_sort", heap_sort);
}

#[test]
fn merge_sort_cases() {
    run_copy_cases("merge_sort", merge_sort);
}

#[test]
fn red_black_tree_sort_cases() {
    run_copy_cases("red_black_tree_sort", red_black_tree_sort);
}

#[test]
fn sorts_preserve_frequencies() {
    let standard_input = vec![7, -3, 7, 0, -3, 7, 2, 2, -1, 0];
    let mut expected = standard_input.clone();
    expected.sort();
    for (name, sort) in in_place_sorts() {
        let mut input = standard_input.clone();
        let out = present(sort(Some(input.as_mut_slice())), name, "frequencies");
        assert_eq!(
            expected.as_slice(),
            &*out,
            "{name} should keep every value with its frequency"
        );
    }
    for (name, sort) in copy_sorts() {
        let out = present(sort(Some(standard_input.as_slice())), name, "frequencies");
        assert_eq!(
            expected, out,
            "{name} should keep every value with its frequency"
        );
    }
}

// ---------------------------------------------------------------------------
// Ausencia
// ---------------------------------------------------------------------------

#[test]
fn absent_input_is_absent_output() {
    for (name, sort) in in_place_sorts() {
        assert!(
            sort(None).is_none(),
            "{name} should return absent for absent input"
        );
    }
    for (name, sort) in copy_sorts() {
        assert!(
            sort(None).is_none(),
            "{name} should return absent for absent input"
        );
    }
}

#[test]
fn absent_is_distinct_from_empty_zero_and_minus_one() {
    for standard_input in [vec![], vec![0], vec![-1]] {
        for (name, sort) in in_place_sorts() {
            let mut input = standard_input.clone();
            let out = sort(Some(input.as_mut_slice()));
            assert_eq!(
                Some(standard_input.as_slice()),
                out.as_deref(),
                "{name} should return present {standard_input:?}, not absent"
            );
        }
        for (name, sort) in copy_sorts() {
            assert_eq!(
                Some(standard_input.clone()),
                sort(Some(standard_input.as_slice())),
                "{name} should return present {standard_input:?}, not absent"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Heap
// ---------------------------------------------------------------------------

fn assert_max_heap(arr: &[i32], n: usize, context: &str) {
    for parent in 0..n {
        for child in [2 * parent + 1, 2 * parent + 2] {
            if child < n {
                assert!(
                    arr[parent] >= arr[child],
                    "heap should keep parent >= children at {parent}/{child} {context}: {arr:?}"
                );
            }
        }
    }
}

fn assert_sorted_suffix(arr: &[i32], n: usize, context: &str) {
    assert!(
        arr[n..].windows(2).all(|w| w[0] <= w[1]),
        "heap suffix should be sorted {context}: {arr:?}"
    );
    if n > 0 && n < arr.len() {
        let max_prefix = arr[..n].iter().max().unwrap();
        assert!(
            *max_prefix <= arr[n],
            "heap prefix should be <= suffix {context}: {arr:?}"
        );
    }
}

fn sorted_copy(arr: &[i32]) -> Vec<i32> {
    let mut copy = arr.to_vec();
    copy.sort();
    copy
}

#[test]
fn heap_build_makes_max_heap() {
    // Tamaños pares e impares: el par tiene un nodo con solo hijo izquierdo.
    let fixtures: Vec<Vec<i32>> = vec![
        vec![12, 11, 13, 5, 6, 7],
        vec![3, 1, 2],
        vec![4, 2, 1, 3],
        vec![1, 2, 3, 4, 5],
        vec![9, 8, 7, 6, 5, 4],
        vec![0, -5, 7, -2, 3],
        vec![5, 5, 5],
        vec![-1, 0, -1],
        vec![2, 1],
        vec![1],
        vec![],
    ];
    for standard_input in fixtures {
        let mut arr = standard_input.clone();
        heap_build(&mut arr);
        let context = format!("after build of {standard_input:?}");
        assert_max_heap(&arr, arr.len(), &context);
        assert_eq!(
            sorted_copy(&standard_input),
            sorted_copy(&arr),
            "heap_build should keep the same values {context}"
        );
    }
}

#[test]
fn heap_extraction_keeps_invariants() {
    let fixtures: Vec<Vec<i32>> = vec![
        vec![12, 11, 13, 5, 6, 7],
        vec![4, 10, 3, 5, 1, 4],
        vec![0, -5, 7, -2, 3],
        vec![4, 2, 1, 3],
        vec![-1, 0, -1],
    ];
    for standard_input in fixtures {
        let mut arr = standard_input.clone();
        heap_build(&mut arr);
        for active in (1..arr.len()).rev() {
            arr.swap(0, active);
            let ok = sift_down(&mut arr, active, 0).is_some();
            let context = format!("after extraction to {active} of {standard_input:?}");
            assert!(ok, "sift_down should accept a valid call {context}");
            assert_max_heap(&arr, active, &context);
            assert_sorted_suffix(&arr, active, &context);
        }
        assert_eq!(
            sorted_copy(&standard_input),
            arr,
            "heap extraction should leave the sequence sorted for {standard_input:?}"
        );
    }
}

#[test]
fn sift_down_restores_heap_from_root() {
    let mut arr = vec![1, 9, 8, 5, 6, 7];
    assert!(
        sift_down(&mut arr, 6, 0).is_some(),
        "sift_down should accept a valid call"
    );
    assert_max_heap(&arr, 6, "after sift_down at root");
    assert_eq!(
        vec![1, 5, 6, 7, 8, 9],
        sorted_copy(&arr),
        "sift_down should keep the same values"
    );
}

#[test]
fn sift_down_invalid_calls_are_absent_without_mutation() {
    let standard_input = vec![9, 8, 7, 6];
    for (case, n, root) in [
        ("root equal to n", 2usize, 2usize),
        ("root beyond n", 2, 3),
        ("n beyond size", 5, 0),
        ("n zero", 0, 0),
    ] {
        let mut arr = standard_input.clone();
        assert!(
            sift_down(&mut arr, n, root).is_none(),
            "sift_down should return absent for {case}"
        );
        assert_eq!(
            standard_input, arr,
            "sift_down should not mutate before returning absent for {case}"
        );
    }
}

// ---------------------------------------------------------------------------
// Árbol rojo-negro (LLRB)
// ---------------------------------------------------------------------------

struct Check {
    black_height: usize,
    count_sum: usize,
}

fn check_node(
    node: Option<&RedBlackNode>,
    lo: Option<i32>,
    hi: Option<i32>,
    parent_red: bool,
    context: &str,
) -> Check {
    let Some(node) = node else {
        return Check {
            black_height: 1,
            count_sum: 0,
        };
    };
    let key = rb_key(node);
    if let Some(lo) = lo {
        assert!(
            key > lo,
            "tree should keep BST order ({key} > {lo}) {context}"
        );
    }
    if let Some(hi) = hi {
        assert!(
            key < hi,
            "tree should keep BST order ({key} < {hi}) {context}"
        );
    }
    let red = rb_is_red(node);
    assert!(
        !(red && parent_red),
        "tree should have no red-red link at {key} {context}"
    );
    assert!(
        !rb_right(node).is_some_and(rb_is_red),
        "tree should have no red right link at {key} {context}"
    );
    assert!(
        rb_count(node) > 0,
        "tree should have positive count at {key} {context}"
    );
    let left = check_node(rb_left(node), lo, Some(key), red, context);
    let right = check_node(rb_right(node), Some(key), hi, red, context);
    assert_eq!(
        left.black_height, right.black_height,
        "tree should have equal black height at {key} {context}"
    );
    Check {
        black_height: left.black_height + usize::from(!red),
        count_sum: left.count_sum + right.count_sum + rb_count(node),
    }
}

fn assert_tree_invariants(tree: &RedBlackTree, inserted: usize, context: &str) {
    let root = rb_root(tree);
    if let Some(root) = root {
        assert!(!rb_is_red(root), "tree should have a black root {context}");
    }
    let check = check_node(root, None, None, false, context);
    assert_eq!(
        inserted, check.count_sum,
        "tree counts should sum to the insertions {context}"
    );
}

fn run_tree_case(name: &str, values: &[i32]) {
    let mut tree = rb_empty();
    assert_tree_invariants(&tree, 0, &format!("for empty tree in case {name}"));
    for (i, value) in values.iter().enumerate() {
        rb_insert(&mut tree, *value);
        assert_tree_invariants(
            &tree,
            i + 1,
            &format!("after inserting {value} in case {name}"),
        );
    }
    assert_eq!(
        sorted_copy(values),
        rb_to_sequence(&tree),
        "tree in-order should be the sorted sequence in case {name}"
    );
}

#[test]
fn tree_left_rotation() {
    run_tree_case("[1, 2]", &[1, 2]);
}

#[test]
fn tree_right_rotation_and_colors() {
    run_tree_case("[3, 2, 1]", &[3, 2, 1]);
}

#[test]
fn tree_combined_rotations() {
    run_tree_case("[3, 1, 2]", &[3, 1, 2]);
}

#[test]
fn tree_propagation_ascending() {
    run_tree_case("[1..7]", &[1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn tree_propagation_descending() {
    run_tree_case("[7..1]", &[7, 6, 5, 4, 3, 2, 1]);
}

#[test]
fn tree_counts_for_duplicates() {
    run_tree_case("[2, 2, 1, 3, 2]", &[2, 2, 1, 3, 2]);
    let mut tree = rb_empty();
    for value in [2, 2, 1, 3, 2] {
        rb_insert(&mut tree, value);
    }
    let root = present(rb_root(&tree), "tree", "duplicates");
    let mut counts = Vec::new();
    fn collect(node: Option<&RedBlackNode>, out: &mut Vec<(i32, usize)>) {
        if let Some(node) = node {
            collect(rb_left(node), out);
            out.push((rb_key(node), rb_count(node)));
            collect(rb_right(node), out);
        }
    }
    collect(Some(root), &mut counts);
    assert_eq!(
        vec![(1, 1), (2, 3), (3, 1)],
        counts,
        "tree should create one node per distinct key with its multiplicity"
    );
}

#[test]
fn tree_empty_has_no_root() {
    let tree = rb_empty();
    assert!(rb_root(&tree).is_none(), "empty tree should have no root");
    assert!(
        rb_to_sequence(&tree).is_empty(),
        "empty tree should emit an empty sequence"
    );
}
