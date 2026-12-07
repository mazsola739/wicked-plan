//! `offline <file>`: the game list and every game's opening view as one JSON file, for the page when
//! no server answers (GitHub Pages): it still shows the picker, the rules and each game's opening
//! screen. `bun run build` writes it to apps/web/public/offline.json.

use serde_json::{Map, Value, json};
use wp_rules::{PREVIEW_SEED, YOU, catalogue, new_table};

fn offline() -> Value {
    let previews: Map<String, Value> =
        catalogue().into_iter().filter_map(|g| new_table(g.id, PREVIEW_SEED).ok().map(|s| (g.id.to_string(), s.view(YOU)))).collect();
    json!({ "catalogue": catalogue(), "previews": previews })
}

fn main() {
    let Some(file) = std::env::args().nth(1) else {
        eprintln!("Usage: offline <file>");
        std::process::exit(2);
    };
    if let Err(e) = std::fs::write(&file, offline().to_string()) {
        eprintln!("Cannot write {file}: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_every_game_and_its_opening_view() {
        let data = offline();
        let games = data["catalogue"].as_array().map_or(0, Vec::len);
        assert_eq!(games, catalogue().len());
        assert_eq!(data["previews"].as_object().map_or(0, Map::len), games);
    }
}
