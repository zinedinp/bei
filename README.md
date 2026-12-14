# Barely Enough Items (BEI)

> Under development: early alpha. The mod format, the categories and the keys may change.

A zip mod for Melon that puts an item list beside every menu. You can search it, bookmark items, and look up the recipes and uses of any item. That includes where ores generate, what blocks, mobs and chests drop, and what villagers trade.

## Where it comes from

- [Just Enough Items](https://github.com/mezz/JustEnoughItems) by mezz (MIT). BEI is a port of JEI's ideas and behaviour: the item list, the search syntax, the recipe screen with category tabs and catalysts, recipe transfer, bookmarks, cheat mode and edit mode. It is rebuilt as a WASM client module on Melon's client mod API. JEI's copyright notice is kept in [LICENSE](LICENSE).
- [Just Enough Resources](https://github.com/way2muchnoise/JustEnoughResources) by way2muchnoise. Its ideas are rebuilt clean-room: the ore distribution graphs, block, mob and chest drops, and villager trades. JER's license does not allow a port, so none of its code was read for or translated into BEI. Only its public description and its screenshots served as a reference.
- [JEIOptimizer](https://github.com/bigenergy/JEIOptimizer) by bigenergy. Its idea is rebuilt clean-room in Melon itself: the item catalog and its search texts are built ahead of time, in parallel, so the first menu doesn't lag. No code was taken.

## What is in it

```text
bei/
  melon-mod.toml                       id, version, permissions, what the mod provides
  config.toml                          options: the config screen in the launcher and in game
  icon.png
  assets/bei/lang/                     English and German texts
  assets/bei/textures/gui/sprites/     JEI's GUI sprites: window, tabs, buttons, slots, arrows, icons
  data/bei/crafting_layout/*.json      vanilla's crafting menus: which slots are the grid
  data/bei/recipe_category/*.json      how each recipe type is drawn: slots, textures, arrows, text, graphs
  data/bei/recipe_catalyst/*.json      the blocks and items that do each recipe type
  modules/client/bei/                  the client module (Rust, built to bei.wasm)
```

The client module holds BEI's logic: the list, the search, bookmarks, edit mode, the recipe index, the recipe screen, transfer and cheat mode. It runs in Melon as a WASM component against Melon's client mod API (`pumpkin-mod/wit/client`) and draws through its panels. Melon only offers the data: items with their search texts, recipes, item uses (fuels, compostables, anvil and grindstone uses), ore placements, loot tables and trades.

## Building

You need Rust 1.100.1 with the WASM target and the [`pumpkin-mod` tool](https://github.com/zinedinp/pumpkin-mod/blob/main/docs/tool.md):

```sh
rustup target add wasm32-wasip3
cargo install --git https://github.com/zinedinp/pumpkin-mod --no-default-features pumpkin-mod
pumpkin-mod pack
```

This builds the module and writes `dist/bei.zip`. Drop it into the `mods/` folder of Melon. The module's tests run on the host:

```sh
cd bei/modules/client/bei
cargo test
```

## Using it

| Key | Effect |
| --- | --- |
| Ctrl+O | Show or hide the list |
| Ctrl+F | Search |
| R / U | Recipes / uses of the item under the mouse (or a click / right click on a list item) |
| A | Bookmark the item under the mouse; a click on a bookmark shows its recipes, a right click its uses, a drag moves it |
| Ctrl+click on a recipe bookmark | Moves the recipe into the open menu, as its `+` does; with Shift as many as you can make |
| Ctrl+C | Copy the id of the item under the mouse (or of the selected list entry) |
| Bookmark key (unbound) | Show or hide the bookmarks, as the button bottom left |
| Enter (in the search) | Select the first item of the list; the arrow keys and Tab move the selection, R, U, A and Enter act on it, Ctrl+F goes back to the search |
| Tab / arrows (in a menu), controller bumpers / d-pad | Melon's menu navigation (26.4) reaches BEI too: Tab goes from group to group (the menu's, then "show recipes" areas, the buttons, the list, the bookmarks, the history; on the recipe screen the tabs, arrows, recipes, catalysts and sort buttons), the arrows inside one, Enter or A clicks. The pointer follows, so R, U, A and the tooltips work there as under the mouse |
| Backspace | Back to the previous recipe page |
| Page Up / Page Down | Previous / next page; with Shift, the category |
| Mouse wheel (on the recipe screen) | Previous / next page; with Shift, the category |
| Inventory key (E) | Close the recipe screen; follows its binding in the controls |
| Click on a menu's arrow | The recipes it makes: the crafting arrow, the furnace's flame and arrow, the brewing stand's bubbles... (`Show Recipes`) |
| Click on a catalyst | Every recipe of its category |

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
| `^` | Colour: the dye colour nearest to the icon's main colours (`^red`, `^lightblue`) |

Each prefix can be set to always searched, only with its prefix, or off. Alt+Up and Alt+Down step through earlier searches. Tags are searched by their whole id or a part of it, the material tags mods generate too: `#minecraft:planks`, `#ingots/iron`.

Fluids (water, lava and those of mods) are listed after the items. A click shows the recipes that make or use a fluid, in cheat mode it gives its bucket. A recipe slot that takes a fluid's bucket draws the bucket and names the fluid in its tooltip; the fluid finds that recipe too (U on water lists the recipes that take a water bucket). A slot of a fluid alone draws the fluid; a click on it looks it up. Fluids can't be bookmarked or hidden, and R, U and A act on them only once selected with the keyboard: the host reports items under the mouse, not fluids.

In recipes, a slot that takes any item of a tag says so ("Accepts any: #minecraft:planks"). Items name their mod, outputs of another mod's recipe the mod that adds it ("Recipe By"), and with advanced tooltips (F3+H) the recipe's id.

The button right of the search field holds the overlay toggles like JEI's: a click opens the config screen, Ctrl+click turns cheat mode on or off, Ctrl+right click hides the list until you search. The button bottom left shows or hides the bookmarks. Edit mode is an option (or a key, unbound by default): in it Ctrl+click hides or shows an item, Ctrl+right click every variant of it.

These switches are saved as their options, as JEI saves its config: cheat mode, edit mode, hide until searching, the lookup history and the recipe screen's two sort buttons. Unlike JEI, cheat mode and edit mode stay on across sessions too.

The bookmark button beside a recipe bookmarks the recipe itself. It shows as its output with a small bookmark mark, and a click on it opens that recipe.

The button right of the bookmark button shows the lookup history under the bookmarks: the items and recipes you looked up last, newest first. It is off at first, as in JEI; the button saves its state as the option "Lookup history".

Hidden items are kept in `config/bei/hidden.json`, bookmarks in `config/bei/bookmarks.json`, the lookup history in `config/bei/lookup_history.json`.

## Options

| Option | Effect |
| --- | --- |
| Item list | Shows the list beside menus. |
| Columns | How many columns the list has at most. |
| Bookmarks | Shows the bookmark list on the left. |
| Lookup history | Shows the lookup history under the bookmarks from the start. |
| Cheat mode | Give: a click on the list gives the item. In the creative inventory it goes onto the mouse as in JEI, elsewhere in creative into the inventory, otherwise through `/give` where the server allows it. A click or right click gives one, Shift+click or a middle click a full stack. With a stack on the mouse in the creative inventory, a click on the list deletes it. |
| Edit mode | Ctrl+click hides items from the list. |
| Hide until searching | The list stays hidden while the search is empty. |
| Bookmarked recipes first, Craftable recipes first | How the recipe screen sorts; its sort buttons switch and save them. |
| Ores, drops and trades | The JER categories on or off. |
| Search | The mode of each prefix. |
| Category order | These categories come first, in this order, by id (`bei:smelting`) or name (`smelting`). |
| Hidden categories | These categories don't show. |
| Hidden recipes | These recipes don't show, by id (`minecraft:stick`); `namespace:*` hides all of a mod's. |
| Keys | Every key above. |

## On vanilla servers

BEI changes nothing a vanilla server sees unless you act:

- The `+` button moves items only through vanilla's recipe book. It sends one `PlaceRecipe` for a recipe the server sent you.
- For any other recipe, the `+` button only shows it as a ghost in the grid. BEI never clicks items around for you.
- Cheat mode sends `/give` only when the server's command tree offers it.

BEI asks for `server.remote` so its client module stays on when you play on servers that aren't your own.

The ore, drop and trade pages show vanilla data. A server's own datapacks can't be seen from the client.

## Adding your own

BEI reads four kinds of data files from every loaded mod, so any mod can describe its own menus and recipe types, or extend anyone else's. No code is needed: BEI draws what the files describe.

```text
data/<ns>/crafting_layout/*.json    a menu announces itself as a crafting menu
data/<ns>/recipe_category/*.json    how the recipe screen draws recipes of some types
data/<ns>/recipe_catalyst/*.json    the blocks and items that make a category's recipes
data/<ns>/info/*.json               text about items and fluids: the "Information" category
```

Values of the mod's own config can be used in these files with `{"$config": "option"}`; they are resolved when BEI reads them.

### Crafting layouts

A layout tells BEI which slots of a menu are the input grid, the result and the player's inventory. With it, the menu counts as a crafting menu: the `+` button can fill it. BEI ships vanilla's menus in this format: the inventory, crafting table, furnaces, crafter, stonecutter, smithing table, brewing stand and anvil.

`data/hello/crafting_layout/workbench.json`:

```json
{
  "menu": "minecraft:crafting",
  "title": "container.hello.workbench",
  "grid": { "width": 3, "height": 3, "first_slot": 1 },
  "result": 0,
  "inventory": { "first_slot": 10, "count": 36 },
  "recipe_types": ["minecraft:crafting"],
  "book": "crafting"
}
```

| Field | Effect |
| --- | --- |
| `menu` | The menu type, as vanilla names it (`minecraft:generic_9x3`, `minecraft:crafting` ...); `minecraft:inventory` for the player's own. Without a namespace, `minecraft`. |
| `title` | Optional. Only menus with this title: shown text or a translation key. Use it when a server module opens a vanilla menu type for your own crafting block. |
| `grid` | The input grid: `width`, `height`, and the menu slot of its top left cell. The cells follow row by row. |
| `inputs` | Instead of `grid`: the input slots, for inputs that aren't a grid. |
| `result` | Optional. The result slot. |
| `inventory` | The first slot of the player's inventory in this menu, and how many there are (default 36). |
| `recipe_types` | The recipe types this menu makes. Only these can be moved in. |
| `book` | Optional. The vanilla recipe book shown beside it: `crafting`, `furnace`, `blast_furnace`, `smoker`. |
| `click_areas` | Optional. "Show recipes" areas: `x`, `y`, `width`, `height` from the menu's top left corner, and `recipe_types` (default the layout's). A click there shows every recipe of those types, as JEI's recipe click areas. |
| `menu_width` | Optional. The menu's own width (default 176), so click areas stay put when the recipe book opens on its left. |

For an open menu, a layout with a matching title wins. Next comes another mod's layout without a title, then BEI's own.

Items are moved only through vanilla's `PlaceRecipe`, for recipes the server sent in its recipe book. Any other recipe is shown as a ghost in the grid: a shaped recipe placed as vanilla's recipe book places it (centred when it is under half the grid), a shapeless one row by row, loose `inputs` in order.

### Recipe categories

A category is one tab of the recipe screen. It lays out every recipe of its types in a box of `width x height` GUI pixels.

`data/hello/recipe_category/smelting.json`:

```json
{
  "title": "hello.category.smelting",
  "icon": "furnace",
  "recipe_types": ["minecraft:smelting"],
  "width": 82,
  "height": 54,
  "order": 10,
  "slots": [
    { "role": "input", "x": 1, "y": 1 },
    { "role": "output", "x": 61, "y": 19, "big": true }
  ],
  "widgets": [
    { "type": "sprite", "sprite": "bei:recipe_arrow", "x": 26, "y": 17, "width": 22, "height": 16 },
    { "type": "progress", "sprite": "bei:recipe_arrow_filled",
      "x": 26, "y": 17, "width": 22, "height": 16, "ticks_value": "cooking_time" },
    { "type": "text", "text": "hello.category.experience", "value": "experience",
      "format": "float", "hide_zero": true, "x": 82, "y": 0, "align": "right", "color": "#808080" }
  ]
}
```

| Field | Effect |
| --- | --- |
| `title` | A translation key. |
| `icon` | The tab's item. |
| `recipe_types` | The recipe types it shows. |
| `width`, `height` | The size of one recipe, in GUI pixels. |
| `order` | Tabs sort by it, lowest first (default 0), then by id. |
| `slot_frames` | Draw JEI's slot background under each slot (default true): `bei:slot`, or `bei:output_slot` for `big` ones. Turn it off when a texture already has them. |
| `slots` | Where the recipe's items go. |
| `widgets` | What is drawn besides the slots, in order, below the slots. |

#### Slots

| Field | Effect |
| --- | --- |
| `role` | `input`, `output` or `render_only`: JEI's render-only slot, showing the first input of every recipe of its `recipe_type` (a furnace's fuels) instead of the recipe's own. |
| `index` | The first input or output this slot shows (default 0). |
| `x`, `y` | The top left corner of the 18x18 slot (the item sits 1 pixel in). |
| `columns`, `rows` | A block of consecutive slots, starting at `index`. |
| `grid` | `[width, height]`: a crafting grid; every cell gets a background. A 3x3 grid places recipes as JEI does (a recipe one wide or high in the middle column or row, a shapeless one in the smallest square that holds it); other grids as vanilla's crafting grid. |
| `big` | The 26x26 output background instead of the 18x18 one. |
| `frame` | `true` or `false`: this slot's background whatever `slot_frames` says. |
| `recipe_type` | A `render_only` slot's recipe type. |
| `note` | A translation key heading the slot's tooltip lines in gold italics, as JEI's "Any Fuel". |

A slot with several items cycles through them once a second; Shift stops it. Drops carry a chance, an amount range and notes; these show in the slot's tooltip, and a range replaces the count. The slot under the mouse gets vanilla's slot highlight. Inputs the player lacks get a red wash while the mouse is on the recipe's `+` button, when the open menu can make the recipe.

#### Widgets

| `type` | Fields | Draws |
| --- | --- | --- |
| `texture` | `texture`, `x`, `y`, `u`, `v`, `width`, `height`, `texture_width`/`texture_height` (default 256) | A part of a texture, as vanilla's `blit`. |
| `sprite` | `sprite`, `x`, `y`, `width`, `height` | A GUI sprite. |
| `progress` | `sprite`, `x`, `y`, `width`, `height`, `direction` (`right`/`up`/`left`/`down`), `ticks` or `ticks_value`, `shrink`, `steps` | A sprite that fills over that many ticks, then starts over. With `shrink` it empties instead (JEI's burning flame); `steps` lists the lengths it jumps through, each for an equal share of the ticks (JEI's brewing bubbles). |
| `text` | `text`, `x`, `y`, `value`, `divide` (default 1), `format` (`plain`/`integer`/`float`), `hide_zero`, `fallback`, `single`, `align` (`left`/`center`/`right`), `color` (default `#404040`), `shadow` | A translated text; `%s` takes the recipe's value, divided by `divide`: up to two decimals, cut to a whole number, or always with a decimal (`1.0`, as Java writes floats). Without the value, `%s` takes `fallback`, or without one the text is left out; with `hide_zero` it is left out while the value is zero or less. `single` is the text instead while the value is 1 ("Smelts 1 item"). |
| `graph` | `x`, `y`, `width`, `height`, `color` (default `#3FA0FF`) | The recipe's graph as columns, its range below; the tooltip names the y and value under the mouse. |
| `entity` | `x`, `y`, `width`, `height` | The recipe's entity turning toward the mouse with its name beside it; only the name when the box is lower than 16 pixels. |
| `shapeless` | `x`, `y` (default the top right corner), `sprite` (default `bei:icons/shapeless_icon_v2`) | JEI's 8x8 marker, shown only for a crafting recipe without a shape, with a tooltip. |
| `lines` | `x`, `y`, `width` (default the rest of the category), `spacing` (default 2), `color` (default `#000000`) | The recipe's text lines, one under the other: an information page. Pages are wrapped to `width` and split to fit the category's height. |

Values that recipes carry:

| Recipe type | Values |
| --- | --- |
| `minecraft:smelting`, `blasting`, `smoking`, `campfire_cooking` | `cooking_time` (ticks), `experience` |
| `minecraft:brewing` | `brewing_steps`: the fewest brews from a water bottle, when it leads there |
| `minecraft:smelting_fuel`, `smoking_fuel`, `blasting_fuel` | `burn_time` (ticks), `smelt_count`: how many 200 tick recipes it cooks at that furnace's speed |
| `minecraft:compostable` | `chance`: whole percent, rounded down |
| `minecraft:anvil` | `cost`: the level cost |
| `melon:trading` | `level` (not for the wandering trader), `max_uses`, `xp` |

#### Recipe types

| Type | Recipes |
| --- | --- |
| `minecraft:crafting` | Shaped, shapeless and transmute recipes; the special ones by example. |
| `minecraft:smelting`, `blasting`, `smoking`, `campfire_cooking` | Cooking. |
| `minecraft:stonecutting` | Stonecutter. |
| `minecraft:smithing` | Smithing transform and trim. |
| `minecraft:brewing` | Potion brewing: inputs ingredient, then the potion. |
| `minecraft:smelting_fuel`, `smoking_fuel`, `blasting_fuel` | Fuels with their burn time in a furnace, smoker and blast furnace. |
| `minecraft:compostable` | Items a composter takes, with their chance. |
| `minecraft:anvil` | Repairs and enchanted books: left, right, result. A use whose levels cost differently comes as one recipe per level. |
| `minecraft:grindstone` | Repairs and disenchanting: top, bottom, result. |
| `melon:world_gen` | Ores: blocks per chunk at each y, as a graph. |
| `melon:block_drops` | Loot tables of blocks; the input is the block. |
| `melon:mob_drops` | Loot tables of entities; the input is the spawn egg, the entity is the mob. |
| `melon:chest_loot` | Loot tables of structure chests; the input is the container. |
| `melon:trading` | Villager and wandering trader trades; the entity is the trader. |
| `bei:information` | Information pages: the item or fluid is both input and output, so the page shows among its recipes and its uses. |

The `melon:*` types are on while the "Ores, drops and trades" option is. They show what the client knows: a server's own datapacks can't be seen.

### Recipe catalysts

`data/hello/recipe_catalyst/smelting.json`:

```json
{ "category": "hello:smelting", "items": ["furnace", "hello:kiln"] }
```

The items show in a column left of the recipe window, as JEI's crafting stations. Their uses list the category's recipes; a click on one in the recipe window shows that category alone. Catalysts of all mods add up.

### Information

`data/hello/info/kiln.json`:

```json
{ "items": ["hello:kiln", "#hello:kilns"], "fluids": ["hello:slag"], "text": ["hello.info.kiln", "hello.info.kiln.fuel"] }
```

| Field | Effect |
| --- | --- |
| `items` | Item ids, or `#tag` for every item of a tag. They share one slot and cycle. |
| `fluids` | Fluid ids; each gets pages of its own. |
| `text` | Translation keys or plain text, one paragraph each. |

The text is wrapped to the `lines` widget of the category showing `bei:information` (BEI's is 160 pixels wide and holds nine lines) and split into as many pages as it needs, as JEI's ingredient info.
