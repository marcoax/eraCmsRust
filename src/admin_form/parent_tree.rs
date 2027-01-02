use std::collections::HashSet;

use serde::Serialize;

use super::fields::{FieldKind, RelationOption};
use crate::admin_locales::admin_label;
use crate::models::{HasTranslations, HasTree, NodeTitle, Traversal, TreeNode, descendants_of, title_nodes, traverse};

/// An entry of the parent tree: `value: None` is the empty entry that puts the record at the root.
#[derive(Debug, Clone, Serialize)]
pub struct TreeOption {
    pub value: Option<u64>,
    pub label: String,
    pub disabled: bool,
}

impl FieldKind {
    /// The parent tree of every record of `T`, read with one query. `current` is the record being edited.
    pub async fn tree<T: HasTree + HasTranslations>(current: Option<u64>) -> laravel::Result<Self> {
        Ok(parent_tree(&title_nodes::<T>().await?, current))
    }
}

/// The parent tree of nodes already read: the empty root entry, then each node followed by its children by
/// `sibling_key`, indented by level. A node that no chain of parents links to a root is marked as such.
///
/// The `current` record and its descendants stay listed but disabled, so that no cycle can be picked.
pub fn parent_tree(nodes: &[TreeNode<NodeTitle>], current: Option<u64>) -> FieldKind {
    parent_tree_with(nodes, current, HashSet::new())
}

pub(crate) fn parent_tree_with(
    nodes: &[TreeNode<NodeTitle>],
    current: Option<u64>,
    mut disabled: HashSet<u64>,
) -> FieldKind {
    disabled.extend(current.map_or_else(HashSet::new, |id| {
        descendants_of(nodes.iter().map(|node| (node.id, node.parent_id)), id)
    }));
    disabled.extend(current);

    let root = TreeOption {
        value: None,
        label: String::new(),
        disabled: false,
    };
    let mut ordered = nodes.to_vec();
    ordered.sort_by_key(|node| node.data.sibling_key);
    let entries = traverse(&ordered, None, |_| Traversal::Include)
        .into_iter()
        .map(|placed| {
            let node = placed.node;
            let mut label = format!("{}{}", tree_separator(placed.level), node_title(node));
            if placed.corrupt {
                label = format!("{label} ({})", server_label("brokenParent", "broken parent link"));
            }
            TreeOption {
                value: Some(node.id),
                label,
                disabled: disabled.contains(&node.id),
            }
        });

    FieldKind::ParentTree {
        options: std::iter::once(root).chain(entries).collect(),
    }
}

/// The same nodes as flat relation options, in the order of `nodes`, the untitled ones last.
pub fn flat_options(nodes: &[TreeNode<NodeTitle>]) -> Vec<RelationOption> {
    let (titled, untitled): (Vec<_>, Vec<_>) = nodes.iter().partition(|node| title(node).is_some());

    titled
        .into_iter()
        .chain(untitled)
        .map(|node| RelationOption {
            value: node.id,
            label: node_title(node),
        })
        .collect()
}

fn title(node: &TreeNode<NodeTitle>) -> Option<&str> {
    node.data.title.as_deref().filter(|title| !title.trim().is_empty())
}

fn node_title(node: &TreeNode<NodeTitle>) -> String {
    match title(node) {
        Some(title) => title.to_owned(),
        None => server_label("untitledNode", "Untitled #{{id}}").replace("{{id}}", &node.id.to_string()),
    }
}

fn server_label(key: &str, fallback: &str) -> String {
    admin_label(&laravel::lang::locale(), "form", key, fallback).to_owned()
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
