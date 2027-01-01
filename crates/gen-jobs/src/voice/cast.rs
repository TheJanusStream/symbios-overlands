//! Who says what, and how: a row for every kind people know by ear. A kind
//! without a row speaks as its family does, pitched by its height.

use symbios_avatar::animal::species::{self, Family};

use super::score::{Call, Size};
use super::{Manner, Say, When, beasts::*, birds::*, small::*};

/// One kind's row.
struct Kind {
    who: &'static str,
    reach: f32,
    loud: f32,
    every: f32,
    answers: f32,
    when: When,
    takes: u8,
    says: &'static [(Say, &'static Call, [f32; 3])],
}

/// `name, reach loud every answers when takes: why CALL pitch mouth length, ...;`
macro_rules! kinds {
    ($($who:literal, $reach:literal $loud:literal $every:literal $answers:literal $when:ident $takes:literal:
       $($say:ident $call:ident $pitch:literal $mouth:literal $long:literal),+;)*) => {
        &[$(Kind {
            who: $who,
            reach: $reach,
            loud: $loud,
            every: $every,
            answers: $answers,
            when: When::$when,
            takes: $takes,
            says: &[$((Say::$say, &$call, [$pitch, $mouth, $long])),+],
        }),*]
    };
}

static KINDS: &[Kind] = kinds! {
    // Dogs, and what is kin to them.
    "retriever", 14.0 0.60 75.0 0.45 Day 6: Idle WOOF 1.0 1.0 0.9, Alarm WOOF 1.08 1.0 1.0, Hello BARK 0.85 0.95 1.0, Pleased WHINE 0.9 0.95 1.0;
    "corgi", 10.0 0.50 60.0 0.5 Day 6: Idle BARK 1.25 1.2 0.85, Alarm BARK 1.4 1.2 0.8, Hello BARK 1.3 1.2 0.8, Pleased WHINE 1.15 1.2 0.9;
    "wolf", 25.0 0.75 110.0 0.9 Night 6: Idle HOWL 1.0 1.0 1.0, Alarm WOOF 0.72 0.9 0.8, Hello WHINE 0.75 0.85 1.0, Pleased WHINE 0.75 0.85 1.0;
    "fox", 14.0 0.50 100.0 0.4 Night 5: Idle VIXEN 1.0 1.0 1.0, Alarm BARK 1.25 1.3 0.6, Hello WHINE 1.3 1.3 0.7, Pleased WHINE 1.3 1.3 0.8;
    "nine-tailed fox", 14.0 0.50 100.0 0.4 Night 5: Idle VIXEN 0.8 0.9 1.15, Alarm BARK 1.1 1.15 0.7, Hello WHINE 1.1 1.1 0.9, Pleased WHINE 1.1 1.1 1.0;
    "three-headed hound", 20.0 0.85 70.0 0.3 Always 6: Idle WOOF 0.5 0.72 1.3, Alarm WOOF 0.56 0.72 1.2, Hello WOOF 0.62 0.76 1.0, Pleased WHINE 0.5 0.7 1.3;
    // Cats: the small one purrs and miaows, the great ones roar.
    "house cat", 4.0 0.30 70.0 0.2 Always 8: Idle MIAOW 1.0 1.0 1.0, Alarm HISS 1.0 1.0 0.9, Hello TRILL 1.0 1.0 1.0, Pleased PURR 1.0 1.0 1.0;
    "lion", 25.0 1.00 150.0 0.6 Night 5: Idle ROAR 1.0 1.0 1.0, Alarm GROWL 0.85 0.9 1.1, Hello GRUMBLE 0.9 0.9 1.0, Pleased GRUMBLE 0.8 0.9 1.4;
    "lioness", 20.0 0.85 150.0 0.6 Night 5: Idle ROAR 1.15 1.08 0.85, Alarm GROWL 0.95 1.0 1.0, Hello GRUMBLE 1.05 1.0 1.0, Pleased GRUMBLE 0.95 1.0 1.4;
    "tiger", 20.0 0.90 150.0 0.3 Night 5: Idle ROAR 0.92 1.0 0.75, Alarm GROWL 0.9 0.95 1.1, Hello CHUFF 1.0 1.0 1.0, Pleased CHUFF 0.95 1.0 1.1;
    "snow leopard", 10.0 0.50 160.0 0.2 Night 5: Idle YOWL 0.8 0.8 1.1, Alarm GROWL 1.25 1.25 0.9, Hello CHUFF 1.2 1.2 0.9, Pleased CHUFF 1.2 1.2 0.9;
    "leopard", 14.0 0.65 140.0 0.3 Night 5: Idle GRUMBLE 1.25 1.15 1.0, Alarm GROWL 1.15 1.15 0.9, Pleased GRUMBLE 1.1 1.15 1.2;
    "griffin", 20.0 0.85 120.0 0.3 Day 5: Idle KEE 0.55 0.6 1.3, Alarm ROAR 1.25 1.1 0.5, Hello YELP 0.6 1.0 1.3, Pleased GRUMBLE 1.0 1.0 1.2;
    "manticore", 20.0 0.90 120.0 0.3 Night 5: Idle ROAR 1.3 1.0 0.7, Alarm TRUMPET 0.55 0.75 1.1, Pleased GRUMBLE 0.9 1.0 1.2;
    // Bears have little to say and say it low.
    "brown bear", 12.0 0.75 130.0 0.1 Day 5: Idle GROWL 1.0 1.0 0.7, Alarm GROWL 1.15 1.0 1.1, Hello GRUMBLE 1.1 1.0 0.6, Pleased GRUMBLE 1.0 1.0 1.0;
    "panda", 7.0 0.35 90.0 0.3 Day 5: Idle GOAT 1.45 0.9 0.8, Alarm BARK 0.8 0.85 1.0, Hello GOAT 1.55 0.9 0.7, Pleased GOAT 1.6 0.85 0.6;
    // Horses, donkeys and the winged ones.
    "horse", 16.0 0.65 90.0 0.55 Day 6: Idle WHINNY 1.0 1.0 1.0, Alarm SNORT 1.35 1.25 0.9, Hello NICKER 1.05 1.0 1.0, Pleased NICKER 0.95 1.0 1.0;
    "donkey", 20.0 0.75 120.0 0.5 Day 6: Idle BRAY 1.0 1.0 1.0, Alarm SNORT 1.5 1.35 0.8, Hello BRAY 1.06 1.0 0.7, Pleased NICKER 0.9 1.05 0.8;
    "zebra", 14.0 0.55 80.0 0.7 Day 6: Idle BARK 0.95 0.8 0.9, Alarm BARK 1.1 0.85 0.8, Pleased NICKER 1.1 1.1 0.8;
    "hippogriff", 16.0 0.70 100.0 0.4 Day 6: Idle WHINNY 1.2 1.0 0.8, Alarm KEE 0.65 0.7 1.1, Hello NICKER 1.0 1.0 1.0, Pleased NICKER 0.9 1.0 1.0;
    // Deer.
    "red deer", 20.0 0.75 140.0 0.5 Day 5: Idle RUT 1.0 1.0 1.0, Alarm BARK 0.72 0.75 1.1, Pleased HUM 0.9 0.95 0.7;
    "fallow deer", 12.0 0.50 110.0 0.4 Day 5: Idle GRUMBLE 0.9 1.25 0.6, Alarm BARK 0.95 0.95 0.8, Pleased HUM 1.3 1.2 0.6;
    "reindeer", 10.0 0.45 90.0 0.6 Day 5: Idle GRUNT 1.2 0.8 1.1, Alarm SNORT 1.5 1.35 0.7, Pleased GRUNT 1.0 0.8 0.9;
    "moose", 18.0 0.65 120.0 0.3 Day 5: Idle MOOSE 1.0 1.0 1.0, Alarm SNORT 1.0 1.0 1.0, Pleased HUM 0.55 0.75 0.9;
    "qilin", 14.0 0.55 120.0 0.3 Day 5: Idle CREST 2.9 1.9 0.9, Alarm CREST 3.6 2.1 0.5, Hello CREST 3.3 2.0 0.5, Pleased HUM 1.2 1.0 1.2;
    // Cattle, goats and sheep.
    "cow", 14.0 0.70 70.0 0.5 Day 6: Idle MOO 1.0 1.0 1.0, Alarm LOWING 0.85 0.95 0.9, Hello LOWING 0.7 0.95 0.7, Pleased HUM 0.42 0.72 1.5;
    "highland cow", 13.0 0.65 75.0 0.5 Day 6: Idle LOWING 0.8 0.95 1.0, Alarm LOWING 1.0 1.0 0.9, Hello MOO 1.2 1.05 0.7, Pleased HUM 0.48 0.76 1.4;
    "goat", 9.0 0.50 45.0 0.65 Day 8: Idle GOAT 1.0 1.0 1.0, Alarm GOAT 1.35 1.05 0.7, Hello GOAT 1.15 1.0 0.8, Pleased GOAT 0.85 0.85 0.6;
    "sheep", 9.0 0.50 40.0 0.75 Day 8: Idle BAA 1.0 1.0 1.0, Alarm BAA 1.25 1.03 0.75, Hello BAA 1.1 1.0 0.7, Pleased BAA 0.8 0.8 0.5;
    "bison", 16.0 0.75 100.0 0.5 Day 5: Idle GROWL 0.8 0.8 1.0, Alarm SNORT 0.95 0.95 1.1, Pleased GRUMBLE 0.8 0.8 0.9;
    // Pigs.
    "pig", 7.0 0.45 35.0 0.5 Day 8: Idle GRUNT 1.0 1.0 1.0, Alarm SQUEAL 1.0 1.0 1.0, Hello GRUNT 1.25 1.05 0.7, Pleased GRUNT 0.85 0.95 1.3;
    "wild boar", 9.0 0.55 60.0 0.4 Night 6: Idle GRUNT 0.8 0.85 1.2, Alarm SNORT 1.3 1.1 0.8, Pleased GRUNT 0.7 0.85 1.3;
    // The great grey ones.
    "elephant", 22.0 0.90 120.0 0.5 Day 5: Idle TUSKER 1.0 1.0 1.0, Alarm TRUMPET 1.0 1.0 1.0, Hello TRUMPET 1.2 1.05 0.5, Pleased TUSKER 1.1 1.0 0.8;
    "mammoth", 25.0 0.95 130.0 0.5 Day 5: Idle TUSKER 0.9 0.92 1.15, Alarm TRUMPET 0.75 0.85 1.3, Hello TRUMPET 0.9 0.88 0.6, Pleased TUSKER 1.0 0.92 1.0;
    "rhinoceros", 10.0 0.60 90.0 0.2 Day 5: Idle SNORT 1.0 1.0 1.0, Alarm SNORT 1.2 1.0 0.9, Pleased GRUNT 0.75 0.6 1.1;
    "hippopotamus", 20.0 0.85 110.0 0.8 Day 5: Idle HONK 1.0 1.0 1.0, Alarm HONK 1.2 1.05 0.7, Pleased SNORT 0.9 0.9 0.7;
    "camel", 12.0 0.60 90.0 0.3 Day 5: Idle GROAN 1.0 1.0 1.0, Alarm GROAN 1.35 1.05 0.7, Pleased HUM 0.6 0.8 1.3;
    "llama", 4.0 0.28 50.0 0.5 Day 6: Idle HUM 1.0 1.0 1.0, Alarm SCREAM 0.75 0.85 1.0, Hello HUM 1.15 1.0 0.8, Pleased HUM 0.9 0.95 1.2;
    // Birds of prey, by day and by night.
    "golden eagle", 18.0 0.55 120.0 0.2 Day 6: Idle YELP 1.0 1.0 1.0, Alarm YELP 1.15 1.0 0.7, Pleased YELP 0.85 1.0 0.8;
    "white-headed eagle", 18.0 0.55 110.0 0.3 Day 6: Idle EAGLE 1.0 1.0 1.0, Alarm EAGLE 1.2 1.0 0.7, Pleased EAGLE 0.9 1.0 0.9;
    "falcon", 16.0 0.55 120.0 0.2 Day 6: Idle KEE 1.0 1.0 1.0, Alarm KEE 1.08 1.0 0.7, Pleased TICK 0.8 1.0 1.5;
    "phoenix", 18.0 0.60 90.0 0.2 Day 6: Idle SONG 0.45 1.0 2.0, Alarm YELP 0.8 1.0 1.4, Hello SONG 0.6 1.0 1.2, Pleased SONG 0.5 1.0 1.4;
    "thunderbird", 30.0 1.00 140.0 0.3 Always 5: Idle KEE 0.4 0.5 1.6, Alarm TERROR 1.5 1.3 0.7, Pleased GRUMBLE 0.7 0.8 1.3;
    "eagle owl", 22.0 0.50 45.0 0.6 Night 5: Idle HOOT 1.0 1.0 1.0, Alarm TICK 0.5 1.0 1.4, Pleased HOOT 1.15 1.0 0.7;
    "barn owl", 15.0 0.50 80.0 0.3 Night 5: Idle SCREECH 1.0 1.0 1.0, Alarm HISS 0.9 0.9 1.5, Pleased TRILL 2.2 2.0 0.9;
    "snowy owl", 22.0 0.55 90.0 0.4 Always 5: Idle SNOWY 1.0 1.0 1.0, Alarm CAW 0.75 0.85 0.6, Pleased SNOWY 1.2 1.0 0.7;
    // Crows.
    "raven", 18.0 0.60 60.0 0.5 Day 8: Idle KRAA 1.0 1.0 1.0, Alarm KRAA 1.2 1.05 0.7, Hello KRAA 0.9 0.95 1.2, Pleased TOCK 1.0 1.0 1.0;
    "magpie", 12.0 0.50 55.0 0.4 Day 8: Idle CHATTER 1.0 1.0 1.0, Alarm CHATTER 1.1 1.0 0.85, Pleased TOCK 1.5 1.4 0.8;
    "sun crow", 20.0 0.65 60.0 0.4 Day 8: Idle CAW 0.85 0.9 1.1, Alarm CAW 1.05 0.95 0.9, Hello KRAA 0.8 0.9 1.3, Pleased TOCK 0.8 0.9 1.1;
    "songbird", 12.0 0.35 25.0 0.6 Day 12: Idle SONG 1.15 1.0 0.95, Alarm TICK 1.2 1.0 1.0, Pleased SONG 1.3 1.0 0.7;
    // Parrots.
    "macaw", 18.0 0.70 70.0 0.7 Day 6: Idle PARROT 1.0 1.0 1.0, Alarm PARROT 1.12 1.0 1.0, Hello PARROT 0.9 1.0 0.7, Pleased TOCK 1.2 1.2 1.0;
    "cockatoo", 18.0 0.70 70.0 0.7 Day 6: Idle KEEOW 1.0 1.0 1.0, Alarm KEEOW 1.15 1.05 0.9, Hello KEEOW 0.9 1.0 0.6, Pleased TOCK 1.3 1.2 1.0;
    "parrot", 12.0 0.50 50.0 0.6 Day 8: Idle WOLFWHISTLE 1.0 1.0 1.0, Alarm KEEOW 1.3 1.2 0.7, Hello WOLFWHISTLE 1.1 1.0 0.9, Pleased TOCK 1.5 1.3 0.9;
    // Water birds.
    "duck", 10.0 0.45 35.0 0.6 Day 8: Idle QUACK 1.0 1.0 1.0, Alarm QUACK 1.2 1.05 0.75, Hello QUACK 1.05 1.0 0.8, Pleased QUACK 0.85 0.9 0.6;
    "goose", 16.0 0.65 50.0 0.75 Day 8: Idle GOOSE 1.0 1.0 1.0, Alarm GOOSE 1.15 1.0 0.85, Hello HISS 0.85 0.85 1.1, Pleased CLUCK 0.55 0.75 1.2;
    "swan", 14.0 0.50 90.0 0.5 Day 6: Idle SWAN 1.0 1.0 1.0, Alarm HISS 0.8 0.8 1.3, Pleased SWAN 0.9 1.0 0.7;
    "flamingo", 11.0 0.45 40.0 0.85 Day 8: Idle GOOSE 0.72 0.85 0.8, Alarm GOOSE 0.85 0.9 0.7, Pleased GOOSE 0.62 0.8 0.7;
    "heron", 15.0 0.55 120.0 0.2 Day 6: Idle FRAAK 1.0 1.0 1.0, Alarm FRAAK 1.15 1.0 0.9, Pleased TOCK 0.8 0.8 0.9;
    "crane", 25.0 0.75 80.0 0.8 Day 6: Idle BUGLE 1.0 1.0 1.0, Alarm BUGLE 1.1 1.0 0.8, Pleased BUGLE 0.6 0.9 0.6;
    "penguin", 12.0 0.55 45.0 0.85 Day 6: Idle ROOKERY 1.0 1.0 1.0, Alarm ROOKERY 1.15 1.0 0.7, Hello ROOKERY 1.05 1.0 0.9, Pleased CLUCK 0.5 0.7 1.3;
    // Fowl.
    "hen", 7.0 0.35 22.0 0.6 Day 10: Idle CLUCK 1.0 1.0 1.0, Alarm CACKLE 1.0 1.0 1.0, Hello CLUCK 1.1 1.0 0.8, Pleased CLUCK 0.75 0.95 1.15;
    "rooster", 22.0 0.75 90.0 0.5 Day 6: Idle CROW 1.0 1.0 1.0, Alarm CACKLE 0.85 0.9 1.0, Hello CLUCK 0.8 0.9 1.0, Pleased CLUCK 0.7 0.9 1.1;
    "peacock", 25.0 0.75 110.0 0.5 Day 6: Idle PEACOCK 1.0 1.0 1.0, Alarm CACKLE 0.75 0.8 1.1, Pleased CLUCK 0.65 0.85 1.2;
    // Small things in fur.
    "hare", 3.0 0.20 0.0 0.1 Night 4: Alarm THUMP 1.0 1.0 1.0;
    "rabbit", 3.0 0.20 0.0 0.2 Always 4: Alarm THUMP 1.2 1.1 1.0;
    "jackalope", 6.0 0.35 150.0 0.3 Night 5: Idle YODEL 1.0 1.0 1.0, Alarm THUMP 1.0 1.0 1.0;
    "wolpertinger", 6.0 0.35 140.0 0.3 Night 5: Idle YODEL 1.25 1.15 0.8, Alarm SCREAM 1.1 1.1 0.9;
    "squirrel", 9.0 0.35 60.0 0.3 Day 6: Idle CHIP 1.0 1.0 1.0, Alarm CHIP 1.1 1.0 0.8, Pleased SQUEAK 0.55 1.0 0.8;
    "mouse", 1.0 0.12 45.0 0.4 Night 8: Idle SQUEAK 1.0 1.0 1.0, Alarm SQUEAK 1.1 1.0 0.7, Pleased SQUEAK 0.9 1.0 1.2;
    "beaver", 9.0 0.40 120.0 0.2 Night 5: Idle HUM 1.35 1.25 0.7, Alarm THUMP 1.5 2.2 1.3, Pleased HUM 1.5 1.3 0.6;
    "otter", 8.0 0.35 70.0 0.5 Day 6: Idle WHISTLE 1.0 1.0 1.0, Alarm SCREAM 0.9 0.95 0.8, Pleased PURL 1.0 1.0 0.9;
    "marten", 6.0 0.30 110.0 0.1 Night 5: Idle PURL 1.15 1.1 0.7, Alarm SCREAM 1.0 1.0 1.0;
    "weasel", 4.0 0.25 100.0 0.1 Day 5: Idle PURL 1.4 1.25 0.5, Alarm SCREAM 1.4 1.25 0.7;
    "badger", 8.0 0.40 120.0 0.2 Night 5: Idle PURL 0.45 0.65 0.9, Alarm GROWL 1.7 1.6 0.6, Pleased PURL 0.4 0.65 0.8;
    "raccoon", 7.0 0.35 80.0 0.5 Night 6: Idle PURL 0.8 0.85 1.0, Alarm SCREAM 0.7 0.85 1.1, Pleased PURL 0.7 0.85 0.9;
    "hedgehog", 3.0 0.20 40.0 0.1 Night 6: Idle SNUFFLE 1.0 1.0 1.0, Alarm SNUFFLE 1.0 1.15 0.5;
    "fruit bat", 8.0 0.35 50.0 0.7 Night 6: Idle SCREAM 1.1 1.1 0.5, Alarm SCREAM 1.2 1.1 0.5;
    "mouse-eared bat", 4.0 0.18 40.0 0.5 Night 6: Idle SQUEAK 1.25 1.0 0.4, Alarm SQUEAK 1.3 1.0 0.4;
    "sugar glider", 7.0 0.28 70.0 0.5 Night 6: Idle YAP 1.0 1.0 1.0, Alarm SCREAM 1.3 1.2 0.6, Pleased PURL 1.6 1.3 0.5;
    // What has scales.
    "gecko", 12.0 0.45 60.0 0.5 Night 6: Idle TOKAY 1.0 1.0 1.0, Alarm HISS 1.2 1.2 0.5;
    "komodo dragon", 5.0 0.35 0.0 0.0 Day 4: Alarm HISS 0.5 0.55 2.0;
    "iguana", 2.5 0.20 0.0 0.0 Day 4: Alarm HISS 1.0 0.9 0.8;
    "basilisk", 10.0 0.55 90.0 0.2 Always 5: Idle HISS 0.5 0.5 2.4, Alarm TERROR 2.4 2.0 0.5;
    "crocodile", 18.0 0.80 140.0 0.6 Always 5: Idle BELLOW 1.0 1.0 1.0, Alarm HISS 0.5 0.5 2.2;
    "tortoise", 2.0 0.18 0.0 0.0 Day 4: Alarm HISS 0.7 0.75 0.7;
    // The dinosaurs: at rest what science makes of them, angry what the films do.
    "tyrannosaurus", 30.0 1.00 120.0 0.3 Day 5: Idle BOOM 0.9 0.95 1.1, Alarm TERROR 0.8 0.85 1.1, Pleased BOOM 1.0 0.95 0.7;
    "carnotaurus", 25.0 0.95 110.0 0.3 Day 5: Idle BOOM 1.05 1.05 1.0, Alarm TERROR 1.0 1.0 0.9, Pleased BOOM 1.15 1.05 0.7;
    "spinosaurus", 28.0 1.00 120.0 0.3 Day 5: Idle BOOM 0.95 1.0 1.1, Alarm TERROR 0.9 0.9 1.0, Pleased BOOM 1.05 1.0 0.7;
    "velociraptor", 14.0 0.60 60.0 0.7 Day 6: Idle CHIRR 0.55 0.65 1.0, Alarm TERROR 2.8 2.1 0.5, Hello CHIRR 0.65 0.7 0.8, Pleased CHIRR 0.5 0.65 1.2;
    "brachiosaurus", 30.0 0.95 130.0 0.6 Day 5: Idle BOOM 0.75 0.8 1.5, Alarm CREST 0.75 0.8 1.2, Pleased BOOM 0.85 0.8 1.0;
    "triceratops", 20.0 0.85 100.0 0.5 Day 5: Idle BOOM 1.3 1.25 0.9, Alarm GROAN 0.62 0.75 0.9, Pleased GRUMBLE 0.7 0.7 1.0;
    "ankylosaurus", 16.0 0.75 110.0 0.3 Day 5: Idle GRUMBLE 0.65 0.7 1.1, Alarm GROAN 0.75 0.8 0.7, Pleased GRUMBLE 0.75 0.7 1.0;
    "stegosaurus", 16.0 0.75 110.0 0.4 Day 5: Idle BOOM 1.45 1.3 0.9, Alarm GROAN 0.85 0.85 0.8, Pleased GRUMBLE 0.8 0.75 1.0;
    "parasaurolophus", 28.0 0.90 80.0 0.9 Day 5: Idle CREST 1.0 1.0 1.0, Alarm CREST 1.35 1.05 0.7, Hello CREST 1.2 1.0 0.6, Pleased CREST 0.85 1.0 0.7;
    "pachycephalosaurus", 14.0 0.60 90.0 0.5 Day 5: Idle CREST 1.7 1.5 0.5, Alarm GOOSE 0.45 0.6 1.4, Pleased GRUMBLE 1.1 1.0 0.8;
    "pteranodon", 22.0 0.75 80.0 0.6 Day 6: Idle FRAAK 0.75 0.8 1.3, Alarm FRAAK 0.95 0.85 1.0, Pleased TOCK 0.7 0.7 1.1;
    // Dragons: great ones rumble, small ones chirr, old ones of the east ring.
    "dragon", 30.0 1.00 110.0 0.4 Always 5: Idle DRAGON 1.0 1.0 1.0, Alarm TERROR 0.75 0.8 1.3, Hello DRAGON 1.3 1.05 0.5, Pleased DRAGON 1.15 1.0 0.9;
    "frost dragon", 30.0 1.00 110.0 0.4 Always 5: Idle DRAGON 1.1 1.15 1.1, Alarm TERROR 0.9 1.0 1.3, Hello DRAGON 1.4 1.2 0.5, Pleased DRAGON 1.25 1.15 0.9;
    "eastern dragon", 28.0 0.90 120.0 0.4 Always 5: Idle CREST 1.25 1.1 1.7, Alarm TRUMPET 0.45 0.6 2.0, Hello CREST 1.6 1.2 0.7, Pleased CREST 1.1 1.0 1.0;
    "hydra", 25.0 0.95 90.0 0.3 Always 6: Idle HISS 0.5 0.45 2.6, Alarm TERROR 1.1 1.0 1.0, Pleased DRAGON 1.4 1.1 0.7;
    "dragonet", 8.0 0.35 50.0 0.5 Always 8: Idle CHIRR 1.0 1.0 1.0, Alarm SCREAM 0.8 0.9 0.6, Hello CHIRR 1.2 1.05 0.7, Pleased PURR 1.3 1.2 0.9;
    // What is heard by its wings and legs.
    "honeybee", 3.0 0.20 14.0 0.3 Day 8: Idle BUZZ 1.0 1.0 1.0, Alarm BUZZ 1.25 1.1 0.5;
    "bumblebee", 3.5 0.24 16.0 0.2 Day 8: Idle BUZZ 0.66 0.8 1.1, Alarm BUZZ 0.85 0.85 0.5;
    "wasp", 3.0 0.20 18.0 0.2 Day 8: Idle BUZZ 0.62 1.1 0.9, Alarm BUZZ 0.8 1.2 0.5;
    "dragonfly", 2.5 0.15 25.0 0.1 Day 6: Idle WHIRR 1.0 1.0 1.0, Alarm WHIRR 1.15 1.0 0.7;
    "grasshopper", 6.0 0.22 20.0 0.8 Day 8: Idle CHIRP 1.0 1.0 1.0;
};

