use std::{
    cmp::Ordering,
    fmt::Debug,
    hash::Hash,
    ops::{Bound, Range, RangeBounds},
};

use rowan::{GreenNode, Language, NodeOrToken, SyntaxKind, SyntaxNode};

use crate::{
    cst::{
        CstPath, Pathfind,
        association::{AssociationTable, DiagnosticsTable},
    },
    green::{GreenElement, GreenInterner},
    input::Input,
};

/// Normalizes the bounds provided, returning a start-inclusive, end-exclusive [`Range`].
///
/// If the bounds provided are such that `start > end`, returns [`Option::None`].
#[inline]
pub(crate) fn normalize_bounds(
    range: impl RangeBounds<usize>,
    container_width: usize,
) -> Result<Range<usize>, Range<usize>> {
    let start = match range.start_bound() {
        Bound::Included(start) => *start,
        Bound::Excluded(start) => start.saturating_add(1),
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(end) => end.saturating_add(1),
        Bound::Excluded(end) => *end,
        Bound::Unbounded => usize::MAX,
    }
    .min(container_width);

    if start <= end {
        Ok(start..end)
    } else {
        Err(start..end)
    }
}

/// The intermediate output of CST construction, representing a green CST forest
/// and its coupled associations and diagnostics.
///
/// Associations represent injective relationships between the AST and CST.
/// They are typically formed via [`Associate`](crate::combinator::Associate) combinators.
///
/// Diagnostics are formed from parser recovery operations from syntactically incorrect input,
/// typically via [`Recover`](crate::combinator::Recover) combinators acting upon
/// [`ParseOutcome::Committed`](crate::parse::ParseOutcome::Committed) failures.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AssociatedGreenCst<PrimaryId, SecondaryId, E>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
{
    /// The forest of green CST tokens/nodes.
    forest: im::Vector<GreenElement>,
    /// The association table between `PrimaryId` and paths into `self.cst` to get those nodes.
    associations: AssociationTable<PrimaryId>,
    /// The diagnostics table between `PrimaryId` and paths into `self.cst` to get those nodes.
    diagnostics: DiagnosticsTable<SecondaryId, E>,
}
impl<PrimaryId, SecondaryId, E> Default for AssociatedGreenCst<PrimaryId, SecondaryId, E>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<PrimaryId, SecondaryId, E> AssociatedGreenCst<PrimaryId, SecondaryId, E>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
{
    /// Returns an immutable view into the green CST forest.
    pub const fn forest(&self) -> &im::Vector<GreenElement> {
        &self.forest
    }
    /// Returns an immutable view into the associations table.
    pub const fn associations(&self) -> &im::HashMap<PrimaryId, CstPath> {
        self.associations.inner()
    }
    /// Returns an immutable view into the associations table.
    pub const fn diagnostics(&self) -> &im::HashMap<SecondaryId, (E, CstPath)> {
        self.diagnostics.inner()
    }
    /// Deconstructs and returns the components of `self`.
    #[allow(clippy::type_complexity)]
    pub fn into_parts(
        self,
    ) -> (
        im::Vector<GreenElement>,
        im::HashMap<PrimaryId, CstPath>,
        im::HashMap<SecondaryId, (E, CstPath)>,
    ) {
        (
            self.forest,
            self.associations.into_inner(),
            self.diagnostics.into_inner(),
        )
    }

    /// Deconstructs and transforms `self` into raw diagnostics, discarding all `SecondaryId` embeddings and path information.
    pub fn into_raw_diagnostics(self) -> Vec<E>
    where
        SecondaryId: Clone,
        E: Clone,
    {
        self.diagnostics
            .into_inner()
            .into_iter()
            .map(|(_, (e, _))| e)
            .collect()
    }

    /// Constructs an empty CST, with no associations.
    pub fn new() -> Self {
        AssociatedGreenCst {
            forest: im::Vector::new(),
            associations: AssociationTable::new(),
            diagnostics: DiagnosticsTable::new(),
        }
    }
    /// Constructs a CST forest from the given green tokens, with no associations.
    ///
    /// This is considered a low-level constructor;
    /// for [`Parser`](crate::parse::Parser) implementors, prefer [`Self::leaves`] where applicable.
    pub fn from_tokens(tokens: impl IntoIterator<Item = GreenElement>) -> Self {
        AssociatedGreenCst {
            forest: tokens.into_iter().collect(),
            associations: AssociationTable::new(),
            diagnostics: DiagnosticsTable::new(),
        }
    }

