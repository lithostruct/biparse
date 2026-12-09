use std::{fmt::Debug, hash::Hash, ops::Range};

use derive_more::{Deref, DerefMut, Into};

use crate::cst::path::CstPath;

/// Association table between an `Id` type and paths to a coupled green forest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Into, Deref, DerefMut)]
pub(super) struct AssociationTable<Id>
where
    Id: Eq + Hash,
{
    #[into]
    pub(super) inner: im::HashMap<Id, CstPath>,
}
impl<Id> Default for AssociationTable<Id>
where
    Id: Eq + Hash,
{
    fn default() -> Self {
        AssociationTable::new()
    }
}
impl<Id> AssociationTable<Id>
where
    Id: Eq + Hash,
{
    /// Creates an empty association table.
    pub fn new() -> Self {
        AssociationTable {
            inner: im::HashMap::new(),
        }
    }

    /// Immutably borrows the inner [`im::HashMap`].
    pub const fn inner(&self) -> &im::HashMap<Id, CstPath> {
        &self.inner
    }
    /// Converts self into the inner [`im::HashMap`].
    pub fn into_inner(self) -> im::HashMap<Id, CstPath> {
        self.inner
    }
}

impl<Id> AssociationTable<Id>
where
    Id: Debug + Clone + Eq + Hash,
{
    /// Associatively merges with `self` as the left-hand-side, and a given right-hand-side.
    ///
    /// # Panics
    ///
    /// Panics if the [`IdSupply`](crate::cst::supply::IdSupply) protocol is violated,
    /// such that there exists overlapping entries in both origin tables.
    pub fn merge_with(self, mut rhs: Self, left_width: usize) -> Self {
        rhs.inner
            .iter_mut()
            .map(|(_, path)| {
                path.shift_left_mut(left_width);
            })
            .for_each(drop);
        let right_pair = rhs.inner;
        let left_pair = self.inner;
        let merged = left_pair.union_with_key(right_pair, |key, _, _| {
            panic!("Non-unique key {key:?} found in merge operation!")
        });
        AssociationTable { inner: merged }
    }
    /// Updates all paths to be prepended by a new parent, which takes the given range as children.
    /// Excluded items will remain as siblings to the new node produced.
    ///
    /// If `range.start > range.end`, returns `self` as-is.
    /// `range.start == range.end` instead inserts a node with no children.
    pub fn with_new_parent(self, range: Range<usize>) -> Self {
        let Range { start, end } = range;
        if start > end {
            return self;
        };
        AssociationTable {
            inner: self
                .inner
                .into_iter()
                .map(|(key, path)| {
                    let head = path.as_parts().0;
                    let new_path = if head < start {
                        // Unchanged.
                        path
                    } else if head < end {
                        // Subtract head, then prepend.
                        let (head, rest) = path.into_parts();
                        CstPath::from_parts(head - start, rest).with_new_parent(start)
                    } else {
                        // Reposition head.
                        let (head, rest) = path.into_parts();
                        CstPath::from_parts(head - end + start + 1, rest)
                    };
                    (key, new_path)
                })
                .collect(),
        }
    }
}

/// Diagnostics table between an `Id` type and paths to a coupled green forest, along with the relevant error type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Into, Deref, DerefMut)]
pub(super) struct DiagnosticsTable<Id, E>
where
    Id: Eq + Hash,
{
    #[into]
    inner: im::HashMap<Id, (E, CstPath)>,
}
impl<Id, E> Default for DiagnosticsTable<Id, E>
where
    Id: Eq + Hash,
{
    fn default() -> Self {
        DiagnosticsTable::new()
    }
}
impl<Id, E> DiagnosticsTable<Id, E>
where
    Id: Eq + Hash,
{
    /// Creates an empty association table.
    pub fn new() -> Self {
        DiagnosticsTable {
            inner: im::HashMap::new(),
        }
    }

    /// Immutably borrows the inner [`im::HashMap`].
    pub const fn inner(&self) -> &im::HashMap<Id, (E, CstPath)> {
        &self.inner
    }
    /// Converts self into the inner [`im::HashMap`].
    pub fn into_inner(self) -> im::HashMap<Id, (E, CstPath)> {
        self.inner
    }
}

impl<Id, E> DiagnosticsTable<Id, E>
where
    Id: Debug + Clone + Eq + Hash,
    E: Clone,
{
    /// Associatively merges with `self` as the left-hand-side, and a given right-hand-side.
    ///
    /// # Panics
    ///
    /// Panics if the [`IdSupply`](crate::cst::supply::IdSupply) protocol is violated,
    /// such that there exists overlapping entries in both origin tables.
    pub fn merge_with(self, mut rhs: Self, left_width: usize) -> Self {
        rhs.inner
            .iter_mut()
            .map(|(_, path)| {
                path.1.shift_left_mut(left_width);
            })
            .for_each(drop);
        let right_pair = rhs.inner;
        let left_pair = self.inner;
        let merged = left_pair.union_with_key(right_pair, |key, _, _| {
            panic!("Non-unique key {key:?} found in merge operation!")
        });
        DiagnosticsTable { inner: merged }
    }
    /// Updates all paths to be prepended by a new parent, which takes the given range as children.
    /// Excluded items will remain as siblings to the new node produced.
    ///
    /// If `range.start > range.end`, returns `self` as-is.
    /// `range.start == range.end` instead inserts a node with no children.
    pub fn with_new_parent(self, range: Range<usize>) -> Self {
        let Range { start, end } = range;
        if start > end {
            return self;
        };
        DiagnosticsTable {
            inner: self
                .inner
                .into_iter()
                .map(|(key, (error, path))| {
                    let head = path.as_parts().0;
                    let new_path = if head < start {
                        // Unchanged.
                        path
                    } else if head < end {
                        // Subtract head, then prepend.
                        let (head, rest) = path.into_parts();
                        CstPath::from_parts(head - start, rest).with_new_parent(start)
                    } else {
                        // Reposition head.
                        let (head, rest) = path.into_parts();
                        CstPath::from_parts(head - end + start + 1, rest)
                    };
                    (key, (error, new_path))
                })
                .collect(),
        }
    }
}
