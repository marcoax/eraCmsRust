use app::admin_form::{FieldKind, parent_tree};
use app::models::{Article, ArticleInput, Category, HasTree, Traversal, TreeBuilder, TreeNode, title_nodes, traverse};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn node(id: u64, parent_id: Option<u64>) -> TreeNode<()> {
    TreeNode {
        id,
        parent_id,
        data: (),
    }
}

/// Each emitted node as its id, visible parent, visible level and whether it is corrupt.
fn walked(
    nodes: &[TreeNode<()>],
    max_depth: Option<usize>,
    decide: impl Fn(u64) -> Traversal,
) -> Vec<(u64, Option<u64>, usize, bool)> {
    traverse(nodes, max_depth, |node| decide(node.id))
        .iter()
        .map(|placed| (placed.node.id, placed.parent_id, placed.level, placed.corrupt))
        .collect()
}

/// 1 holds 3 then 2, 3 holds 4; 5 is a second root.
fn forest() -> Vec<TreeNode<()>> {
    vec![
        node(4, Some(3)),
        node(1, None),
        node(3, Some(1)),
        node(2, Some(1)),
        node(5, None),
    ]
}

#[test]
fn traversal_keeps_the_input_order_of_siblings_and_applies_each_decision() {
    let on_three = |decision| move |id| if id == 3 { decision } else { Traversal::Include };

    assert_eq!(
        walked(&forest(), None, on_three(Traversal::Include)),
        [
            (1, None, 1, false),
            (3, Some(1), 2, false),
            (4, Some(3), 3, false),
            (2, Some(1), 2, false),
            (5, None, 1, false),
        ]
    );
    assert_eq!(
        walked(&forest(), None, on_three(Traversal::SkipBranch)),
        [(1, None, 1, false), (2, Some(1), 2, false), (5, None, 1, false)]
    );
    assert_eq!(
        walked(&forest(), None, on_three(Traversal::PromoteChildren)),
        [
            (1, None, 1, false),
            (4, Some(1), 2, false),
            (2, Some(1), 2, false),
            (5, None, 1, false),
        ]
    );
}

#[test]
fn the_depth_limit_counts_the_stored_levels_before_promotion() {
    let promote_three = |id| {
        if id == 3 {
            Traversal::PromoteChildren
        } else {
            Traversal::Include
        }
    };

    assert_eq!(
        walked(&forest(), Some(2), promote_three),
        [(1, None, 1, false), (2, Some(1), 2, false), (5, None, 1, false)]
    );
}

#[test]
fn cycles_and_orphans_end_and_are_marked_corrupt_after_the_sound_trees() {
    let nodes = [
        node(1, Some(2)),
        node(2, Some(1)),
        node(3, Some(2)),
        node(4, Some(99)),
        node(5, Some(4)),
        node(6, Some(6)),
        node(7, None),
    ];

    let found = walked(&nodes, None, |_| Traversal::Include);

    assert_eq!(found[0], (7, None, 1, false));
    assert!(found[1..].iter().all(|(.., corrupt)| *corrupt));
    let mut ids: Vec<u64> = found.iter().map(|(id, ..)| *id).collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7]);
}

async fn category(parent_id: Option<u64>, sort: Option<i32>, is_active: bool) -> laravel::Result<u64> {
    let category = create!(Category {
        parent_id: parent_id,
        sort: sort,
        is_active: is_active,
    })
    .await?;
    Ok(category.id)
}

#[laravel::test]
async fn categories_are_read_by_sort_with_a_missing_one_first_then_id_inactive_ones_included(
    _app: Application,
) -> laravel::Result<()> {
    let late = category(None, Some(2), true).await?;
    let first = category(None, Some(1), false).await?;
    let second = category(None, Some(1), true).await?;
    let unsorted = category(None, None, false).await?;

    let FieldKind::ParentTree { options } = parent_tree(&title_nodes::<Category>().await?, None) else {
        panic!("not a parent tree");
    };
    let ids: Vec<u64> = options.iter().filter_map(|option| option.value).collect();

    assert_eq!(ids, [unsorted, first, second, late]);
    Ok(())
}

#[laravel::test]
async fn the_tree_scopes_keep_the_filters_and_lookups_follow_the_links(_app: Application) -> laravel::Result<()> {
    let root = category(None, None, true).await?;
    let hidden = category(Some(root), None, false).await?;
    let shown = category(Some(root), None, true).await?;
    let leaf = category(Some(hidden), None, true).await?;

    let roots = Category::query()
        .filter(Category::is_active.eq(true))
        .roots()
        .pluck(Category::id)
        .await?;
    let active = Category::query()
        .filter(Category::is_active.eq(true))
        .children_of(root)
        .pluck(Category::id)
        .await?;

    assert_eq!(roots, [root]);
    assert_eq!(active, [shown]);
    assert_eq!(Category::ancestor_ids(leaf).await?, [hidden, root]);
    assert_eq!(Category::descendant_ids(root).await?, [hidden, shown, leaf].into());
    assert!(Category::find_or_fail(hidden).await?.has_children().await?);
    assert!(!Category::find_or_fail(leaf).await?.has_children().await?);
    Ok(())
}

#[laravel::test]
async fn lookups_end_on_a_cycle_already_stored(_app: Application) -> laravel::Result<()> {
    let first = Article::compose(ArticleInput::titled("First")).await?;
    let second = Article::compose(ArticleInput {
        parent_id: Some(first.id),
        ..ArticleInput::titled("Second")
    })
    .await?;
    let mut closing = Article::find_or_fail(first.id).await?;
    update!(closing {
        parent_id: Some(second.id)
    })
    .await?;

    assert_eq!(Article::ancestor_ids(first.id).await?, [second.id, first.id]);
    assert_eq!(Article::descendant_ids(first.id).await?, [second.id].into());
    assert_eq!(Article::find_or_fail(first.id).await?.parent_id, Some(second.id));
    Ok(())
}
