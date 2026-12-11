//! Where the overlay's parts go beside the menu, as JEI's
//! `IngredientListOverlayLayout` and `BookmarkOverlay.updateBounds` place
//! them with the default config (search bar not centred, the lookup
//! history with the bookmarks).

use super::area::Area;
use super::grid::{BORDER_MARGIN, INNER_PADDING, NAV_HEIGHT, SLOT};

/// `IngredientListOverlayLayout.BUTTON_SIZE`, also the search bar's height.
pub const BUTTON: f32 = 20.0;
/// `BookmarkOverlay.BUTTON_GAP`.
const BUTTON_GAP: f32 = 2.0;
/// `BookmarkOverlay.BUTTON_ROW_WIDTH`: the bookmark and history buttons.
const BUTTON_ROW: f32 = BUTTON * 2.0 + BUTTON_GAP;
/// `maxLookupHistoryRows`' default.
pub const HISTORY_ROWS: usize = 2;
/// `maxLookupHistoryColumns`' default.
pub const HISTORY_COLUMNS: usize = 9;
/// `LookupHistoryOverlayLayout.getDisplayHeight` of paged rows without a background.
const HISTORY_HEIGHT: f32 = 2.0 * SLOT + 2.0 * BORDER_MARGIN + NAV_HEIGHT + INNER_PADDING;

/// The space a grid may fill above the bottom row of `display`.
#[must_use]
pub fn grid_space(display: Area) -> Area {
    display.crop_bottom(BUTTON + INNER_PADDING)
}

/// The bookmarks' space and, with `history`, the lookup history's at the
/// bottom above the buttons (`BookmarkOverlay.updateBounds`).
#[must_use]
pub fn marks_and_history(display: Area, history: bool) -> (Area, Option<Area>) {
    let marks = grid_space(display);
    if !history {
        return (marks, None);
    }
    let area = display
        .crop_bottom(BUTTON + BORDER_MARGIN)
        .keep_bottom(HISTORY_HEIGHT);
    // `cropBottomTo(area.y - LOOKUP_HISTORY_PADDING_EXTRA)`.
    let bottom = area.y - (BORDER_MARGIN - INNER_PADDING);
    let marks = marks.crop_bottom((marks.bottom() - bottom).max(0.0));
    (marks, Some(area))
}

/// The search bar and the config button right of it
/// (`Layout.getSearchAndConfigAreas`): at the bottom, under the list's
/// slots when it has room, else across the whole side; empty when too small.
#[must_use]
pub fn search_and_config(display: Area, list: Option<Area>) -> (Area, Area) {
    let mut row = display.inset(BORDER_MARGIN).keep_bottom(BUTTON);
    if let Some(list) = list {
        row = row.match_x(list);
    }
    if row.w < BUTTON || row.h < BUTTON {
        return (Area::EMPTY, Area::EMPTY);
    }
    (row.crop_right(BUTTON), row.keep_right(BUTTON))
}

/// The bookmark button, bottom left of the bookmarks' side (under their
/// slots when they have room and are wide enough); empty when too small.
#[must_use]
pub fn bookmark_button(display: Area, marks: Option<Area>) -> Area {
    let inset = display.inset(BORDER_MARGIN);
    if inset.w < BUTTON_ROW || inset.h < BUTTON {
        return Area::EMPTY;
    }
    let row = match marks {
        Some(marks) if marks.w >= BUTTON_ROW => inset.match_x(marks),
        _ => inset,
    };
    row.keep_bottom(BUTTON).keep_left(BUTTON)
}

/// The history button, right of the bookmark button `bookmark`.
#[must_use]
pub fn history_button(bookmark: Area) -> Area {
    if bookmark.is_empty() {
        return Area::EMPTY;
    }
    Area::new(
        bookmark.x + BUTTON + BUTTON_GAP,
        bookmark.y,
        bookmark.w,
        bookmark.h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_under_the_list_and_bookmark_button_bottom_left() {
        // 640x360, survival inventory: the list's slots at 472..634.
        let right = Area::new(408.0, 0.0, 232.0, 360.0);
        assert_eq!(grid_space(right).h, 338.0);
        let list = Area::new(472.0, 6.0, 162.0, 310.0);
        let (search, config) = search_and_config(right, Some(list));
        assert_eq!(search, Area::new(472.0, 334.0, 142.0, 20.0));
        assert_eq!(config, Area::new(614.0, 334.0, 20.0, 20.0));
        let (search, config) = search_and_config(right, None);
        assert_eq!(
            (search.x, search.w, config.x),
            (414.0, 200.0, 614.0),
            "whole side"
        );
        let (search, _) = search_and_config(Area::new(0.0, 0.0, 25.0, 360.0), None);
        assert!(search.is_empty(), "narrower than a button");
        let left = Area::new(0.0, 0.0, 232.0, 360.0);
        let marks = Area::new(6.0, 6.0, 162.0, 40.0);
        assert_eq!(
            bookmark_button(left, Some(marks)),
            Area::new(6.0, 334.0, 20.0, 20.0)
        );
        assert!(bookmark_button(Area::new(0.0, 0.0, 50.0, 360.0), None).is_empty());
        assert_eq!(
            history_button(Area::new(6.0, 334.0, 20.0, 20.0)),
            Area::new(28.0, 334.0, 20.0, 20.0)
        );
    }

    #[test]
    fn history_sits_above_the_buttons() {
        let left = Area::new(0.0, 0.0, 232.0, 360.0);
        assert_eq!(marks_and_history(left, false), (grid_space(left), None));
        let (marks, history) = marks_and_history(left, true);
        // 360 - 26 = 334 at the bottom, 70 high.
        assert_eq!(history, Some(Area::new(0.0, 264.0, 232.0, 70.0)));
        assert_eq!(marks.bottom(), 260.0);
    }
}
