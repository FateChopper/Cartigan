//! The games with Pokémon in them.

use super::super::super::sheet::Region::America;
use super::super::super::{Bus, Gauge, Goal, Mate, Memory, Page, Part, Sheet, Stock};
use super::super::once;
use super::{ADVANCE, follow, twice};

pub(super) const EMERALD: Sheet = Sheet {
    name: "Pokémon Emerald",
    systems: ADVANCE,
    titles: &["pokemon emerald version"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BPEE"],
    ask: |memory| JADE.ask(memory),
    read: |memory| JADE.read(memory),
    source: "github.com/pret/pokeemerald, pokeemerald.sym, include/global.h and include/pokemon.h",
};

pub(super) const FIRE_RED: Sheet = Sheet {
    name: "Pokémon FireRed",
    systems: ADVANCE,
    titles: &["pokemon firered version", "pokemon fire red version", "pokemon fire red"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BPRE"],
    ask: |memory| KANTO.ask(memory),
    read: |memory| KANTO.read(memory),
    source: "github.com/pret/pokefirered, pokefirered.sym, include/global.h and include/pokemon.h",
};

pub(super) const LEAF_GREEN: Sheet = Sheet {
    name: "Pokémon LeafGreen",
    systems: ADVANCE,
    titles: &["pokemon leafgreen version", "pokemon leaf green version", "pokemon leaf green"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BPGE"],
    ask: |memory| KANTO.ask(memory),
    read: |memory| KANTO.read(memory),
    source: "github.com/pret/pokefirered, pokeleafgreen.sym, include/global.h and \
             include/pokemon.h",
};

pub(super) const RUBY: Sheet = Sheet {
    name: "Pokémon Ruby",
    systems: ADVANCE,
    titles: &["pokemon ruby version"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AXVE"],
    ask: |memory| HOENN.ask(memory),
    read: |memory| HOENN.read(memory),
    source: "github.com/pret/pokeruby, pokeruby.sym, include/global.h and include/pokemon.h",
};

pub(super) const SAPPHIRE: Sheet = Sheet {
    name: "Pokémon Sapphire",
    systems: ADVANCE,
    titles: &["pokemon sapphire version"],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["AXPE"],
    ask: |memory| HOENN.ask(memory),
    read: |memory| HOENN.read(memory),
    source: "github.com/pret/pokeruby, pokesapphire.sym, include/global.h and include/pokemon.h",
};

pub(super) const RESCUE: Sheet = Sheet {
    name: "Pokémon Mystery Dungeon: Red Rescue Team",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["B24E"],
    ask: rescue_parts,
    read: rescue,
    source: "github.com/pret/pmd-red, its symbols, include/structs/str_dungeon.h, \
             include/structs/dungeon_entity.h and include/structs/str_pokemon.h",
};

pub(super) const PINBALL: Sheet = Sheet {
    name: "Pokémon Pinball: Ruby & Sapphire",
    systems: ADVANCE,
    titles: &[],
    bus: Bus::Advance,
    regions: &[America],
    codes: &["BPPE"],
    ask: |memory| {
        twice(memory, &[(TABLE, 8), (BALL, 4)], || match follow(memory, BALL, 0x5f2) {
            Some(own) => vec![(own + 0x30, 0x1c), (own + 0x192, 1), (own + 0x5f0, 2)],
            None => Vec::new(),
        })
    },
    read: pinball,
    source: "github.com/pret/pokepinballrs, sym_ewram.txt, include/global.h and include/main.h",
};

/// Where a game keeps one of its two blocks.
enum Block {
    At(u32),
    /// It moves, and this is where the game keeps its address.
    Behind(u32),
}

/// Where the main games have what a page needs. They are one family.
struct Places {
    /// Money, coins and what happened.
    first: Block,
    /// The player, the Pokédex and the time.
    second: Block,
    count: u32,
    party: u32,
    /// What the game knows about the map around the player.
    map: u32,
    money: u32,
    /// The bytes with the badges, and how far they are from the lowest bit.
    badges: (u32, u32),
    /// What money and coins are mixed with, in the second block.
    key: Option<u32>,
    badge_names: &'static [&'static str; 8],
    place: fn(u8) -> &'static str,
}

static JADE: Places = Places {
    first: Block::Behind(0x0300_5d8c),
    second: Block::Behind(0x0300_5d90),
    count: 0x0202_44e9,
    party: 0x0202_44ec,
    map: 0x0203_7318,
    money: 0x490,
    badges: (0x1270 + 0x10c, 7),
    key: Some(0xac),
    badge_names: &HOENN_BADGES,
    place: emerald_place,
};

static KANTO: Places = Places {
    first: Block::Behind(0x0300_5008),
    second: Block::Behind(0x0300_500c),
    count: 0x0202_4029,
    party: 0x0202_4284,
    map: 0x0203_6dfc,
    money: 0x290,
    badges: (0xee0 + 0x104, 0),
    key: Some(0xf20),
    badge_names: &["Boulder", "Cascade", "Thunder", "Rainbow", "Soul", "Marsh", "Volcano", "Earth"],
    place: kanto_place,
};

static HOENN: Places = Places {
    first: Block::At(0x0202_5734),
    second: Block::At(0x0202_4ea4),
    count: 0x0300_4350,
    party: 0x0300_4360,
    map: 0x0202_e828,
    money: 0x490,
    badges: (0x1220 + 0x100, 7),
    key: None,
    badge_names: &HOENN_BADGES,
    place: hoenn_place,
};

const HOENN_BADGES: [&str; 8] =
    ["Stone", "Knuckle", "Dynamo", "Heat", "Balance", "Feather", "Mind", "Rain"];

/// How much memory each of the team takes.
const MON: u32 = 100;

impl Places {
    fn ask(&self, memory: &Memory) -> Vec<Part> {
        let mut first =
            vec![(self.count, 1), (self.party, 300), (self.party + 300, 300), (self.map, 0x18)];
        for block in [&self.first, &self.second] {
            if let Block::Behind(at) = block {
                first.push((*at, 4));
            }
        }
        twice(memory, &first, || {
            let Some((first, second)) = self.blocks(memory) else {
                return Vec::new();
            };
            let mut parts =
                vec![(first + self.money, 6), (first + self.badges.0, 2), (second + 0xe, 0x4e)];
            parts.extend(self.key.map(|key| (second + key, 4)));
            parts
        })
    }

    fn blocks(&self, memory: &Memory) -> Option<(u32, u32)> {
        let find = |block: &Block, count: u32| match block {
            Block::At(at) => Some(*at),
            Block::Behind(at) => follow(memory, *at, count),
        };
        let first = find(&self.first, self.badges.0 + 2)?;
        Some((first, find(&self.second, self.key.unwrap_or(0x58) + 4)?))
    }

    fn read(&self, memory: &Memory) -> Option<Page> {
        // Before a game goes on there is no map around the player. A real one is on the cartridge.
        if !(0x0800_0000..0x0a00_0000).contains(&memory.long(self.map)?) {
            return None;
        }
        let (first, second) = self.blocks(memory)?;
        let count = memory.byte(self.count).filter(|count| *count <= 6)?;
        let team: Option<Vec<_>> =
            (0..u32::from(count)).map(|own| mon(memory, self.party + own * MON)).collect();
        let key = self.key.map_or(Some(0), |own| memory.long(second + own))?;
        let money = memory.long(first + self.money)? ^ key;
        let coins = u32::from(memory.word(first + self.money + 4)?) ^ (key & 0xffff);
        let time = |own: u32| memory.byte(second + own);
        let hours = memory.word(second + 0xe)?;
        if money > 999_999 || coins > 9999 || hours > 999 || time(0x10)? > 59 || time(0x11)? > 59 {
            return None;
        }
        let caught: u32 =
            memory.bytes(second + 0x28, 0x34)?.iter().map(|byte| byte.count_ones()).sum();
        let mut gauges = vec![Gauge::count("Money", money), Gauge::count("Caught", caught)];
        if coins > 0 {
            gauges.push(Gauge::count("Coins", coins));
        }
        gauges.push(Gauge::count("Hours played", hours));
        let badges = memory.word(first + self.badges.0)? >> self.badges.1;
        let goals = (0..8).zip(self.badge_names);
        let goals = goals.map(|(own, name)| Goal { name, done: badges >> own & 1 != 0 }).collect();
        let place = (self.place)(memory.byte(self.map + 0x14)?).to_owned();
        Some(Page { place, gauges, team: team?, goals, ..Page::default() })
    }
}

/// One of the team, or nothing where none can be.
fn mon(memory: &Memory, at: u32) -> Option<Mate> {
    let kind = memory.byte(at + 0x13)?;
    if kind & 4 != 0 {
        // What is in an egg is for the player to find out.
        return Some(Mate { name: "Egg".to_owned(), level: 0, health: Stock { now: 0, most: 0 } });
    }
    let level = memory.byte(at + 0x54)?;
    let health = Stock { now: memory.word(at + 0x56)?, most: memory.word(at + 0x58)? };
    let sound = kind & 3 == 2 && (1..=100).contains(&level);
    if !sound || !(1..1000).contains(&health.most) || health.now > health.most {
        return None;
    }
    let japanese = memory.byte(at + 0x12)? == 1;
    let name: String =
        memory.bytes(at + 8, 10)?.iter().take_while(|own| **own != 0xff).map(letter).collect();
    let name = name.trim();
    // One from Japan has letters that mean others here.
    let name = if japanese || name.is_empty() { "Pokémon" } else { name };
    Some(Mate { name: name.to_owned(), level: level.into(), health })
}

/// The letters of the western editions, in the order that the games number them.
fn letter(own: &u8) -> char {
    const FIRST: [char; 0x2a] = [
        ' ', 'À', 'Á', 'Â', 'Ç', 'È', 'É', 'Ê', 'Ë', 'Ì', '?', 'Î', 'Ï', 'Ò', 'Ó', 'Ô', 'Œ', 'Ù',
        'Ú', 'Û', 'Ñ', 'ß', 'à', 'á', '?', 'ç', 'è', 'é', 'ê', 'ë', 'ì', '?', 'î', 'ï', 'ò', 'ó',
        'ô', 'œ', 'ù', 'ú', 'û', 'ñ',
    ];
    let from = |start: u8, first: u8| char::from(start + (own - first));
    match own {
        0..=0x29 => FIRST[usize::from(*own)],
        0xa1..=0xaa => from(b'0', 0xa1),
        0xbb..=0xd4 => from(b'A', 0xbb),
        0xd5..=0xee => from(b'a', 0xd5),
        0xab => '!',
        0xac => '?',
        0xad => '.',
        0xae => '-',
        0xb0 => '…',
        0xb1 => '“',
        0xb2 => '”',
        0xb3 => '‘',
        0xb4 => '’',
        0xb5 => '♂',
        0xb6 => '♀',
        0xb8 => ',',
        0xba => '/',
        0xf0 => ':',
        0xf1 => 'Ä',
        0xf2 => 'Ö',
        0xf3 => 'Ü',
        0xf4 => 'ä',
        0xf5 => 'ö',
        0xf6 => 'ü',
        _ => '?',
    }
}

/// The places of Hoenn, as the games number them.
#[rustfmt::skip]
const HOENN_PLACES: [&str; 87] = [
    "Littleroot Town", "Oldale Town", "Dewford Town", "Lavaridge Town", "Fallarbor Town",
    "Verdanturf Town", "Pacifidlog Town", "Petalburg City", "Slateport City", "Mauville City",
    "Rustboro City", "Fortree City", "Lilycove City", "Mossdeep City", "Sootopolis City",
    "Ever Grande City", "Route 101", "Route 102", "Route 103", "Route 104", "Route 105",
    "Route 106", "Route 107", "Route 108", "Route 109", "Route 110", "Route 111", "Route 112",
    "Route 113", "Route 114", "Route 115", "Route 116", "Route 117", "Route 118", "Route 119",
    "Route 120", "Route 121", "Route 122", "Route 123", "Route 124", "Route 125", "Route 126",
    "Route 127", "Route 128", "Route 129", "Route 130", "Route 131", "Route 132", "Route 133",
    "Route 134", "Underwater", "Underwater", "Underwater", "Underwater", "Underwater",
    "Granite Cave", "Mt. Chimney", "Safari Zone", "Battle Frontier", "Petalburg Woods",
    "Rusturf Tunnel", "Abandoned Ship", "New Mauville", "Meteor Falls", "Meteor Falls", "Mt. Pyre",
    "Hideout", "Shoal Cave", "Seafloor Cavern", "Underwater", "Victory Road", "Mirage Island",
    "Cave of Origin", "Southern Island", "Fiery Path", "Fiery Path", "Jagged Pass", "Jagged Pass",
    "Sealed Chamber", "Underwater", "Scorched Slab", "Island Cave", "Desert Ruins", "Ancient Tomb",
    "Inside of Truck", "Sky Pillar", "Secret Base",
];

/// Those that only Emerald has, from `c5` up.
#[rustfmt::skip]
const EMERALD_PLACES: [&str; 16] = [
    "Aqua Hideout", "Magma Hideout", "Mirage Tower", "Birth Island", "Faraway Island",
    "Artisan Cave", "Marine Cave", "Underwater", "Terra Cave", "Underwater", "Underwater",
    "Underwater", "Desert Underpass", "Altering Cave", "Navel Rock", "Trainer Hill",
];

/// Kanto and the islands, from `58` up. Some numbers have no place.
#[rustfmt::skip]
const KANTO_PLACES: [&str; 108] = [
    "Pallet Town", "Viridian City", "Pewter City", "Cerulean City", "Lavender Town",
    "Vermilion City", "Celadon City", "Fuchsia City", "Cinnabar Island", "Indigo Plateau",
    "Saffron City", "Route 4", "Route 10", "Route 1", "Route 2", "Route 3", "Route 4", "Route 5",
    "Route 6", "Route 7", "Route 8", "Route 9", "Route 10", "Route 11", "Route 12", "Route 13",
    "Route 14", "Route 15", "Route 16", "Route 17", "Route 18", "Route 19", "Route 20", "Route 21",
    "Route 22", "Route 23", "Route 24", "Route 25", "Viridian Forest", "Mt. Moon", "S.S. Anne",
    "Underground Path", "Underground Path", "Diglett's Cave", "Victory Road", "Rocket Hideout",
    "Silph Co.", "Pokémon Mansion", "Safari Zone", "Pokémon League", "Rock Tunnel",
    "Seafoam Islands", "Pokémon Tower", "Cerulean Cave", "Power Plant", "One Island", "Two Island",
    "Three Island", "Four Island", "Five Island", "Seven Island", "Six Island", "Kindle Road",
    "Treasure Beach", "Cape Brink", "Bond Bridge", "Three Isle Port", "", "", "", "",
    "Resort Gorgeous", "Water Labyrinth", "Five Isle Meadow", "Memorial Pillar", "Outcast Island",
    "Green Path", "Water Path", "Ruin Valley", "Trainer Tower", "Canyon Entrance", "Sevault Canyon",
    "Tanoby Ruins", "", "", "", "Navel Rock", "Mt. Ember", "Berry Forest", "Icefall Cave",
    "Rocket Warehouse", "Trainer Tower", "Dotted Hole", "Lost Cave", "Pattern Bush",
    "Altering Cave", "Tanoby Chambers", "Three Isle Path", "Tanoby Key", "Birth Island",
    "Monean Chamber", "Liptoo Chamber", "Weepth Chamber", "Dilford Chamber", "Scufib Chamber",
    "Rixy Chamber", "Viapois Chamber", "Ember Spa",
];

fn hoenn_place(own: u8) -> &'static str {
    // The Battle Frontier is only there in Emerald.
    if own == 58 { "Battle Tower" } else { name_of(&HOENN_PLACES, own, 0) }
}

fn emerald_place(own: u8) -> &'static str {
    if own < 0xc5 { name_of(&HOENN_PLACES, own, 0) } else { name_of(&EMERALD_PLACES, own, 0xc5) }
}

fn kanto_place(own: u8) -> &'static str {
    name_of(&KANTO_PLACES, own, 0x58)
}

