use app::admin_form::{FieldKind, TreeNode, parent_tree};

#[test]
fn a_deep_parent_chain_builds_its_tree_with_a_bounded_indent() {
    let depth = 200_000u64;
    let nodes = (1..=depth)
        .map(|id| TreeNode {
            id,
            parent_id: (id > 1).then(|| id - 1),
            sort: 0,
            title: format!("A{id}"),
        })
        .collect();

    let FieldKind::ParentTree { options } = parent_tree(nodes, Some(2)) else {
        panic!("not a parent tree");
    };

    assert_eq!(options.len() as u64, depth + 1);
    assert_eq!(options[1].label, "A1");
    assert_eq!(options[2].label, "|____A2");
    assert!(!options[1].disabled);
    assert!(options[2].disabled && options[depth as usize].disabled);
    assert_eq!(options[depth as usize].label, format!("|{}A{depth}", "__".repeat(20)));
}
