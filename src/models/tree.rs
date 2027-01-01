//! Records that nest under a parent of their own kind.

use std::collections::{HashMap, HashSet};
use std::future::Future;

use laravel::db::{self, Builder, Selection};
use laravel::model::{Column, Model};
use laravel::validation::InvalidInput;

use super::{HasTranslations, Translation, TreeBuilder};
use crate::config::website_locales::WebsiteLocales;

/// A record that may sit under another of the same kind, with what the caller wants to know about it.
#[derive(Debug, Clone)]
pub struct TreeNode<T> {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub data: T,
}

/// What `traverse` does with a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Traversal {
    /// Emits the node and visits its children.
    Include,
    /// Leaves out the node and its whole subtree.
    SkipBranch,
    /// Leaves out the node and visits its children under the nearest emitted ancestor.
    PromoteChildren,
}

/// A node `traverse` emitted.
pub struct Placed<'a, T> {
    pub node: &'a TreeNode<T>,
    /// The nearest emitted ancestor.
    pub parent_id: Option<u64>,
    /// Counted from 1 among the emitted ancestors.
    pub level: usize,
    /// No chain of parents leads from the node to a root: it is in a cycle, under one, or under a missing parent.
    pub corrupt: bool,
}

/// Every node `decide` keeps, each before its children, siblings in the order of `nodes`. The sound trees come first,
/// then the corrupt ones. `max_depth` counts the levels of the stored hierarchy, whatever `decide` leaves out. Each
/// node is visited once, without recursion.
pub fn traverse<T>(
    nodes: &[TreeNode<T>],
    max_depth: Option<usize>,
    mut decide: impl FnMut(&TreeNode<T>) -> Traversal,
) -> Vec<Placed<'_, T>> {
    let by_id: HashMap<u64, &TreeNode<T>> = nodes.iter().map(|node| (node.id, node)).collect();
    let children = children_by_parent(nodes.iter().map(|node| (node.id, node.parent_id)));
    let mut visited = HashSet::new();
    let mut placed = Vec::new();
    let mut walk = |start: &TreeNode<T>, corrupt: bool, visited: &mut HashSet<u64>| {
        let mut pending = vec![(start.id, None, 1, 1)];
        while let Some((id, parent_id, level, depth)) = pending.pop() {
            if max_depth.is_some_and(|max| depth > max) || !visited.insert(id) {
                continue;
            }
            let node = by_id[&id];
            let below = match decide(node) {
                Traversal::Include => {
                    placed.push(Placed {
                        node,
                        parent_id,
                        level,
                        corrupt,
                    });
                    (Some(id), level + 1)
                }
                Traversal::PromoteChildren => (parent_id, level),
                Traversal::SkipBranch => continue,
            };
            let under = children.get(&Some(id)).into_iter().flatten().rev();
            pending.extend(under.map(|child| (*child, below.0, below.1, depth + 1)));
        }
    };

    for node in nodes.iter().filter(|node| node.parent_id.is_none()) {
        walk(node, false, &mut visited);
    }

    // What no root reaches. Each of these is walked from the top of its chain, so that a parent still comes first.
    let mut sound = HashSet::new();
    let mut pending: Vec<u64> = children.get(&None).cloned().unwrap_or_default();
    while let Some(id) = pending.pop() {
        if sound.insert(id) {
            pending.extend(children.get(&Some(id)).into_iter().flatten());
        }
    }
    let mut climbed = HashSet::new();
    for node in nodes.iter().filter(|node| !sound.contains(&node.id)) {
        if visited.contains(&node.id) {
            continue;
        }
        let mut top = node;
        climbed.clear();
        while climbed.insert(top.id) {
            match top.parent_id.and_then(|id| by_id.get(&id)) {
                Some(parent) => top = parent,
                None => break,
            }
        }
        walk(top, true, &mut visited);
    }

    placed
}

fn children_by_parent(links: impl Iterator<Item = (u64, Option<u64>)>) -> HashMap<Option<u64>, Vec<u64>> {
    let mut children: HashMap<Option<u64>, Vec<u64>> = HashMap::new();
    for (id, parent_id) in links {
        children.entry(parent_id).or_default().push(id);
    }
    children
}

/// Every record below `id` in `links`, pairs of a record and its parent. A cycle through `id` does not list `id`.
pub fn descendants_of(links: impl Iterator<Item = (u64, Option<u64>)>, id: u64) -> HashSet<u64> {
    let children = children_by_parent(links);
    let mut found = HashSet::new();
    let mut pending = vec![id];
    while let Some(parent) = pending.pop() {
        for child in children.get(&Some(parent)).into_iter().flatten() {
            if *child != id && found.insert(*child) {
                pending.push(*child);
            }
        }
    }
    found
}

/// `parent_id` and every record above it, nearest first, where `parent_of` reads the parent of one record. A record may
/// not sit under a parent whose ancestors include it.
pub async fn ancestors_from<F, P>(parent_id: Option<u64>, parent_of: F) -> laravel::Result<Vec<u64>>
where
    F: Fn(u64) -> P,
    P: Future<Output = laravel::Result<Option<u64>>>,
{
    let mut ancestors = Vec::new();
    let mut seen = HashSet::new();
    let mut next = parent_id;

    // A cycle already in the data must end the walk, not loop forever.
    while let Some(id) = next.filter(|id| seen.insert(*id)) {
        ancestors.push(id);
        next = parent_of(id).await?;
    }

    Ok(ancestors)
}

