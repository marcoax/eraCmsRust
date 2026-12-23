use std::collections::HashMap;

use serde::Serialize;

use super::fields::FieldKind;

/// An entry of the parent tree: `value: None` is the empty entry that puts the record at the root.
#[derive(Debug, Clone, Serialize)]
pub struct TreeOption {
    pub value: Option<u64>,
    pub label: String,
    pub disabled: bool,
}

/// A record as the parent tree places it.
pub struct TreeNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub sort: i32,
    pub title: String,
}

/// The parent tree of a section's records, as eraCms PHP `AdminTree`: the empty root entry, then each record followed by
/// its children by sort, indented by level.
///
/// The `record` being edited and its descendants stay listed but disabled, so that no cycle can be picked.
pub fn parent_tree(mut nodes: Vec<TreeNode>, record: Option<u64>) -> FieldKind {
    nodes.sort_by_key(|node| (node.sort, node.id));
    let mut children: HashMap<Option<u64>, Vec<&TreeNode>> = HashMap::new();
    for node in &nodes {
        children.entry(node.parent_id).or_default().push(node);
    }

    let mut options = vec![TreeOption {
        value: None,
        label: String::new(),
        disabled: false,
    }];
    // Iterative, so that a deep hierarchy cannot overflow the stack.
    let mut pending: Vec<(&TreeNode, usize, bool)> = children
        .get(&None)
        .into_iter()
        .flatten()
        .rev()
        .map(|node| (*node, 1, false))
        .collect();
    while let Some((node, level, disabled)) = pending.pop() {
        let disabled = disabled || record == Some(node.id);
        options.push(TreeOption {
            value: Some(node.id),
            label: format!("{}{}", tree_separator(level), node.title),
            disabled,
        });
        pending.extend(
            children
                .get(&Some(node.id))
                .into_iter()
                .flatten()
                .rev()
                .map(|child| (*child, level + 1, disabled)),
        );
    }

    FieldKind::ParentTree { options }
}

/// Deeper levels share the deepest indent, so a long chain cannot make the labels grow quadratically.
const MAX_INDENT_LEVEL: usize = 20;

/// `AdminTree::createSeparator`: nothing for a root, then a bar and two underscores per level.
fn tree_separator(level: usize) -> String {
    if level > 1 {
        format!("|{}", "__".repeat(level.min(MAX_INDENT_LEVEL)))
    } else {
        String::new()
    }
}

/// `parent_id` and every record above it, nearest first, where `parent_of` reads the parent of one record. A record may
/// not sit under a parent whose ancestors include it.
pub async fn ancestors_from<F, P>(parent_id: Option<u64>, parent_of: F) -> laravel::Result<Vec<u64>>
where
    F: Fn(u64) -> P,
    P: Future<Output = laravel::Result<Option<u64>>>,
{
    let mut ancestors = Vec::new();
    let mut next = parent_id;

    // A cycle already in the data must end the walk, not loop forever.
    while let Some(id) = next.filter(|id| !ancestors.contains(id)) {
        ancestors.push(id);
        next = parent_of(id).await?;
    }

    Ok(ancestors)
}
