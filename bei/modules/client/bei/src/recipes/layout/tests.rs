use super::*;

const CRAFTING: RecipeBox = RecipeBox {
    width: 116.0,
    height: 54.0,
};

#[test]
fn window_size_follows_the_screen_height() {
    // 640x360: 58 off the height, centred, below the tabs.
    assert_eq!(ideal_area((640.0, 360.0)), [221.0, 45.0, 198.0, 302.0]);
    // Small: never below the minimum height.
    assert_eq!(ideal_area((427.0, 240.0)), [114.0, 45.0, 198.0, 182.0]);
    assert_eq!(ideal_area((320.0, 200.0))[3], MIN_HEIGHT);
    // Tall: at most 350, the rest split above and below.
    assert_eq!(ideal_area((640.0, 1000.0)), [221.0, 341.0, 198.0, 350.0]);
}

#[test]
fn header_arrows_and_title() {
    let ideal = ideal_area((640.0, 360.0));
    let [category_back, category_forward, page_back, page_forward] = arrows(ideal);
    assert_eq!(category_back, [227.0, 49.0, 13.0, 13.0]);
    assert_eq!(category_forward, [400.0, 49.0, 13.0, 13.0]);
    assert_eq!(page_back[1], 64.0);
    assert_eq!(page_forward[0], 400.0);
    assert!((header(ideal) - 32.0).abs() < f32::EPSILON);
    assert_eq!(title_area(ideal), [254.0, 49.0, 132.0, 13.0]);
    assert_eq!(
        layouts_area(ideal, header(ideal)),
        [227.0, 79.0, 186.0, 262.0]
    );
}

#[test]
fn recipes_per_page_and_their_places() {
    // Crafting with the transfer and bookmark buttons stacked on the right.
    assert_eq!(CRAFTING.button(0), [122.0, 45.0, 13.0, 13.0]);
    assert_eq!(CRAFTING.button(1), [122.0, 30.0, 13.0, 13.0]);
    assert!((CRAFTING.total_width(2) - 139.0).abs() < f32::EPSILON);
    // A low recipe puts the second button beside the first.
    let low = RecipeBox {
        width: 100.0,
        height: 18.0,
    };
    assert_eq!(low.button(1)[0], low.button(0)[0] + 15.0);
    assert!((low.total_width(2) - (4.0 + 100.0 + 6.0 + 15.0 + 13.0)).abs() < f32::EPSILON);

    let area = layouts_area(ideal_area((640.0, 360.0)), 32.0);
    let grid = Grid::calculate((area[2], area[3]), (139.0, CRAFTING.bordered().1));
    assert_eq!(
        grid,
        Grid {
            rows: 4,
            columns: 1
        }
    );
    assert_eq!(grid.per_page(), 4);
    // Spread over the height, the recipe centred with its buttons beside it.
    assert_eq!(grid.recipe_at(0, area, CRAFTING, 139.0), (258.0, 81.0));
    assert_eq!(grid.recipe_at(1, area, CRAFTING, 139.0), (258.0, 145.0));
    // Two columns when two fit; a small GUI keeps one row.
    let narrow = RecipeBox {
        width: 40.0,
        height: 18.0,
    };
    let two = Grid::calculate((area[2], area[3]), (narrow.total_width(2), 26.0));
    assert_eq!(two.columns, 2);
    let small = layouts_area(ideal_area((427.0, 240.0)), 32.0);
    assert_eq!(
        Grid::calculate((small[2], small[3]), (139.0, 62.0)).per_page(),
        2
    );
    assert_eq!(Grid::calculate((186.0, 10.0), (139.0, 62.0)).rows, 1);
}

#[test]
fn wide_recipes_widen_the_window() {
    let ideal = ideal_area((640.0, 360.0));
    assert_eq!(fit_area(ideal, 640.0, 139.0), ideal);
    assert_eq!(fit_area(ideal, 640.0, 200.0), [214.0, 45.0, 212.0, 302.0]);
}

#[test]
fn tabs_page_when_they_dont_fit() {
    let ideal = ideal_area((640.0, 360.0));
    let tabs = Tabs::new(ideal, 3);
    assert_eq!(
        (tabs.x, tabs.y, tabs.per_page, tabs.pages),
        (223.0, 24.0, 3, 1)
    );
    assert_eq!(tabs.tab(2), [271.0, 24.0, 24.0, 24.0]);
    let many = Tabs::new(ideal, 13);
    assert_eq!((many.per_page, many.pages), (8, 2));
    assert_eq!(many.navigation, [223.0, 2.0, 194.0, 20.0]);
    assert_eq!(many.arrows()[1], [397.0, 2.0, 20.0, 20.0]);
}

#[test]
fn catalysts_and_options_left_of_the_window() {
    let area = ideal_area((640.0, 360.0));
    assert_eq!(catalysts(0, area), None);
    let Some((rect, per_column)) = catalysts(2, area) else {
        unreachable!("two catalysts")
    };
    assert_eq!((rect, per_column), ([199.0, 45.0, 28.0, 44.0], 2));
    assert_eq!(catalyst(rect, per_column, 1), (205.0, 67.0));
    // Too many for a column: more columns, evenly filled.
    let Some((wide, rows)) = catalysts(20, area) else {
        unreachable!()
    };
    assert_eq!((wide[2], rows), (44.0, 10));
    assert_eq!(options(area), [199.0, 303.0, 28.0, 44.0]);
    assert_eq!(option(options(area), 1), [205.0, 325.0, 16.0, 16.0]);
}
