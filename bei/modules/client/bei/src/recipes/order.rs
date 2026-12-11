//! The order of a category's recipes: JEI's recipe sorter stages
//! (`LazyRecipeLayoutList`, `RecipeSortUtil`), both on by default.

/// `RecipeSorterStage`: bookmarked recipes first, craftable recipes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub bookmarks: bool,
    pub craftable: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Self {
            bookmarks: true,
            craftable: true,
        }
    }
}

impl Sort {
    /// Option `i` of `RecipeOptionButtons`: 0 bookmarks first, 1 craftable first.
    #[must_use]
    pub const fn get(self, i: usize) -> bool {
        if i == 0 {
            self.bookmarks
        } else {
            self.craftable
        }
    }

    pub const fn toggle(&mut self, i: usize) {
        if i == 0 {
            self.bookmarks = !self.bookmarks;
        } else {
            self.craftable = !self.craftable;
        }
    }
}

/// How much of a recipe the player has: `(missing, inputs)`; `None` when
/// the menu can't tell (`IRecipeTransferError.getMissingCountHint` of -1).
pub type Missing = Option<(usize, usize)>;

/// `recipes` in page order: bookmarked ones first; then, when the menu
/// makes them (`missing` given), the craftable ones and the rest by the
/// share of inputs the player has (`RecipeSortUtil.getComparator`).
#[must_use]
pub fn sort(
    recipes: &[usize],
    sort: Sort,
    bookmarked: impl Fn(usize) -> bool,
    missing: Option<&dyn Fn(usize) -> Missing>,
) -> Vec<usize> {
    let (mut out, rest): (Vec<usize>, Vec<usize>) = if sort.bookmarks {
        recipes.iter().partition(|&&r| bookmarked(r))
    } else {
        (Vec::new(), recipes.to_vec())
    };
    let Some(missing) = missing.filter(|_| sort.craftable) else {
        out.extend(rest);
        return out;
    };
    let mut later: Vec<(i64, usize)> = Vec::new();
    for r in rest {
        match missing(r) {
            Some((0, _)) => out.push(r),
            Some((lacking, inputs)) if inputs > 0 => {
                let have = i64::try_from(inputs - lacking.min(inputs)).unwrap_or(0);
                let inputs = i64::try_from(inputs).unwrap_or(i64::MAX);
                later.push((-(100 * have / inputs), r));
            }
            _ => later.push((0, r)),
        }
    }
    later.sort_by_key(|(key, _)| *key);
    out.extend(later.into_iter().map(|(_, r)| r));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmarked_then_craftable_then_by_share() {
        let recipes = [0, 1, 2, 3, 4, 5];
        let marked = |r: usize| r == 4;
        let missing = |r: usize| match r {
            0 => Some((2, 4)),
            1 => None,
            2 => Some((0, 3)),
            3 => Some((1, 4)),
            _ => Some((3, 3)),
        };
        assert_eq!(
            sort(&recipes, Sort::default(), marked, Some(&missing)),
            [4, 2, 3, 0, 1, 5],
            "75% before 50%; unknown and nothing at the end, in order"
        );
        assert_eq!(
            sort(&recipes, Sort::default(), marked, None),
            [4, 0, 1, 2, 3, 5],
            "a menu that doesn't make them only takes bookmarks first"
        );
        let mut off = Sort::default();
        off.toggle(0);
        assert!(!off.get(0) && off.get(1));
        assert_eq!(sort(&recipes, off, marked, Some(&missing))[..2], [2, 3]);
        off.toggle(1);
        assert_eq!(sort(&recipes, off, marked, Some(&missing)), recipes);
    }
}
