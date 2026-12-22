use shared::tree::{TreeKind, TreeStage};

use super::{TreeModel, tree_spread};

/// A grown tree's crown reaches well past its trunk, a stump has none, and a
/// cleared place has nothing to darken the ground.
#[test]
fn crowns_grow_with_the_tree() {
    for kind in TreeKind::all() {
        let at = |stage| tree_spread(&TreeModel::Wild(kind, stage, 0));
        let (trunk, crown) = at(TreeStage::Grown).unwrap();
        assert!(trunk > 0.0 && crown > trunk * 2.0, "{kind:?}");
        let (thin, small) = at(TreeStage::Sapling).unwrap();
        assert!(thin < trunk && small < crown, "{kind:?}");
        assert_eq!(at(TreeStage::Stump).unwrap().1, 0.0);
        assert_eq!(at(TreeStage::Cleared), None);
    }
}