/// A record with a nullable `parent_id` into its own table. The `parent` and `children` relations stay on the model.
pub trait HasTree: Model {
    /// The validation message for a parent that does not exist.
    const MISSING_PARENT: &'static str;
    /// The validation message for a parent that is the record itself or one of its descendants.
    const PARENT_CYCLE: &'static str;

    fn id_column() -> Column<Self, u64>;

    fn parent_column() -> Column<Self, Option<u64>>;

    fn node_id(&self) -> u64;

    /// The model's `query()`.
    fn tree_query() -> Builder<Self>;

    /// The column of the sort position that orders siblings, a missing one first, then id. `None` for a model without
    /// one, whose siblings stay in the order they are read in. The column must decode as `Option<i32>`.
    fn sort_position() -> Option<Selection> {
        None
    }

    /// Each record with its parent.
    fn parent_links() -> impl Future<Output = laravel::Result<HashMap<u64, Option<u64>>>> + Send {
        let query = db::table(Self::META.table).select((Self::id_column(), Self::parent_column()));
        async move { Ok(query.get::<(u64, Option<u64>)>().await?.into_iter().collect()) }
    }

    /// Nearest first.
    fn ancestor_ids(id: u64) -> impl Future<Output = laravel::Result<Vec<u64>>> + Send {
        async move {
            let links = Self::parent_links().await?;
            ancestors_from(links.get(&id).copied().flatten(), parent_lookup(&links)).await
        }
    }

    fn descendant_ids(id: u64) -> impl Future<Output = laravel::Result<HashSet<u64>>> + Send {
        async move { Ok(descendants_of(Self::parent_links().await?.into_iter(), id)) }
    }

    fn has_children(&self) -> impl Future<Output = laravel::Result<bool>> + Send {
        let children = Self::tree_query().children_of(self.node_id());
        async move { children.exists().await }
    }

    /// Refuses, on `parent_id`, a parent that does not exist, and one that would put `record` under itself. The caller
    /// holds the write lock of the table, so that the hierarchy stays as read until the save ends.
    fn reject_invalid_parent(
        record: Option<u64>,
        parent_id: Option<u64>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            let Some(parent_id) = parent_id else {
                return Ok(());
            };
            let rejected = |message| Err(InvalidInput::new().with("parent_id", message).into());
            let links = Self::parent_links().await?;
            if !links.contains_key(&parent_id) {
                return rejected(Self::MISSING_PARENT);
            }
            let chain = ancestors_from(Some(parent_id), parent_lookup(&links)).await?;
            if record.is_some_and(|record| chain.contains(&record)) {
                return rejected(Self::PARENT_CYCLE);
            }

            Ok(())
        }
    }
}

fn parent_lookup(
    links: &HashMap<u64, Option<u64>>,
) -> impl Fn(u64) -> std::future::Ready<laravel::Result<Option<u64>>> + '_ {
    |id| std::future::ready(Ok(links.get(&id).copied().flatten()))
}

/// What `title_nodes` knows about a record.
#[derive(Debug, Clone, Default)]
pub struct NodeTitle {
    /// `None` without a Primary Locale translation.
    pub title: Option<String>,
    /// Orders siblings: the sort position, then the id. `None` keeps them in the order of the nodes.
    pub sibling_key: Option<(Option<i32>, u64)>,
}

/// Every record with its Primary Locale title, read with one query, by title then id. The database decides where the
/// records without a title go.
pub async fn title_nodes<T: HasTree + HasTranslations>() -> laravel::Result<Vec<TreeNode<NodeTitle>>> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let query = || {
        T::tree_query()
            .left_join(T::Translation::META.table, T::translation_link(&locales.primary))
            .select_column(T::id_column())
            .order_by(T::Translation::title_column())
            .order_by(T::id_column())
    };
    type TitleRow = (u64, Option<u64>, Option<i32>, Option<String>);
    let nodes = match T::sort_position() {
        Some(position) => {
            let rows: Vec<TitleRow> = query()
                .select((
                    T::id_column(),
                    T::parent_column(),
                    position,
                    T::Translation::title_column(),
                ))
                .get()
                .await?;
            rows.into_iter()
                .map(|(id, parent_id, position, title)| TreeNode {
                    id,
                    parent_id,
                    data: NodeTitle {
                        title,
                        sibling_key: Some((position, id)),
                    },
                })
                .collect()
        }
        None => {
            let rows: Vec<(u64, Option<u64>, Option<String>)> = query()
                .select((T::id_column(), T::parent_column(), T::Translation::title_column()))
                .get()
                .await?;
            rows.into_iter()
                .map(|(id, parent_id, title)| TreeNode {
                    id,
                    parent_id,
                    data: NodeTitle {
                        title,
                        sibling_key: None,
                    },
                })
                .collect()
        }
    };

    Ok(nodes)
}
