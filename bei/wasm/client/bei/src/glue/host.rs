//! The module as Melon loads it: reads the host's data into the state,
//! hands it events, runs the actions it asks for and sets the panels.

use std::path::Path;

use pumpkin_mod_client::events::Event;
use pumpkin_mod_client::inventory::GameMode;
use pumpkin_mod_client::panel::Layer;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::text_field::FieldSpec;
use pumpkin_mod_client::{
    Module, actions, catalog, config, data, icons, inventory, item_uses, key_mappings, loot_tables,
    menu, ore_generation, panel, registry, text, text_field, trades,
};

use super::state::Bei;
use super::{Action, Host};
use crate::categories::{Categories, Category};
use crate::cheat::Give;
use crate::layouts::Layouts;
use crate::recipes::index::RecipeIndex;
use crate::recipes::{Recipe, brewing, resources, uses};
use crate::settings::Settings;
use crate::text::Lang;

/// Where WASI puts `config/bei/`.
const DATA: &str = "data";

struct Calls;

impl Lang for Calls {
    fn tr(&self, key: &str, args: &[String]) -> String {
        text::translate(key, args)
    }

    fn width(&self, line: &str) -> f32 {
        text::width(line)
    }
}

impl Host for Calls {
    fn main_inventory(&self) -> Vec<ItemStack> {
        inventory::main()
    }

    fn creative(&self) -> bool {
        inventory::mode() == GameMode::Creative
    }

    fn has_command(&self, name: &str) -> bool {
        inventory::has_command(name)
    }

    fn bound_key(&self, name: &str) -> Option<String> {
        key_mappings::bound_key(name)
    }
}

#[derive(Default)]
struct Client {
    bei: Option<Bei>,
    catalog_revision: u64,
    /// Ores, drops and trades: they don't change with the recipe book.
    resources: Option<Vec<Recipe>>,
    /// Fuels, compostables, anvil and grindstone uses, from the item data.
    uses: Option<Vec<Recipe>>,
    /// The stacks whose icons were warmed last.
    warmed: Vec<ItemStack>,
}

fn settings() -> Settings {
    Settings::read(&|id| config::get(id))
}

fn report(errors: &[String]) {
    for error in errors {
        eprintln!("BEI: {error}");
    }
}

/// Every mod's layouts, categories and catalysts.
fn load_data(bei: &mut Bei) {
    let files = |kind: &str| data::files(kind);
    let layouts = files("crafting_layout");
    let (parsed, errors) = Layouts::parse(
        layouts
            .iter()
            .map(|f| (f.owner.as_str(), f.id.as_str(), f.json.as_str())),
    );
    bei.layouts = parsed;
    report(&errors);
    let categories = files("recipe_category");
    let catalysts = files("recipe_catalyst");
    let (parsed, errors) = Categories::parse(
        categories.iter().map(|f| (f.id.as_str(), f.json.as_str())),
        catalysts.iter().map(|f| (f.id.as_str(), f.json.as_str())),
    );
    bei.categories = parsed;
    report(&errors);
}

impl Client {
    fn load_catalog(&mut self, bei: &mut Bei) {
        let revision = catalog::revision();
        if bei.entries.is_empty() || revision != self.catalog_revision {
            self.catalog_revision = revision;
            bei.set_entries(catalog::entries());
        }
    }

    fn load_recipes(&mut self, bei: &mut Bei) {
        let mut recipes: Vec<Recipe> = registry::all()
            .into_iter()
            .map(Recipe::of_registry)
            .collect();
        brewing::add_steps(&mut recipes);
        if bei.settings.resources {
            let entries = &bei.entries;
            let resources = self.resources.get_or_insert_with(|| {
                let known = |id: &str| entries.iter().any(|e| e.stack.id == id);
                let mut list = resources::ores(&ore_generation::ores());
                list.extend(resources::loot(&loot_tables::tables(), &known));
                list.extend(resources::trades(&trades::offers()));
                list
            });
            recipes.extend(resources.iter().cloned());
        }
        let vanilla = self.uses.get_or_insert_with(|| {
            let mut list = uses::fuels(&item_uses::fuels());
            list.extend(uses::compostables(&item_uses::compostables()));
            list.extend(uses::anvil(&item_uses::anvil()));
            list.extend(uses::grindstone(&item_uses::grindstone()));
            list
        });
        recipes.extend(vanilla.iter().cloned());
        let listed = bei
            .categories
            .list()
            .iter()
            .flat_map(Category::listed_types);
        bei.index = RecipeIndex::new(recipes).with_lists(listed);
    }

