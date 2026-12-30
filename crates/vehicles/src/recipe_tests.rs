//! What an avatar's recipe promises (#2121), asked of the whole record a peer
//! gets: that a seed's own recipe is the seed's avatar, that what is held
//! holds, and that one line drawn anew moves nothing beside it.

use symbios_avatar::Archetype;

use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::body::AvatarBody;
use crate::pds::avatar::wardrobe::EngineAvatarRecord;
use crate::seeded::recipe::Hold;
use crate::seeded::{
    AvatarHolds, AvatarKind, AvatarLine, AvatarPart, AvatarRecipe, ChassisFamily, CraftType,
    ThemeArchetype,
};
use crate::{avatar_for_recipe, avatar_for_seed, words_for};

fn body_of(record: &AvatarRecord) -> &EngineAvatarRecord {
    match &record.body {
        AvatarBody::Rigged(rigged) => &rigged.resolved.as_ref().expect("resolved").body,
        other => panic!("no rigged body: {other:?}"),
    }
}

/// The first seed from `start` on whose avatar is of `chassis`.
fn seed_of(chassis: ChassisFamily, start: u64) -> u64 {
    (start..)
        .find(|&seed| ChassisFamily::for_seed(seed) == chassis)
        .expect("every family is met")
}

/// The promise to everybody who never opens the window: their avatar is, to the
/// byte, what it was before there were recipes. What it WAS is held by the
/// builders' own tests; this holds that the recipe is it.
#[test]
fn the_recipe_of_a_seed_is_the_seeds_avatar() {
    for i in 0..1200u64 {
        let seed = if i < 800 {
            i
        } else {
            i.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        };
        let recipe = AvatarRecipe::for_seed(seed);
        assert_eq!(recipe.line(), seed.to_string());
        assert!(
            avatar_for_recipe(&recipe) == avatar_for_seed(seed),
            "seed {seed}"
        );
    }
}

/// Each line of the text is a part of the avatar and nothing else: a person's
/// parts put together of one number, by way of the parts, are that number's
/// person. Asked by giving every part but one another recipe's roots.
#[test]
fn a_body_of_parts_is_the_body_its_numbers_roll() {
    for chassis in [
        ChassisFamily::Humanoid,
        ChassisFamily::Beast,
        ChassisFamily::Winged,
        ChassisFamily::Dinosaur,
        ChassisFamily::Bug,
    ] {
        // How often another number gives another part, of how many: an age is
        // met twice.
        let (mut other_parts, mut drawn) = (0, 0);
        for n in 0..40 {
            let seed = seed_of(chassis, n * 60);
            let own = AvatarRecipe::for_seed(seed);
            let whole = avatar_for_recipe(&own);
            let whole = body_of(&whole);
            for part in AvatarPart::of(own.kind).iter().copied() {
                let other = own.with(&format!("{}=77", seed_name(part)));
                let other = avatar_for_recipe(&other);
                let other = body_of(&other);
                for kept in AvatarPart::of(own.kind)
                    .iter()
                    .copied()
                    .filter(|&kept| kept != part)
                {
                    assert_eq!(
                        said_of(whole, kept),
                        said_of(other, kept),
                        "seed {seed}: another {part:?} moved its {kept:?}"
                    );
                }
                other_parts += usize::from(said_of(whole, part) != said_of(other, part));
                // Most people have no extras and no hat under either number, and a
                // walk is not the body's.
                drawn += usize::from(!matches!(
                    part,
                    AvatarPart::Walk | AvatarPart::Extras | AvatarPart::Hat
                ));
            }
        }
        assert!(
            other_parts >= drawn - 4,
            "{chassis:?}: {other_parts} of {drawn}"
        );
    }
}

fn seed_name(part: AvatarPart) -> &'static str {
    match part {
        AvatarPart::Frame => "frame-seed",
        AvatarPart::Age => "age-seed",
        AvatarPart::Build => "build-seed",
        AvatarPart::Face => "face-seed",
        AvatarPart::Colouring => "colour-seed",
        AvatarPart::Hair => "hair-seed",
        AvatarPart::Clothes => "clothes-seed",
        AvatarPart::Hat => "hat-seed",
        AvatarPart::Extras => "extras-seed",
        AvatarPart::Walk => "walk-seed",
    }
}