    /// Constructs a CST containing multiple leaf elements from pattern-match information, with no associations.
    ///
    /// # Panics
    ///
    /// Panics if the provided spans and
    pub fn leaves<I>(
        spans: impl IntoIterator<Item = (SyntaxKind, Range<usize>)>,
        old_cursor: I::Cursor,
        next_cursor: I::Cursor,
        input: &I,
        interner: &mut GreenInterner,
    ) -> Self
    where
        I: Input + ?Sized,
    {
        let mut byte_offset = input.byte_offset(old_cursor);
        let mut leaf_cst: im::Vector<GreenElement> = im::Vector::new();

        // Leading trivia.
        if old_cursor == input.start() {
            match byte_offset.cmp(&0) {
                Ordering::Less => unreachable!(),
                Ordering::Equal => (),
                Ordering::Greater => {
                    // The span (0)..(byte_offset) contains skipped trivia, which should be included.
                    let Some(trivia_kind) = input.skipped_trivia_kind() else {
                        panic!(
                            "Byte span ({0}..{byte_offset}) not covered by contiguous input of type {}!",
                            std::any::type_name::<I>()
                        );
                    };
                    let substring = input.slice_bytes(0, byte_offset);
                    let element: GreenElement = interner.token(trivia_kind, &substring).into();
                    leaf_cst.push_back(element);
                }
            }
        }

        // Meaningful text and interspersed trivia.
        for cst_span in spans {
            let (kind, span) = cst_span;
            match byte_offset.cmp(&span.start) {
                Ordering::Less => {
                    // The span (byte_offset)..(span.start) contains skipped trivia, which should be included.
                    let Some(trivia_kind) = input.skipped_trivia_kind() else {
                        panic!(
                            "Byte span ({byte_offset}..{}) not covered by contiguous input of type {}!",
                            span.start,
                            std::any::type_name::<I>()
                        );
                    };
                    let substring = input.slice_bytes(byte_offset, span.start);
                    let element: GreenElement = interner.token(trivia_kind, &substring).into();
                    leaf_cst.push_back(element);
                }
                // Fallthrough.
                Ordering::Equal => (),
                Ordering::Greater => {
                    // Logically impossible; some `Pattern` implementor messed up.
                    panic!(
                        "Previous end offset {byte_offset} overlaps with next starting offset {}!",
                        span.start
                    );
                }
            }
            // Add the substring of the actual match to the current one.
            let substring = input.slice_bytes(span.start, span.end);
            let element: GreenElement = interner.token(kind, &substring).into();
            leaf_cst.push_back(element);
            // Mutate `byte_offset`.
            byte_offset = span.end;
        }

        // Trailing trivia up to the next cursor.
        let next_offset = input.byte_offset(next_cursor);
        match byte_offset.cmp(&next_offset) {
            Ordering::Less => {
                // The span (byte_offset)..(next_offset) contains skipped trivia, which should be included.
                let Some(trivia_kind) = input.skipped_trivia_kind() else {
                    panic!(
                        "Byte span ({byte_offset}..{}) not covered by contiguous input of type {}!",
                        next_offset,
                        std::any::type_name::<I>()
                    );
                };
                let substring = input.slice_bytes(byte_offset, next_offset);
                let element: GreenElement = interner.token(trivia_kind, &substring).into();
                leaf_cst.push_back(element);
            }
            // Fallthrough, do nothing.
            Ordering::Equal => (),
            Ordering::Greater => {
                // Logically unsound; some `Pattern` implementor messed up.
                panic!(
                    "Last end offset {byte_offset} is greater than the cursor indicating offset {next_offset}!"
                );
            }
        }

        AssociatedGreenCst {
            forest: leaf_cst,
            associations: AssociationTable::new(),
            diagnostics: DiagnosticsTable::new(),
        }
    }
}

