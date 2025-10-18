use super::card;

pub fn can_travel(chosen: &card::Card, next: &card::Card) -> bool {
    let criteria: Vec<fn(&card::Card, &card::Card) -> bool>  = vec![
        matches_attribute,
        matches_level,
        matches_monster_type,
        matches_attack,
        matches_defense
    ];

    let matched = criteria.iter().fold(
        SmallWorldEligibility::None,
        |status, func| next_status(status, func(chosen, next))
    );

    return is_good(matched);
}

#[derive(Clone, Copy)]
enum SmallWorldEligibility {
    None,
    One,
    Many
}

fn is_good(status: SmallWorldEligibility) -> bool {
    match status {
        SmallWorldEligibility::None => false,
        SmallWorldEligibility::One => true,
        SmallWorldEligibility::Many => false,
    }
}

fn next_status(status: SmallWorldEligibility, matched: bool) -> SmallWorldEligibility {
    if matched {
        match status {
            SmallWorldEligibility::None => SmallWorldEligibility::One,
            SmallWorldEligibility::One => SmallWorldEligibility::Many,
            SmallWorldEligibility::Many => SmallWorldEligibility::Many,
        }
    } else {
        status
    }
}

fn matches_attribute(chosen: &card::Card, next: &card::Card) -> bool {
    chosen.attribute == next.attribute
}

fn matches_level(chosen: &card::Card, next: &card::Card) -> bool {
    chosen.level == next.level
}

fn matches_monster_type(chosen: &card::Card, next: &card::Card) -> bool {
    chosen.monster_type == next.monster_type
}

fn matches_attack(chosen: &card::Card, next: &card::Card) -> bool {
    chosen.attack == next.attack
}

fn matches_defense(chosen: &card::Card, next: &card::Card) -> bool {
    chosen.defense == next.defense
}