/// The families of which nobody hears a voice.
fn is_silent(family: Family) -> bool {
    matches!(
        family,
        Family::Giraffes
            | Family::Salamanders
            | Family::Beetles
            | Family::Mantises
            | Family::Butterflies
            | Family::Spiders
            | Family::Scorpions
    )
}

/// A kind's row and its size against it: its own, or the one of its family
/// that is nearest in height. Large animals speak lower than small ones, by
/// rather less than their height.
///
/// An ant has the bees for its family, but not their wings.
fn row(who: &str) -> Option<(&'static Kind, f32)> {
    if who == "ant" {
        return None;
    }
    if let Some(kind) = KINDS.iter().find(|k| k.who == who) {
        return Some((kind, 1.0));
    }
    let species = species::named(who)?;
    if is_silent(species.family) {
        return None;
    }
    KINDS
        .iter()
        .filter_map(|k| Some((k, species::named(k.who)?)))
        .filter(|(_, s)| s.family == species.family)
        .map(|(k, s)| (k, species.tall / s.tall))
        .min_by(|a, b| a.1.ln().abs().total_cmp(&b.1.ln().abs()))
        .map(|(k, taller)| (k, taller.powf(-0.7)))
}

/// What a kind sings for a reason. Who has no greeting and no alarm of its
/// own uses its everyday call; nobody is pleased who has no sound for it.
pub(super) fn part(who: &str, say: Say) -> Option<(&'static Call, Size)> {
    let (kind, high) = row(who)?;
    let own = |want: Say| kind.says.iter().find(|s| s.0 == want);
    let &(_, call, [pitch, mouth, long]) = match say {
        Say::Hello | Say::Alarm => own(say).or_else(|| own(Say::Idle)),
        Say::Idle | Say::Pleased => own(say),
    }?;
    let size = Size {
        pitch: pitch * high,
        mouth: mouth * high,
        long: long * high.powf(-0.4),
    };
    Some((call, size))
}

pub(super) fn manner(who: &str, say: Say) -> Option<Manner> {
    part(who, say)?;
    let (kind, _) = row(who)?;
    let base = Manner {
        reach: kind.reach,
        loud: kind.loud,
        every: 0.0,
        answers: kind.answers,
        when: kind.when,
        takes: kind.takes,
    };
    Some(match say {
        Say::Idle => Manner {
            every: kind.every,
            ..base
        },
        // Fright is louder, and it spreads.
        Say::Alarm => Manner {
            reach: kind.reach * 1.25,
            loud: (kind.loud * 1.25).min(1.0),
            answers: (kind.answers + 0.2).min(1.0),
            when: When::Always,
            ..base
        },
        Say::Hello => Manner {
            when: When::Always,
            ..base
        },
        // For whoever strokes it, and for nobody else.
        Say::Pleased => Manner {
            reach: (kind.reach * 0.3).clamp(1.0, 3.0),
            loud: kind.loud * 0.4,
            answers: 0.0,
            when: When::Always,
            ..base
        },
    })
}

#[cfg(test)]
pub(super) fn is_known_silent(who: &str) -> bool {
    who == "ant" || species::named(who).is_some_and(|s| is_silent(s.family))
}