impl<PrimaryId, SecondaryId, E> AssociatedGreenCst<PrimaryId, SecondaryId, E>
where
    PrimaryId: Debug + Clone + Eq + Hash,
    SecondaryId: Debug + Clone + Eq + Hash,
    E: Clone,
{
    /// Associatively merges with `self` as the left-hand-side, and a given right-hand-side.
    ///
    /// # Panics
    ///
    /// Panics if the [`IdSupply`](crate::cst::supply::IdSupply) protocol is violated,
    /// such that there exists overlapping entries in both association tables.
    pub fn merge_with(self, rhs: Self) -> Self {
        let merged_associations = self
            .associations
            .merge_with(rhs.associations, self.forest.len());
        let merged_diagnostics = self
            .diagnostics
            .merge_with(rhs.diagnostics, self.forest.len());
        let merged_forest = self.forest + rhs.forest;
        AssociatedGreenCst {
            forest: merged_forest,
            associations: merged_associations,
            diagnostics: merged_diagnostics,
        }
    }

    /// Produces the range that selects the useful subforest, excluding trivia tokens or nodes from either end of the forest.
    ///
    /// If the entire forest is considered to contain no useful subforests, `0..0` is selected.
    ///
    /// Used primarily for [`Self::attach_parent`] and derived methods.
    pub fn select(&self, skipped_kinds: impl IntoIterator<Item = SyntaxKind>) -> Range<usize> {
        let mut range = 0..self.forest.len();
        let to_skip: im::HashSet<SyntaxKind> = skipped_kinds.into_iter().collect();
        while range.start < range.end && range.end != 0 {
            if to_skip.contains(&self.forest[range.end - 1].kind()) {
                range.end -= 1;
                continue;
            } else {
                break;
            }
        }
        while range.start < range.end {
            if to_skip.contains(&self.forest[range.start].kind()) {
                range.start += 1;
                continue;
            } else {
                break;
            }
        }
        range
    }
    /// Creates a new parent taking the forest of `self` as children.
    ///
    /// Any nodes or tokens with specific [`SyntaxKind`] values are excluded from this attachment,
    /// and remain in the top-level as siblings to the new node.  
    /// If the entire forest is considered to contain no useful subforests, `0..0` is selected, and the node
    /// is inserted to the left of all other forests.
    /// 
    /// The position at which this parent is attached is also returned.
    ///
    /// To specify a specific range at which this parent attachment should be performed,
    /// including the full range via [`std::ops::RangeFull`], use [`AssociatedGreenCst::attach_parent_for`].
    pub fn attach_parent(
        self,
        kind: SyntaxKind,
        interner: &mut GreenInterner,
        skipped_kinds: impl IntoIterator<Item = SyntaxKind>,
    ) -> (Self, usize) {
        let range = self.select(skipped_kinds);
        let start = range.start;
        (self.attach_parent_for(range, kind, interner), start)
    }

    /// Creates a new parent taking the forest specified by the given range as children.
    ///
    /// # Panics
    ///
    /// Panics if the range given is such that after normalization to [`Range`], `range.start > range.end`.
    /// `start == end` is accepted and produces a node with no children at index `range.start`.
    pub fn attach_parent_for(
        self,
        range: impl RangeBounds<usize>,
        kind: SyntaxKind,
        interner: &mut GreenInterner,
    ) -> Self {
        let range = match normalize_bounds(range, self.forest.len()) {
            Ok(range) => range,
            Err(malformed) => panic!("malformed range provided. normalized to: {malformed:?}"),
        };

        let new_associations = self.associations.with_new_parent(range.clone());
        let new_diagnostics = self.diagnostics.with_new_parent(range.clone());

        let mut new_forest = self.forest;
        let new_node = interner.node(kind, new_forest.slice(range.clone()));
        new_forest.insert(range.start, new_node.into());

        AssociatedGreenCst {
            forest: new_forest,
            associations: new_associations,
            diagnostics: new_diagnostics,
        }
    }

    /// Associates a root node at the given index of the forest with the corresponding PrimaryId.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.green.len()` or if `with` already exists in the association table.
    pub fn associate_root_at(mut self, index: usize, with: PrimaryId) -> Self {
        if index >= self.forest.len() {
            panic!(
                "Cannot find node {index}; forest is of length {}!",
                self.forest.len()
            )
        }
        match self
            .associations
            .insert(with.clone(), CstPath::here_at(index))
        {
            None => (),
            Some(existing) => panic!(
                "IdSupply invariant invalidated: {with:?} has existing mapping to {existing:?}!"
            ),
        }
        self
    }
    /// Associates a root node as the new parent of the forest, with the corresponding `PrimaryId`.
    /// 
    /// This method does not return the position at which the parent is inserted,
    /// particularly when interacting with skipped nodes or tokens.
    /// Use [`Self::attach_parent`] if this information is desirable.
    ///
    /// # Panics
    ///
    /// Panics if `with` already exists in the association table.
    pub fn associate_new_parent(
        self,
        kind: SyntaxKind,
        with: PrimaryId,
        interner: &mut GreenInterner,
        skipped_kinds: impl IntoIterator<Item = SyntaxKind>,
    ) -> Self {
        let range = self.select(skipped_kinds);
        self.attach_parent_for(range.clone(), kind, interner)
            .associate_root_at(range.start, with)
    }

    /// Diagnoses a root node at the given index of the forest with the corresponding SecondaryId and diagnostic.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.green.len()` or if `with` already exists in the diagnostic table.
    pub fn diagnose_root_at(mut self, index: usize, with: SecondaryId, diagnostic: E) -> Self
    where
        E: Debug,
    {
        if index >= self.forest.len() {
            panic!(
                "Cannot find node {index}; forest is of length {}!",
                self.forest.len()
            )
        }
        match self
            .diagnostics
            .insert(with.clone(), (diagnostic, CstPath::here_at(index)))
        {
            None => (),
            Some(existing) => panic!(
                "IdSupply invariant invalidated: {with:?} has existing mapping to {existing:?}!"
            ),
        }
        self
    }
    /// Constructs and diagnoses a root node as the new parent of the forest, with the corresponding PrimaryId and diagnostic.
    ///
    /// This method does not return the position at which the parent is inserted,
    /// particularly when interacting with skipped nodes or tokens.
    /// Use [`Self::attach_parent`] if this information is desirable.
    /// 
    /// # Panics
    ///
    /// Panics if `with` already exists in the diagnostics table.
    pub fn diagnose_new_parent(
        self,
        kind: SyntaxKind,
        with: SecondaryId,
        diagnostic: E,
        interner: &mut GreenInterner,
        skipped_kinds: impl IntoIterator<Item = SyntaxKind>,
    ) -> Self
    where
        E: Debug,
    {
        let range = self.select(skipped_kinds);
        self.attach_parent_for(range.clone(), kind, interner)
            .diagnose_root_at(range.start, with, diagnostic)
    }

    /// Canonizes `self` as a syntax tree using the given kind as the root node.
    pub fn canonize<T>(
        self,
        root: impl Into<SyntaxKind>,
    ) -> AssociatedRedCst<PrimaryId, SecondaryId, E, T>
    where
        T: Language,
    {
        // It doesn't matter that the GreenInterner here is bogus.
        // We don't need to deduplicate the root node.
        let rooted: Self =
            self.clone()
                .attach_parent_for(.., root.into(), &mut GreenInterner::new());
        rooted
            .canonize_without_root()
            .expect("Just appended root node!")
    }
    /// Canonizes `self` as a syntax tree.
    ///
    /// Returns [`None`] if `self.cst.len != 1`, or the current root is a [`rowan::GreenToken`].
    pub fn canonize_without_root<L>(self) -> Option<AssociatedRedCst<PrimaryId, SecondaryId, E, L>>
    where
        L: Language,
    {
        // Preconditions.
        if self.forest.len() != 1 || matches!(self.forest[0], NodeOrToken::Token(_)) {
            return None;
        }

        let root = self.forest[0]
            .as_node()
            .cloned()
            .expect("Preconditions met!");
        let red_tree = SyntaxNode::<L>::new_root(root);
        Some(AssociatedRedCst {
            tree: red_tree,
            associations: self.associations,
            diagnostics: self.diagnostics,
        })
    }

    /// Searches `self` for the CST node associated with the given `PrimaryId`, if any.
    pub fn search(&self, id: &PrimaryId) -> Option<GreenNode> {
        let path = self.associations.get(id)?;
        Some(
            self.forest
                .search(path)
                .expect("Association table contains invalid path!"),
        )
    }
}