/// What `body` has of `part`, written out. Two things belong to two parts and
/// are left out: fur has the colour of the hair, and no cloak lies on wings.
fn said_of(body: &EngineAvatarRecord, part: AvatarPart) -> String {
    let c = &body.composites;
    match (&body.archetype, part) {
        (_, AvatarPart::Extras) => {
            let mut extras = body.extras.clone();
            for piece in &mut extras {
                piece.colour = None;
            }
            format!("{extras:?}")
        }
        (_, AvatarPart::Colouring) => match &body.archetype {
            Archetype::Animal(p) => format!("{}{:?}{}", p.coat, p.colours, p.marks),
            _ => format!("{:?}", body.skin),
        },
        (Archetype::Humanoid(p), AvatarPart::Frame) => {
            format!(
                "{} {} {} {}",
                c.femininity, p.height, p.shoulder_width, p.hip_width
            )
        }
        (_, AvatarPart::Age) => format!("{}", c.age),
        (Archetype::Humanoid(p), AvatarPart::Build) => format!(
            "{} {} {} {} {} {} {} {} {} {}",
            c.mass,
            c.body_fat,
            p.limb_length,
            p.neck_length,
            p.extremity_size,
            p.chest_volume,
            p.chest_projection,
            p.chest_lift,
            p.chest_spacing,
            p.chest_fullness
        ),
        (Archetype::Humanoid(p), AvatarPart::Face) => format!(
            "{:?} {:?} {} {} {} {}",
            body.face, body.eyes, p.head_size, p.head_breadth, p.face_length, body.seed
        ),
        (Archetype::Humanoid(_), AvatarPart::Hair) => format!("{:?}", body.hair),
        (_, AvatarPart::Clothes) => {
            let outfit = &body.outfit;
            format!("{:?} {:?} {:?}", outfit.top, outfit.trousers, outfit.shoes)
        }
        (_, AvatarPart::Hat) => format!("{:?}", body.outfit.head),
        (Archetype::Animal(p), AvatarPart::Build) => {
            let t = &p.traits;
            format!(
                "{} {} {} {} {} {} {}",
                t.young, t.size, t.heft, t.long, t.legs, t.neck, t.tail
            )
        }
        (Archetype::Animal(p), AvatarPart::Face) => {
            let t = &p.traits;
            format!("{} {} {} {}", t.head, t.muzzle, t.eyes, t.ears)
        }
        (Archetype::Animal(p), AvatarPart::Hair) => format!("{}", p.traits.fur),
        _ => String::new(),
    }
}

