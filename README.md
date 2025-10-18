# Small World Mapper
This program is meant to take Yu-Gi-Oh cards and create a map for the card Small World.

It takes the following effect and turns it into a graph:
> Reveal 1 monster in your hand, choose 1 monster from your Deck that has exactly 1 of the same Type, Attribute, Level, ATK or DEF, and banish the revealed monster from your hand face-down. Then add, from the Deck to your hand, 1 monster that has exactly 1 of the same Type, Attribute, Level, ATK or DEF as the monster chosen from your Deck, and banish the card chosen from the Deck face-down. You can only activate 1 "Small World" per turn.
Written in Rust as a way to practice it.

You can run it by creating a list of monsters with their stats, as formatted within `decks/sample.toml` and run it with a parameter.

This command will run the program using cargo and with `decks/sample.toml` as a parameter:
```
cargo run .\decks\sample.toml
```

This command will build the program and you can run the result:
```
cargo build --release
.\target\release\small-world.exe .\decks\sample.toml
```