mod small_world;
mod card;
mod toml;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 1 {
        println!("Please provide a filename");
    }

    let filename = args[1].to_string();
    let cards = toml::load(filename).unwrap();
    
    for chosen in &cards {
        println!("{}", chosen.title);
        for between in &cards {
            if small_world::can_travel(chosen, between) {
                let targets: Vec<&card::Card> = cards.iter()
                    .filter(|target| small_world::can_travel(between, target) && chosen.title != target.title)
                    .collect();

                if targets.len() > 0 {
                    println!("\t{}", between.title);
                    targets.iter().for_each(|target| println!("\t\t-> {}", target.title));
                }
            }
        }
    }
}