/// Whatever is held is in every one of a hundred rolls, and there is a roll for
/// every set of holds.
#[test]
fn what_is_held_holds_through_a_hundred_rolls() {
    for (n, chassis) in ChassisFamily::ALL.into_iter().enumerate() {
        let from = AvatarRecipe::for_seed(seed_of(chassis, 900));
        for roll in 0..100u64 {
            // Another set of holds each time, all of them met.
            let bits = (roll + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40;
            let mut holds = AvatarHolds {
                kind: [Hold::Roll, Hold::Kind, Hold::Exact][(bits % 3) as usize],
                style: bits & 4 != 0,
                ornateness: bits & 8 != 0,
                wear: bits & 16 != 0,
                finish: bits & 32 != 0,
                strange: bits & 64 != 0,
                cartoon: bits & 128 != 0,
                ..AvatarHolds::default()
            };
            for (at, held) in holds.parts.iter_mut().enumerate() {
                *held = bits >> (8 + at) & 1 != 0;
            }
            let next = from.rolled(roll * 31 + n as u64, &holds);
            match holds.kind {
                Hold::Roll => {}
                Hold::Kind => assert_eq!(next.kind.chassis(), chassis),
                Hold::Exact => assert_eq!(next.kind, from.kind),
            }
            assert!(!holds.style || next.style == from.style);
            assert!(!holds.ornateness || next.ornateness == from.ornateness);
            assert!(!holds.wear || next.wear == from.wear);
            assert!(!holds.finish || next.finish == from.finish);
            assert!(!holds.strange || next.strange == from.strange);
            assert!(!holds.cartoon || next.cartoon == from.cartoon);
            for part in AvatarPart::ALL {
                assert!(!holds.parts[part as usize] || next.root(part) == from.root(part));
            }
            // A craft that may be chosen is one her style builds.
            assert!(
                (holds.style && holds.kind == Hold::Exact) || next.fits(),
                "{next:?}"
            );
        }
    }
}

/// A person's hair is held through a hundred others, hair for hair.
#[test]
fn a_held_part_is_the_same_on_every_body() {
    let from = AvatarRecipe::for_seed(seed_of(ChassisFamily::Humanoid, 0));
    let own = avatar_for_recipe(&from);
    for part in AvatarPart::ALL
        .into_iter()
        .filter(|&part| part != AvatarPart::Walk)
    {
        let holds = AvatarHolds {
            kind: Hold::Exact,
            strange: true,
            cartoon: true,
            ..AvatarHolds::default()
        }
        .with(AvatarLine::Part(part), true);
        for seed in 1000..1025 {
            let next = avatar_for_recipe(&from.rolled(seed, &holds));
            assert_eq!(
                said_of(body_of(&own), part),
                said_of(body_of(&next), part),
                "{part:?}"
            );
        }
    }
}

/// One line drawn anew leaves every other as it was, on a craft too: other
/// colours on the same shape, another shape in the same colours' scheme.
#[test]
fn a_craft_repainted_keeps_her_shape() {
    use crate::pds::Generator;
    /// Where everything stands and what it is, without what it is painted.
    fn shape(node: &Generator, out: &mut Vec<String>) {
        out.push(format!("{:?} {}", node.transform, node.kind_tag()));
        for child in &node.children {
            shape(child, out);
        }
    }
    // Each kind of piece at each place once: a scheme lays more stripes or fewer
    // along an airship's bag.
    let shape_of = |record: &AvatarRecord| {
        let mut out = Vec::new();
        shape(record.body.visuals().expect("a craft is a tree"), &mut out);
        out.sort();
        out.dedup();
        out
    };
    for chassis in ChassisFamily::ALL
        .into_iter()
        .filter(|chassis| !chassis.is_rigged())
    {
        let recipe = AvatarRecipe::for_seed(seed_of(chassis, 0));
        let own = avatar_for_recipe(&recipe);
        let mut painted = 0;
        for seed in 5000..5010 {
            let line = AvatarLine::Part(AvatarPart::Colouring);
            let other = avatar_for_recipe(&recipe.redrawn(line, seed));
            assert_eq!(
                shape_of(&own),
                shape_of(&other),
                "{chassis:?} repainted {seed}"
            );
            assert!(own.locomotion == other.locomotion, "and drives as she did");
            assert!(own.gait == other.gait);
            painted += usize::from(own.body != other.body);
        }
        assert!(painted > 7, "{chassis:?}: {painted} of 10 look other");
    }
}

/// Every craft can be drawn in every style, the ones nobody would build as well,
/// and every record is one its reader leaves alone.
#[test]
fn any_recipe_makes_a_record_within_the_limits() {
    let within = |recipe: &AvatarRecipe| {
        let record = avatar_for_recipe(recipe);
        let mut read = record.clone();
        read.sanitize();
        if let Some(visuals) = record.body.visuals() {
            assert_eq!(
                crate::pds::sanitize::changed_by_the_avatar_caps(visuals),
                None,
                "{}",
                recipe.line()
            );
            let bytes = serde_json::to_vec(&record).expect("writes").len();
            assert!(
                bytes < crate::CRAFT_RECORD_SHARE,
                "{}: {bytes} bytes",
                recipe.line()
            );
        } else {
            let body = body_of(&record);
            assert_eq!(body, body_of(&read), "{}", recipe.line());
            assert!(body.fits_budget());
        }
        assert!(record.locomotion == read.locomotion, "{}", recipe.line());
        assert!(record.gait == read.gait, "{}", recipe.line());
        let words = words_for(recipe, &record);
        assert!(
            !words.name.is_empty() && words.name.chars().count() <= 24,
            "{words:?}"
        );
        assert!(
            words.says.ends_with('.') && words.moves.contains(": "),
            "{words:?}"
        );
    };
    let crafts = [
        ChassisFamily::Boat,
        ChassisFamily::Skiff,
        ChassisFamily::Helicopter,
        ChassisFamily::Airplane,
        ChassisFamily::Airship,
    ];
    let mut n = 0u64;
    for craft in crafts.iter().flat_map(|&family| CraftType::all_of(family)) {
        for style in ThemeArchetype::ALL {
            n += 1;
            let mut recipe = AvatarRecipe::for_seed(n * 7919);
            recipe.kind = AvatarKind::Craft(*craft);
            recipe.style = style;
            recipe.ornateness = [0.0, 0.5, 1.0][(n % 3) as usize];
            recipe.wear = [0.0, 0.5, 1.0][(n / 3 % 3) as usize];
            within(&recipe);
        }
    }
    for chassis in [
        ChassisFamily::Humanoid,
        ChassisFamily::Beast,
        ChassisFamily::Winged,
        ChassisFamily::Dinosaur,
        ChassisFamily::Bug,
    ] {
        for kind in AvatarKind::all_of(chassis) {
            for n in 0..60u64 {
                let holds = AvatarHolds::default().with(AvatarLine::Kind, true);
                let mut from = AvatarRecipe::for_seed(n);
                from.kind = kind;
                let mut recipe = from.rolled(n * 104_729, &holds);
                for part in AvatarPart::ALL {
                    if (n >> (part as u64 % 5)) & 1 == 1 {
                        recipe = recipe.redrawn(AvatarLine::Part(part), n * 17 + part as u64);
                    }
                }
                recipe.strange = n as f32 / 59.0;
                recipe.cartoon = 1.0 - n as f32 / 118.0;
                within(&recipe);
            }
        }
    }
}

/// The text says all of a recipe, and what this release does not know is passed
/// over.
#[test]
fn a_recipe_reads_back_from_its_line() {
    let mut longest = 0;
    let mut recipe = AvatarRecipe::for_seed(3);
    for n in 0..1500u64 {
        let bits = n.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
        let mut holds = AvatarHolds {
            kind: [Hold::Roll, Hold::Kind, Hold::Exact][(bits % 3) as usize],
            style: bits & 4 != 0,
            wear: bits & 8 != 0,
            strange: bits & 16 != 0,
            ..AvatarHolds::default()
        };
        for (at, held) in holds.parts.iter_mut().enumerate() {
            *held = bits >> (8 + at) & 1 != 0;
        }
        recipe = recipe.rolled(n.wrapping_mul(0xD6E8_FEB8_6659_FD93), &holds);
        for line in [recipe.line(), recipe.line_in_full()] {
            assert_eq!(AvatarRecipe::read(&line), Ok(recipe), "{line}");
            assert_eq!(
                AvatarRecipe::read(&line.to_uppercase()),
                Ok(recipe),
                "{line}"
            );
            longest = longest.max(line.len());
        }
    }
    assert!(
        longest <= crate::seeded::avatar::recipe::MAX_AVATAR_LINE,
        "{longest}"
    );
    println!("the longest of them has {longest} letters");
    let read = |line: &str| AvatarRecipe::read(line).expect("reads");
    assert_eq!(read("12:hat=tall,kind=submarine,wear=soft"), read("12"));
    assert_eq!(read("12:kind=boat").kind.chassis(), ChassisFamily::Boat);
    assert_eq!(
        read("12:kind=Boat/Steam-Tug").kind.craft(),
        Some(CraftType::Boat(crate::seeded::BoatType::SteamTug))
    );
    assert_eq!(read("12: wear = 7 ").wear, 1.0);
    assert_eq!(read("12:wear=NaN"), read("12"));
    assert!(AvatarRecipe::read("fox").is_err());
}

/// Up to the middle the two dials change nobody, and above it each does what it
/// says, more with every step.
#[test]
fn the_dials_make_somebody_strange_and_a_cartoon() {
    let mut without = 0;
    for n in 0..60 {
        let seed = seed_of(ChassisFamily::Humanoid, n * 40);
        let own = AvatarRecipe::for_seed(seed);
        let at = |strange: f32, cartoon: f32| {
            let mut recipe = own;
            (recipe.strange, recipe.cartoon) = (strange, cartoon);
            crate::pds::avatar::rolled::body(&recipe).expect("a person")
        };
        let plain = at(0.5, 0.5);
        for low in [0.0, 0.2, 0.49] {
            assert_eq!(plain, at(low, low), "seed {seed}");
        }
        without += usize::from(plain.extras.is_empty());
        let (mut had, mut style) = (plain.extras.len(), plain.face.style);
        for step in 1..=10 {
            let dial = 0.5 + step as f32 / 20.0;
            let strange = at(dial, 0.5);
            assert!(
                !strange.extras.is_empty() && strange.extras.len() >= had,
                "seed {seed}"
            );
            had = strange.extras.len();
            for part in AvatarPart::ALL
                .into_iter()
                .filter(|&part| part != AvatarPart::Extras)
            {
                assert_eq!(
                    said_of(&plain, part),
                    said_of(&strange, part),
                    "seed {seed}"
                );
            }
            let cartoon = at(0.5, dial);
            assert!(cartoon.face.style > style, "seed {seed}: at {dial}");
            style = cartoon.face.style;
            assert_eq!(cartoon.extras, plain.extras);
        }
        assert!(had >= 3, "seed {seed}: at the end only {had} pieces");
        let (Archetype::Humanoid(small), Archetype::Humanoid(large)) =
            (plain.archetype, at(0.5, 1.0).archetype)
        else {
            panic!("persons");
        };
        assert!(large.head_size > small.head_size && large.extremity_size > small.extremity_size);
    }
    assert!(
        without > 45,
        "a plain seed's people are people: {without} of 60"
    );
}

/// A person whose style is chosen wears it, hat and all, and the clothes go with
/// the rest.
#[test]
fn a_chosen_style_is_worn() {
    let (mut everyday, mut of_their_own) = (0, 0);
    for style in ThemeArchetype::ALL {
        for n in 0..12 {
            let own = AvatarRecipe::for_seed(seed_of(ChassisFamily::Humanoid, 300 + n * 25));
            let dressed = own.restyled(style);
            for part in AvatarPart::ALL
                .into_iter()
                .filter(|part| !matches!(part, AvatarPart::Clothes | AvatarPart::Hat))
            {
                assert_eq!(own.root(part), dressed.root(part));
            }
            let body = crate::pds::avatar::rolled::body(&dressed).expect("a person");
            let worn = body.outfit.slots().map(|worn| worn.style.clone());
            let fabled = worn.iter().any(|worn| {
                matches!(
                    worn.as_str(),
                    "tunic" | "robe" | "cloak" | "breastplate" | "caftan"
                )
            });
            let distant = worn
                .iter()
                .any(|worn| matches!(worn.as_str(), "suit" | "techboots"));
            use ThemeArchetype::*;
            match style {
                Medieval | Nordic | Fantasy => {
                    // A wanderer's gown is a dress over no armour.
                    assert!(fabled || worn[0] == "dress", "{style:?} {n}: {worn:?}");
                }
                Cyberpunk => assert!(distant, "{style:?} {n}: {worn:?}"),
                SpaceOutpost => {
                    assert!(distant || worn[2] == "jumpsuit", "{style:?} {n}: {worn:?}")
                }
                // What came with the second wardrobe.
                FeudalJapan => assert!(
                    matches!(worn[1].as_str(), "kimono" | "gi") || worn[2] == "hakama",
                    "{style:?} {n}: {worn:?}"
                ),
                Pirate => assert_eq!(worn[0], "pirate", "{style:?} {n}: {worn:?}"),
                WildWest | Steampunk | GothicHorror | Mesoamerican | Roadside => {
                    of_their_own += usize::from(worn.iter().any(|worn| {
                        matches!(
                            worn.as_str(),
                            "poncho"
                                | "cowboy"
                                | "corset"
                                | "tailcoat"
                                | "gown"
                                | "denim"
                                | "biker"
                        )
                    }));
                }
                Suburban | ModernCity => {
                    assert!(!fabled && !distant, "{style:?} {n}: {worn:?}");
                    everyday += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!(everyday, 24);
    assert!(of_their_own >= 15, "only {of_their_own} of 60");
}

/// What goes together: over a thousand rolls beside a held hair, frames and
/// skins are near the ones it was drawn for, and still differ.
#[test]
fn a_roll_goes_with_what_is_held() {
    let from = AvatarRecipe::for_seed(seed_of(ChassisFamily::Humanoid, 0));
    let own = crate::pds::avatar::rolled::body(&from).expect("a person");
    let holds = AvatarHolds::default()
        .with(AvatarLine::Kind, true)
        .with(AvatarLine::Part(AvatarPart::Hair), true);
    let (mut ages, mut near) = (std::collections::BTreeSet::new(), 0);
    for seed in 0..300 {
        let mut next = from.rolled(seed, &holds);
        next.cartoon = 0.5;
        let next = crate::pds::avatar::rolled::body(&next).expect("a person");
        near += usize::from(
            (next.composites.femininity - own.composites.femininity).abs() <= 0.51
                && next.composites.age.abs_diff(own.composites.age) <= 14
                && (next.skin.melanin - own.skin.melanin).abs() <= 0.225,
        );
        ages.insert(next.composites.age);
    }
    assert_eq!(near, 300);
    assert!(ages.len() > 12, "{ages:?}");
}

/// PRINT-ONLY. What a recipe costs, and what the rolls are called.
#[test]
#[ignore = "measures"]
fn print_what_rolls_cost_and_are_called() {
    let from = AvatarRecipe::for_seed(3);
    let timed = |name: &str, count: u64, work: &dyn Fn(u64)| {
        let start = std::time::Instant::now();
        (0..count).for_each(work);
        println!(
            "{name}: {:.1} us",
            start.elapsed().as_secs_f64() * 1e6 / count as f64
        );
    };
    let held = |kind: Hold| AvatarHolds {
        kind,
        ..AvatarHolds::default()
    };
    timed("rolled, nothing held", 4000, &|n| {
        std::hint::black_box(from.rolled(n, &held(Hold::Roll)));
    });
    let person = AvatarRecipe::for_seed(seed_of(ChassisFamily::Humanoid, 0));
    let mut holds = held(Hold::Exact);
    for part in [AvatarPart::Hair, AvatarPart::Clothes, AvatarPart::Age] {
        holds.parts[part as usize] = true;
    }
    timed("rolled, a person with three parts held", 2000, &|n| {
        std::hint::black_box(person.rolled(n, &holds));
    });
    for style in [
        ThemeArchetype::Medieval,
        ThemeArchetype::Pirate,
        ThemeArchetype::Suburban,
    ] {
        timed(&format!("restyled {style:?}"), 300, &|n| {
            std::hint::black_box(person.rolled(n, &held(Hold::Exact)).restyled(style));
        });
    }
    timed("a person's body, of one number", 1000, &|n| {
        std::hint::black_box(crate::pds::avatar::rolled::body(
            &person.with(&format!("cartoon=0.{n}")),
        ));
    });
    timed("a person's body, of four, strange", 1000, &|n| {
        let recipe = person.with(&format!(
            "strange=0.9,hair-seed={n},face-seed=5{n},age-seed=9"
        ));
        std::hint::black_box(crate::pds::avatar::rolled::body(&recipe));
    });
    for chassis in ChassisFamily::ALL {
        let recipe = AvatarRecipe::for_seed(seed_of(chassis, 0));
        timed(&format!("the whole record, {chassis:?}"), 100, &|_| {
            std::hint::black_box(avatar_for_recipe(&recipe));
        });
    }
    for n in 0..90 {
        let recipe = from.rolled(n, &held(Hold::Roll));
        let recipe = if n < 45 {
            person.rolled(n, &held(Hold::Exact))
        } else {
            recipe
        };
        let words = words_for(&recipe, &avatar_for_recipe(&recipe));
        println!("{n:3} {} | {} | {}", words.name, words.says, words.moves);
    }
}
