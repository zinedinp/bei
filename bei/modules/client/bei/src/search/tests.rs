use pumpkin_mod_client::catalog::Entry;

use super::Query;
use crate::settings::{PrefixMode, SearchModes};
use crate::stacks::stack;

fn entry(id: &str, name: &str, tooltip: &[&str], tags: &[&str]) -> Entry {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    Entry {
        stack: stack(id, 1),
        name: name.to_owned(),
        tooltip: tooltip.iter().map(|l| (*l).to_owned()).collect(),
        namespace: namespace.to_owned(),
        path: path.to_owned(),
        mod_name: "Minecraft".to_owned(),
        max_stack: 64,
        tags: tags.iter().map(|t| (*t).to_owned()).collect(),
        tabs: vec!["combat".to_owned()],
        creative: true,
        colors: Vec::new(),
    }
}

fn finds(query: &str, entry: &Entry) -> bool {
    Query::parse(query, SearchModes::default()).matches(entry)
}

#[test]
fn words_alternatives_exclusions_and_phrases() {
    let sword = entry(
        "minecraft:diamond_sword",
        "diamond sword",
        &["when in main hand:"],
        &["minecraft:swords"],
    );
    assert!(finds("diamond", &sword));
    assert!(finds("DIA swo", &sword));
    assert!(!finds("dia axe", &sword));
    assert!(finds("axe | swo", &sword));
    assert!(!finds("-dia", &sword));
    assert!(finds("-axe", &sword));
    assert!(finds("\"diamond sword\"", &sword));
    assert!(!finds("\"sword diamond\"", &sword));
    assert!(finds("", &sword));
    assert!(Query::parse("  | ", SearchModes::default()).is_empty());
}

#[test]
fn prefixes_follow_their_modes() {
    let sword = entry(
        "minecraft:diamond_sword",
        "diamond sword",
        &["when in main hand:"],
        &["minecraft:swords"],
    );
    assert!(finds("@minecraft", &sword));
    let mut marked = entry("bei:marker", "marker", &[], &[]);
    marked.mod_name = "Barely Enough Items".to_owned();
    assert!(finds("@enough", &marked), "the shown mod name, any case");
    assert!(finds("@bei", &marked));
    assert!(finds("#swords", &sword));
    assert!(!finds("swords", &sword), "tags need their prefix");
    assert!(
        finds("main hand", &sword),
        "tooltips count without a prefix"
    );
    assert!(finds("$main", &sword));
    assert!(
        !finds("%combat", &sword),
        "tabs are off: the prefix is a plain character"
    );
    assert!(!finds("&diamond", &sword), "ids are off by default");
    let modes = SearchModes {
        id: PrefixMode::Enabled,
        tab: PrefixMode::RequirePrefix,
        ..SearchModes::default()
    };
    assert!(Query::parse("&mond_sw", modes).matches(&sword));
    assert!(Query::parse("ft:diamond", modes).matches(&sword));
    assert!(Query::parse("%combat", modes).matches(&sword));
    assert!(!Query::parse("combat", modes).matches(&sword));
    assert!(!Query::parse("-#swords", SearchModes::default()).matches(&sword));
}

#[test]
fn filter_keeps_order_and_skips_hidden() {
    let entries = vec![
        entry("minecraft:stone", "stone", &[], &[]),
        entry("minecraft:stone_sword", "stone sword", &[], &[]),
        entry("minecraft:dirt", "dirt", &[], &[]),
    ];
    let query = Query::parse("stone", SearchModes::default());
    assert_eq!(query.filter(&entries, |_| true), [0, 1]);
    assert_eq!(query.filter(&entries, |e| e.path != "stone"), [1]);
}

#[test]
fn tags_with_namespaces_and_material_tags() {
    let ingot = entry(
        "minecraft:iron_ingot",
        "iron ingot",
        &[],
        &[
            "c:ingots",
            "melon:ingots/iron",
            "minecraft:beacon_payment_items",
        ],
    );
    for query in [
        "#melon:ingots/iron",
        "#ingots/iron",
        "#c:ingots",
        "#beacon",
        "#iron",
    ] {
        assert!(finds(query, &ingot), "{query}");
    }
    assert!(!finds("#ingots/gold", &ingot));
    assert!(!finds("#melon:nuggets", &ingot));
}

#[test]
fn colours_search_with_their_prefix() {
    let mut ruby = entry("m:ruby", "ruby", &[], &[]);
    ruby.colors = vec![0xE0_1020, 0x40_0000];
    assert!(finds("^red", &ruby));
    assert!(!finds("^blue", &ruby));
    assert!(!finds("red", &ruby), "colours need their prefix by default");
    assert!(finds("-^green", &ruby));
    let modes = SearchModes {
        color: PrefixMode::Enabled,
        ..SearchModes::default()
    };
    assert!(Query::parse("red", modes).matches(&ruby));
    let off = SearchModes {
        color: PrefixMode::Disabled,
        ..SearchModes::default()
    };
    assert!(
        !Query::parse("^red", off).matches(&ruby),
        "a plain character then"
    );
}
