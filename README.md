# Barely Enough Items (BEI)

> Under development: early alpha. The mod format, the categories and the keys may change.

A zip mod for Melon that puts an item list beside every menu. You can search it, bookmark items, and look up the recipes and uses of any item. That includes where ores generate, what blocks, mobs and chests drop, and what villagers trade.

## Where it comes from

- [Just Enough Items](https://github.com/mezz/JustEnoughItems) by mezz (MIT). BEI is a port of JEI's ideas and behaviour: the item list, the search syntax, the recipe screen with category tabs and catalysts, recipe transfer, bookmarks, cheat mode and edit mode. It is rebuilt on Melon's data-driven GUI. JEI's copyright notice is kept in [LICENSE](LICENSE).
- [Just Enough Resources](https://github.com/way2muchnoise/JustEnoughResources) by way2muchnoise. Its ideas are rebuilt clean-room: the ore distribution graphs, block, mob and chest drops, and villager trades. JER's license does not allow a port, so none of its code was read for or translated into BEI. Only its public description and its screenshots served as a reference.
- [JEIOptimizer](https://github.com/bigenergy/JEIOptimizer) by bigenergy. Its idea is rebuilt clean-room in Melon itself: build the item list and its search index ahead of time, in parallel, so the first menu doesn't lag. No code was taken.

## What is in it

```text
bei/
  melon-mod.toml                     id, version, what the mod provides
  config.toml                        options: the config screen in the launcher and in game
  icon.png
  assets/bei/lang/                   English and German texts
  assets/bei/textures/gui/sprites/   the shapeless marker
  data/bei/item_list.json            turns the list on; which options steer it
  data/bei/recipe_category/*.json    how each recipe type is drawn: slots, textures, arrows, text, graphs
  data/bei/recipe_catalyst/*.json    the blocks and items that do each recipe type
src/main.rs                          the packer
```

BEI is data only. The list, the search, the recipe index and the drawing live in Melon. BEI turns them on and describes the categories. Recipes, loot tables, trades and ore placements come from the vanilla data Melon already has.

## Building

You need Rust:

```sh
cargo run
```

This writes `dist/bei.zip`. Drop it into the `mods/` folder of Melon.

## Using it

| Key | Effect |
| --- | --- |
| Ctrl+O | Show or hide the list |
| Ctrl+F | Search |
| R / U | Recipes / uses of the item under the mouse (or a click / right click on a list item) |
| A | Bookmark the item under the mouse |
| Backspace | Back to the previous recipe page |
| Page Up / Page Down | Previous / next page; with Shift, the category |

All keys can be rebound in the options. The search works like JEI's:

- Words must all match.
- `|` separates alternatives.
- `-` excludes.
- `"..."` matches a phrase.

Prefixes search one field:

| Prefix | Field |
| --- | --- |
| `@` | Mod name |
| `#` | Tags |
| `$` | Tooltip |
| `%` | Creative tab |
| `&` | Id |

Each prefix can be set to always searched, only with its prefix, or off. Alt+Up and Alt+Down step through earlier searches.

The button left of the search field turns on edit mode. In edit mode a click hides or shows an item; with Ctrl, every variant of it. Hidden items are kept in `config/bei/hidden.nbt`, bookmarks in `config/bei/bookmarks.nbt`.

## Options

| Option | Effect |
| --- | --- |
| Item list | Shows the list beside menus. |
| Columns | How many columns the list has at most. |
| Bookmarks | Shows the bookmark list on the left. |
| Cheat mode | Give: a click on the list gives the item. In creative this goes through the inventory, elsewhere through `/give` where the server allows it. |
| Ores, drops and trades | The JER categories on or off. |
| Search | The mode of each prefix. |
| Keys | Every key above. |

## On vanilla servers

BEI changes nothing a vanilla server sees unless you act:

- The `+` button moves items only through vanilla's recipe book. It sends one `PlaceRecipe` for a recipe the server sent you.
- For any other recipe, the `+` button only shows it as a ghost in the grid. BEI never clicks items around for you.
- Cheat mode sends `/give` only when the server's command tree offers it.

The ore, drop and trade pages show vanilla data. A server's own datapacks can't be seen from the client.

## Adding your own

Any mod can add data files for its own menus and recipe types, or for anyone else's:

- `crafting_layout/` announces a menu as a crafting menu, with a grid layout.
- `recipe_category/` adds a category.
- `recipe_catalyst/` adds the blocks and items that do a recipe type.

See [recipes and layouts](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/recipes.md).