    /// Runs what the state asked for.
    fn run(bei: &Bei, actions: Vec<Action>) {
        for action in actions {
            let result = match action {
                Action::Sound(id) => {
                    actions::sound(id);
                    Ok(())
                }
                Action::Place {
                    container,
                    recipe,
                    max,
                } => actions::place_recipe(container, recipe, max),
                Action::Ghost { container, slots } => {
                    actions::ghost(container, &slots);
                    Ok(())
                }
                Action::Give(Give::CreativeSlot { slot, stack }) => {
                    actions::creative_slot(slot, &stack)
                }
                Action::Give(Give::Carry(stack)) => actions::carry(&stack),
                Action::Give(Give::Command(command)) => actions::command(&command),
                Action::SetConfig(id, value) => config::set(id, &value),
                Action::OpenConfig => actions::open_config(),
                Action::FocusSearch => {
                    bei.field.iter().for_each(|&f| text_field::focus(f, true));
                    Ok(())
                }
                Action::BlurSearch => {
                    bei.field.iter().for_each(|&f| text_field::focus(f, false));
                    Ok(())
                }
                Action::SetSearch(value) => {
                    bei.field
                        .iter()
                        .for_each(|&f| text_field::set_value(f, &value));
                    Ok(())
                }
                Action::SearchColor(color) => {
                    bei.field
                        .iter()
                        .for_each(|&f| text_field::set_color(f, color));
                    Ok(())
                }
            };
            if let Err(e) = result {
                eprintln!("BEI: {e}");
            }
        }
    }

    /// Sets both layers and warms the icons on show.
    fn show(&mut self) {
        let Some(bei) = &self.bei else {
            return;
        };
        match bei.beside(&Calls) {
            Some(content) => panel::set(Layer::BesideMenu, &content),
            None => panel::clear(Layer::BesideMenu),
        }
        let stock = if bei.screen.is_some() {
            bei.stock(inventory::main(), &menu::slots())
        } else {
            Vec::new()
        };
        match bei.over(&Calls, &stock) {
            Some(content) => panel::set(Layer::OverMenu, &content),
            None => panel::clear(Layer::OverMenu),
        }
        let stacks = bei.page_stacks();
        let same = stacks.len() == self.warmed.len()
            && stacks
                .iter()
                .zip(&self.warmed)
                .all(|(a, b)| crate::stacks::same(a, b));
        if !same {
            icons::warm(&stacks);
            self.warmed = stacks;
        }
    }
}

impl Module for Client {
    fn init(&mut self) -> Result<(), String> {
        let mut bei = Bei::new(Path::new(DATA));
        bei.set_settings(settings());
        load_data(&mut bei);
        self.load_catalog(&mut bei);
        self.load_recipes(&mut bei);
        // JEI's search field has no hint (`GuiTextFieldFilter`).
        bei.field = Some(text_field::create(&FieldSpec {
            hint: String::new(),
            max_length: 128,
        }));
        let actions = menu::current().map_or_default(|m| bei.handle(Event::Menu(m), &Calls));
        Self::run(&bei, actions);
        self.bei = Some(bei);
        self.show();
        Ok(())
    }

    fn handle(&mut self, events: Vec<Event>) {
        let Some(mut bei) = self.bei.take() else {
            return;
        };
        let mut changed = false;
        for event in events {
            match event {
                Event::Tick => continue,
                Event::Config => {
                    let before = bei.settings.resources;
                    bei.set_settings(settings());
                    if before != bei.settings.resources {
                        self.load_recipes(&mut bei);
                    }
                }
                Event::Language => self.load_catalog(&mut bei),
                Event::Recipes => self.load_recipes(&mut bei),
                event => {
                    if matches!(event, Event::Menu(_)) {
                        self.load_catalog(&mut bei);
                    }
                    let actions = bei.handle(event, &Calls);
                    Self::run(&bei, actions);
                }
            }
            changed = true;
        }
        if changed {
            bei.filter();
            if let Some(color) = bei.search_color_change() {
                Self::run(&bei, vec![Action::SearchColor(color)]);
            }
        }
        self.bei = Some(bei);
        if changed {
            self.show();
        }
    }
}

/// The exports `register_module!` generates.
#[allow(
    clippy::unused_async_trait_impl,
    reason = "register_module! generates async exports that finish at once"
)]
mod export {
    pumpkin_mod_client::register_module!(super::Client);
}