/// The actualization of [`AssociatedGreenCst`] as a red syntax tree.
pub struct AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
    L: Language,
{
    /// The actualized red CST.
    tree: SyntaxNode<L>,
    /// The association table between `PrimaryId` and paths into `self.cst` to get those nodes.
    associations: AssociationTable<PrimaryId>,
    /// The diagnostics table between `SecondaryId` and the diagnostic corresponding into `self.cst`.
    diagnostics: DiagnosticsTable<SecondaryId, E>,
}

// Can't derive because that places an unnecessary bound on `L`. Yeah.
impl<PrimaryId, SecondaryId, E, L> Debug for AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Debug + Eq + Hash,
    SecondaryId: Debug + Eq + Hash,
    E: Debug,
    L: Language,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AssociatedRedCst")
            .field("cst", &self.tree)
            .field("associations", &self.associations)
            .field("diagnostics", &self.diagnostics)
            .finish()
    }
}
impl<PrimaryId, SecondaryId, E, L> Clone for AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Clone + Eq + Hash,
    SecondaryId: Clone + Eq + Hash,
    E: Clone,
    L: Language,
{
    fn clone(&self) -> Self {
        Self {
            tree: self.tree.clone(),
            associations: self.associations.clone(),
            diagnostics: self.diagnostics.clone(),
        }
    }
}
impl<PrimaryId, SecondaryId, E, L> PartialEq for AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
    E: PartialEq,
    L: Language,
{
    fn eq(&self, other: &Self) -> bool {
        self.tree == other.tree
            && self.associations == other.associations
            && self.diagnostics == other.diagnostics
    }
}
impl<PrimaryId, SecondaryId, E, L> Eq for AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
    E: Eq,
    L: Language,
{
}
impl<PrimaryId, SecondaryId, E, L> Hash for AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
    E: Hash,
    L: Language,
{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.tree.hash(state);
        self.associations.hash(state);
        self.diagnostics.hash(state);
    }
}