/// The name with that number, or nothing for one that has none.
fn name_of(names: &[&'static str], own: u8, first: u8) -> &'static str {
    own.checked_sub(first).and_then(|own| names.get(usize::from(own))).copied().unwrap_or_default()
}

/// Where the game keeps the addresses of the dungeon and of everybody in the rescue team.
const DUNGEON: u32 = 0x0203_b418;
const FRIENDS: u32 = 0x0203_b45c;

/// The four who can be in a dungeon, as what stands on its floor.
const WALKERS: u32 = 0x1_381c;
/// The same four with their names.
const NAMED: u32 = 0x8df8;

/// The addresses of what the game knows about those four.
fn walkers(memory: &Memory) -> Vec<u32> {
    let Some(dungeon) = follow(memory, DUNGEON, WALKERS + 4 * 0x74) else {
        return Vec::new();
    };
    let own = (0..4).map(|own| dungeon + WALKERS + own * 0x74);
    own.filter(|at| memory.long(*at) == Some(1))
        .filter_map(|at| follow(memory, at + 0x70, 0x144))
        .collect()
}

fn rescue_parts(memory: &Memory) -> Vec<Part> {
    let parts = twice(memory, &[(DUNGEON, 4), (FRIENDS, 4)], || {
        let dungeon = follow(memory, DUNGEON, WALKERS + 4 * 0x74);
        let Some((dungeon, friends)) = dungeon.zip(follow(memory, FRIENDS, NAMED + 4 * 0x64))
        else {
            return Vec::new();
        };
        vec![(dungeon + 0x644, 2), (dungeon + WALKERS, 4 * 0x74), (friends + NAMED, 4 * 0x64)]
    });
    if !parts.is_empty() {
        return parts;
    }
    let own: Vec<Part> =
        walkers(memory).iter().flat_map(|at| [(*at, 0x14), (at + 0x13c, 8)]).collect();
    once(memory, &own)
}

fn rescue(memory: &Memory) -> Option<Page> {
    let dungeon = follow(memory, DUNGEON, WALKERS + 4 * 0x74)?;
    let friends = follow(memory, FRIENDS, NAMED + 4 * 0x64)?;
    let (mut team, mut belly) = (Vec::new(), None);
    for at in walkers(memory) {
        let own = memory.byte(at + 0xa).filter(|own| *own < 4)?;
        let level = memory.byte(at + 9)?;
        let health = Stock { now: memory.word(at + 0xe)?, most: memory.word(at + 0x10)? };
        let sound = (1..=100).contains(&level) && (1..1000).contains(&health.most);
        if !sound || health.now > health.most {
            return None;
        }
        let name = memory.bytes(friends + NAMED + u32::from(own) * 0x64 + 0x58, 10)?;
        let name = name.iter().take_while(|own| **own != 0);
        let name: String = name
            .filter(|own| matches!(own, 0x20..=0x7e | 0xc0..))
            .map(|own| *own as char)
            .collect();
        let name = if name.is_empty() { "Pokémon".to_owned() } else { name };
        let mate = Mate { name, level: level.into(), health };
        if memory.byte(at + 7)? == 1 {
            belly = Some((memory.word(at + 0x13c)?, memory.word(at + 0x140)?));
            team.insert(0, mate);
        } else {
            team.push(mate);
        }
    }
    let (belly, most) = belly.filter(|(now, most)| now <= most && (1..1000).contains(most))?;
    let place = name_of(&DUNGEONS, memory.byte(dungeon + 0x644)?, 0);
    let floor = memory.byte(dungeon + 0x645).filter(|floor| (1..100).contains(floor))?;
    let place = if place.is_empty() { String::new() } else { format!("{place}, floor {floor}") };
    let mut gauges = Vec::new();
    if let Some(first) = team.first() {
        gauges.push(Gauge::bar("HP", first.health.now, first.health.most));
    }
    gauges.push(Gauge::of("Belly", belly, most));
    Some(Page { place, gauges, team, ..Page::default() })
}

const DUNGEONS: [&str; 47] = [
    "Tiny Woods",
    "Thunderwave Cave",
    "Mt. Steel",
    "Sinister Woods",
    "Silent Chasm",
    "Mt. Thunder",
    "Mt. Thunder Peak",
    "Great Canyon",
    "Lapis Cave",
    "Mt. Blaze",
    "Mt. Blaze Peak",
    "Frosty Forest",
    "Frosty Grotto",
    "Mt. Freeze",
    "Mt. Freeze Peak",
    "Magma Cavern",
    "Magma Cavern Pit",
    "Sky Tower",
    "Sky Tower Summit",
    "Stormy Sea",
    "Silver Trench",
    "Meteor Cave",
    "Mt. Freeze Peak",
    "Western Cave",
    "",
    "",
    "Wish Cave",
    "Buried Relic",
    "Pitfall Valley",
    "Northern Range",
    "",
    "Desert Region",
    "Southern Cavern",
    "Wyvern Hill",
    "Fiery Field",
    "Northwind Field",
    "Solar Cave",
    "Lightning Field",
    "Darknight Relic",
    "Wondrous Sea",
    "Murky Cave",
    "Grand Sea",
    "Uproar Forest",
    "Oddity Cave",
    "Remains Island",
    "Marvelous Sea",
    "Fantasy Strait",
];

/// What the pinball game is at, and where it keeps the address of the ball's game.
const TABLE: u32 = 0x0200_b0c0;
const BALL: u32 = 0x0203_14e0;

fn pinball(memory: &Memory) -> Option<Page> {
    let own = follow(memory, BALL, 0x5f2)?;
    let table = memory.byte(TABLE + 4)?;
    let balls = memory.byte(own + 0x30)?;
    let (low, high) = (memory.long(own + 0x44)?, memory.long(own + 0x48)?);
    let (coins, caught) = (memory.byte(own + 0x192)?, memory.word(own + 0x5f0)?);
    let sound = balls <= 9 && low < 100_000_000 && high < 1000 && coins <= 99 && caught < 1000;
    if !matches!(memory.byte(TABLE + 2)?, 2 | 3) || table > 1 || !sound {
        return None;
    }
    let table = if table == 0 { "Ruby table" } else { "Sapphire table" };
    let area = match memory.byte(own + 0x35)? {
        0 | 1 => "Forest",
        2 | 3 => "Plains",
        4 | 5 => "Ocean",
        6 | 7 => "Cave",
        8 => "Safari Zone",
        9 => "Volcano",
        10 => "Lake",
        11 => "Wilderness",
        12 | 13 => "Ruin",
        _ => return None,
    };
    // The largest scores have more digits than a number here can.
    let score = if high < 10 {
        Gauge::count("Score", high * 100_000_000 + low)
    } else {
        Gauge::count("Score in millions", high * 100 + low / 1_000_000)
    };
    let gauges = vec![
        Gauge::count("Balls", balls),
        score,
        Gauge::count("Coins", coins),
        Gauge::count("Caught", caught),
    ];
    Some(Page { place: format!("{table}, {area}"), gauges, ..Page::default() })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{page, page_of};

    type Puts = Vec<(u32, Vec<u8>)>;

    fn with(puts: &Puts, more: &[(u32, &[u8])]) -> Puts {
        let mut puts = puts.clone();
        puts.extend(more.iter().map(|(at, bytes)| (*at, bytes.to_vec())));
        puts
    }

    /// One of a team, with a name of four letters.
    fn mon(level: u8, now: u8, most: u8) -> Vec<u8> {
        let mut own = vec![0; 100];
        own[8..13].copy_from_slice(&[0xbb, 0xd6, 0x1b, 0xa2, 0xff]);
        own[0x12] = 2;
        own[0x13] = 2;
        own[0x54] = level;
        own[0x56] = now;
        own[0x58] = most;
        own
    }

    #[test]
    fn pokemon_emerald() {
        let name = "Pokemon - Emerald Version (USA, Europe)";
        let mut egg = mon(5, 20, 20);
        egg[0x13] = 6;
        let own: Puts = vec![
            (0x0300_5d8c, vec![0x00, 0x5a, 0x02, 0x02]),
            (0x0300_5d90, vec![0x50, 0x4a, 0x02, 0x02]),
            (0x0202_44e9, vec![2]),
            (0x0202_44ec, [mon(42, 100, 131), egg].concat()),
            (0x0203_7318, vec![0, 0, 0x40, 8]),
            (0x0203_732c, vec![7]),
            // 3000 and 50, both mixed with the key.
            (0x0202_5e90, vec![0xb8 ^ 0x44, 0x0b ^ 0x33, 0x22, 0x11, 50 ^ 0x44, 0x33]),
            (0x0202_4afc, vec![0x44, 0x33, 0x22, 0x11]),
            (0x0202_6d7c, vec![0x80, 1]),
            (0x0202_4a5e, vec![31, 0, 59, 12]),
            (0x0202_4a78, vec![0xff, 1]),
        ];
        let game = page_of("GBA", name, Some("BPEE"), &own).unwrap();
        assert_eq!(game.place, "Petalburg City");
        assert_eq!((game.team[0].name.as_str(), game.team[0].level), ("Abé1", 42));
        assert_eq!((game.team[0].health.now, game.team[0].health.most), (100, 131));
        assert_eq!((game.team[1].name.as_str(), game.team.len()), ("Egg", 2));
        let numbers: Vec<_> = game.gauges.iter().map(|own| (own.name, own.now)).collect();
        assert_eq!(numbers, [("Money", 3000), ("Caught", 9), ("Coins", 50), ("Hours played", 31)]);
        let done: Vec<_> = game.goals.iter().filter(|own| own.done).map(|own| own.name).collect();
        assert_eq!(done, ["Stone", "Knuckle"]);
        // The title, more health than there can be, and a block that is nowhere.
        assert_eq!(page("GBA", name, &with(&own, &[(0x0203_7318, &[0; 4])])), None);
        assert_eq!(page("GBA", name, &with(&own, &[(0x0202_4542, &[200])])), None);
        let lost = own[..6].to_vec();
        assert_eq!(page("GBA", name, &with(&lost, &[(0x0300_5d8c, &[0, 0xff, 3, 2])])), None);
    }

    #[test]
    fn pokemon_firered_and_leafgreen() {
        let own: Puts = vec![
            (0x0300_5008, vec![0x00, 0x55, 0x02, 0x02]),
            (0x0300_500c, vec![0x00, 0x45, 0x02, 0x02]),
            (0x0202_4029, vec![1]),
            (0x0202_4284, mon(9, 0, 28)),
            (0x0203_6dfc, vec![0, 0, 0x40, 8]),
            (0x0203_6e10, vec![0x5b]),
            (0x0202_5790, vec![0xe9, 3, 0, 0, 1, 0]),
            (0x0202_5420, vec![1, 0, 0, 0]),
            (0x0202_64e4, vec![5]),
        ];
        for (name, code) in [
            ("Pokemon - FireRed Version (USA)", "BPRE"),
            ("Pokemon - LeafGreen Version (USA, Europe)", "BPGE"),
        ] {
            let game = page_of("GBA", name, Some(code), &own).unwrap();
            assert_eq!((game.place.as_str(), game.gauges[0].now), ("Cerulean City", 1000));
            // Without coins there is no line for them.
            assert_eq!(game.gauges.len(), 3);
            let done: Vec<_> = game.goals.iter().filter(|own| own.done).collect();
            assert_eq!((done[0].name, done[1].name, done.len()), ("Boulder", "Thunder", 2));
            assert_eq!(page("GBA", name, &with(&own, &[(0x0202_4029, &[7])])), None);
        }
    }

    #[test]
    fn pokemon_ruby_and_sapphire() {
        let own: Puts = vec![
            (0x0300_4350, vec![1]),
            (0x0300_4360, mon(100, 250, 251)),
            (0x0202_e828, vec![0, 0, 0x40, 8]),
            (0x0202_e83c, vec![58]),
            (0x0202_5bc4, vec![0x3f, 0x42, 0x0f, 0]),
            (0x0202_6a54, vec![0, 0x40]),
        ];
        for (name, code) in [
            ("Pokemon - Ruby Version (USA)", "AXVE"),
            ("Pokemon - Sapphire Version (USA, Europe) (Rev 1)", "AXPE"),
        ] {
            let game = page_of("GBA", name, Some(code), &own).unwrap();
            assert_eq!((game.place.as_str(), game.gauges[0].now), ("Battle Tower", 999_999));
            assert_eq!(game.team[0].level, 100);
            assert!(game.goals[7].done && !game.goals[6].done);
            assert_eq!(page("GBA", name, &with(&own, &[(0x0202_5bc4, &[0x40])])), None);
        }
    }

    #[test]
    fn the_places_have_the_right_numbers() {
        for (place, own, name) in [
            (super::hoenn_place as fn(u8) -> &'static str, 16, "Route 101"),
            (super::hoenn_place, 49, "Route 134"),
            (super::hoenn_place, 87, ""),
            (super::emerald_place, 58, "Battle Frontier"),
            (super::emerald_place, 86, "Secret Base"),
            (super::emerald_place, 0x58, ""),
            (super::emerald_place, 0xd4, "Trainer Hill"),
            (super::emerald_place, 0xff, ""),
            (super::kanto_place, 0x57, ""),
            (super::kanto_place, 0x65, "Route 1"),
            (super::kanto_place, 0x7e, "Viridian Forest"),
            (super::kanto_place, 0x8f, "One Island"),
            (super::kanto_place, 0xae, "Navel Rock"),
            (super::kanto_place, 0xc3, "Ember Spa"),
        ] {
            assert_eq!(place(own), name, "{own:x}");
        }
        assert_eq!(super::DUNGEONS[46], "Fantasy Strait");
    }

    #[test]
    fn pokemon_mystery_dungeon() {
        let name = "Pokemon Mystery Dungeon - Red Rescue Team (USA, Australia)";
        let mut walkers = vec![0; 4 * 0x74];
        walkers[0] = 1;
        walkers[0x70..0x74].copy_from_slice(&[0, 0x80, 3, 2]);
        walkers[0x74] = 1;
        walkers[0x74 + 0x70..0x74 + 0x74].copy_from_slice(&[0, 0x90, 3, 2]);
        let mut named = vec![0; 4 * 0x64];
        named[0x58..0x5b].copy_from_slice(b"Ada");
        named[0x64 + 0x58..0x64 + 0x5b].copy_from_slice(b"Bo\0");
        let own: Puts = vec![
            (0x0203_b418, vec![0, 0, 0, 2]),
            (0x0203_b45c, vec![0, 0, 2, 2]),
            (0x0200_0644, vec![2, 7]),
            (0x0201_381c, walkers),
            (0x0202_8df8, named),
            // The friend comes first here, and the leader first on the page.
            (0x0203_8007, vec![0, 0, 11, 1, 0, 0, 0, 30, 0, 33, 0]),
            (0x0203_9007, vec![1, 0, 12, 0, 0, 0, 0, 41, 0, 50, 0]),
            (0x0203_913c, vec![88, 0, 0, 0, 100, 0]),
        ];
        let game = page_of("GBA", name, Some("B24E"), &own).unwrap();
        assert_eq!(game.place, "Mt. Steel, floor 7");
        let team: Vec<_> = game.team.iter().map(|own| (own.name.as_str(), own.level)).collect();
        assert_eq!(team, [("Ada", 12), ("Bo", 11)]);
        let numbers: Vec<_> = game.gauges.iter().map(|own| (own.now, own.most)).collect();
        assert_eq!(numbers, [(41, 50), (88, 100)]);
        // Outside of the dungeons.
        assert_eq!(page("GBA", name, &[(0x0203_b45c, vec![0, 0, 2, 2])]), None);
    }

    #[test]
    fn pokemon_pinball() {
        let name = "Pokemon Pinball - Ruby & Sapphire (USA)";
        let own: Puts = vec![
            (0x0200_b0c2, vec![2, 0, 1]),
            (0x0203_14e0, vec![0, 0, 0, 2]),
            (0x0200_0030, vec![3, 0, 0, 0, 0, 5]),
            (0x0200_0044, vec![0x40, 0x42, 0x0f, 0, 2, 0, 0, 0]),
            (0x0200_0192, vec![17]),
            (0x0200_05f0, vec![4, 0]),
        ];
        let game = page("GBA", name, &own).unwrap();
        assert_eq!(game.place, "Sapphire table, Ocean");
        let numbers: Vec<_> = game.gauges.iter().map(|own| own.now).collect();
        assert_eq!(numbers, [3, 201_000_000, 17, 4]);
        let rich = page("GBA", name, &with(&own, &[(0x0200_0048, &[50])])).unwrap();
        assert_eq!((rich.gauges[1].name, rich.gauges[1].now), ("Score in millions", 5001));
        assert_eq!(page("GBA", name, &with(&own, &[(0x0200_b0c2, &[1])])), None);
    }
}