impl<PrimaryId, SecondaryId, E, L> AssociatedRedCst<PrimaryId, SecondaryId, E, L>
where
    PrimaryId: Eq + Hash,
    SecondaryId: Eq + Hash,
    L: Language,
{
    /// Returns an immutable view into the red CST tree.
    pub const fn tree(&self) -> &SyntaxNode<L> {
        &self.tree
    }
    /// Returns an immutable view into the associations table.
    pub const fn associations(&self) -> &im::HashMap<PrimaryId, CstPath> {
        self.associations.inner()
    }
    /// Returns an immutable view into the diagnostics table.
    pub const fn diagnostics(&self) -> &im::HashMap<SecondaryId, (E, CstPath)> {
        self.diagnostics.inner()
    }
    /// Deconstructs and returns the components of `self`.
    #[allow(clippy::type_complexity)]
    pub fn into_parts(
        self,
    ) -> (
        SyntaxNode<L>,
        im::HashMap<PrimaryId, CstPath>,
        im::HashMap<SecondaryId, (E, CstPath)>,
    ) {
        (
            self.tree,
            self.associations.into_inner(),
            self.diagnostics.into_inner(),
        )
    }

    /// Deconstructs and transforms `self` into raw diagnostics, discarding all `SecondaryId` embeddings and path information.
    pub fn into_raw_diagnostics(self) -> Vec<E>
    where
        SecondaryId: Clone,
        E: Clone,
    {
        self.diagnostics
            .into_inner()
            .into_iter()
            .map(|(_, (e, _))| e)
            .collect()
    }

    /// Searches `self` for the CST node associated with the given `PrimaryId`, if any.
    pub fn search(&self, id: &PrimaryId) -> Option<SyntaxNode<L>> {
        let path = self.associations.get(id)?;
        Some(
            self.tree
                .search(path)
                .expect("Association table contains invalid path!"),
        )
    }
    /// Searches `self` for the diagnostic and CST node associated with the given `SecondaryId`, if any.
    pub fn diagnose(&self, id: &SecondaryId) -> Option<(&E, SyntaxNode<L>)> {
        let diagnosis = self.diagnostics.get(id)?;
        Some((
            &diagnosis.0,
            self.tree
                .search(&diagnosis.1)
                .expect("Association table contains invalid path!"),
        ))
    }
}
