//! The voices of small animals and of the made-up ones.

use super::score::{AIR, Call, LATE, Note, OVER, RAGGED, ROUGH, SECOND, TREMBLE, calls};

calls! {
    /// A tokay gecko, whose call gave all geckos their name: a short note and a long one.
    TOKAY 2 3 {
        note 270 10 1 1;
        pitch 0 447 98 457;
        loud 0 -9 9 -2 19 0 98 -13;
        breath 0 34 98 32;
        mouth [24 380 570 -26 820 1230 -20 1520 1830 -9 2240 790 -7 2700 930 0]
            [73 370 600 -22 860 1250 -15 1460 1690 -10 2110 1030 -9 2620 750 0];
        note 679 1150 1 1;
        pitch 0 354 8 456 14 254 42 350 49 277 57 634 65 406 99 406;
        loud 0 -3 15 0 44 -8 79 -20 99 -32;
        breath 0 62 99 63;
        mouth [15 500 90 -14 940 480 -10 2570 890 0 2970 1160 -13 5370 1010 -16]
            [46 510 90 -10 840 330 -7 2590 670 0 2920 2180 -14 5210 970 -24]
            [77 570 150 -15 780 470 -10 2630 490 0 2910 730 -15 5110 1470 -35];
    }
    /// An alligator's bellow, the nearest a crocodile comes to singing: fifty slow
    /// pulses a second through a shut mouth.
    BELLOW 1 1 {
        note 2499 900 1 1;
        pitch 0 44 30 52 70 51 100 42;
        loud 0 -13 4 -1 67 -1 70 -5 76 -1 93 -10 97 -7 99 -18 100 -18;
        breath 0 64 36 63 39 16 100 44;
        grain [RAGGED 80 30 20 ROUGH 25 50 0];
        mouth [24 70 110 -18 170 150 0 280 260 -12 520 840 -19 6280 10040 -18]
            [74 70 110 -22 190 150 0 290 300 -15 550 870 -20 5900 9430 -16];
    }
    /// A squirrel scolding from a tree: one thin note, over and over.
    CHIP 1 1 {
        note 410 15 3 6;
        pitch 0 4250 10 4650 18 4450 30 4600 100 4480;
        loud 0 -20 10 0 30 -5 100 -20;
        breath 0 8;
        grain [OVER 35 2 0];
    }
    /// A honeybee's wings: 265 beats a second, near and a little further off.
    BUZZ 1 1 {
        note 2600 0 1 1;
        pitch 0 250 20 264 45 257 70 272 100 254;
        loud 0 -26 18 -6 40 0 62 -5 80 -2 100 -28;
        breath 0 10 6 29 9 8 100 4;
        grain [RAGGED 8 10 0 ROUGH 22 25 0 SECOND 101 40 0];
        mouth [49 260 420 -9 500 400 0 930 310 -10 1320 1360 -4 8340 13340 -4];
    }
    /// A dragonfly passing: dry wings, 35 beats a second.
    WHIRR 1 1 {
        note 1100 0 1 1;
        pitch 0 33 50 38 100 35;
        loud 0 -24 45 0 100 -26;
        breath 0 60;
        grain [RAGGED 30 25 0 AIR 0 90 0];
        mouth [50 420 500 -8 1500 1100 -3 3600 2200 0 7000 3000 -6];
    }
    /// A jackalope, said to sing like a cowboy at the next fire: two notes that break
    /// over. Nobody has measured one.
    YODEL 1 1 {
        note 520 60 1 1;
        pitch 0 330 50 350 54 600 100 620;
        loud 0 -14 15 -1 80 0 100 -16;
        breath 0 7;
        grain [RAGGED 6 6 0];
        mouth [20 560 240 0 1150 350 -8 2600 800 -20]
            [90 640 260 0 1400 420 -9 2800 800 -22];
        note 780 300 1 1;
        pitch 0 640 25 720 29 420 60 400 64 560 100 520;
        loud 0 -12 20 0 75 -2 100 -20;
        breath 0 7;
        grain [RAGGED 6 6 0 TREMBLE 55 2 10 LATE 60 0 0];
        mouth [50 620 260 0 1300 400 -9 2700 800 -21];
    }
    /// A sugar glider: a small dog's yap from a tree, again and again.
    YAP 1 1 {
        note 110 420 3 6;
        pitch 0 760 30 1050 100 690;
        loud 0 -8 20 0 100 -22;
        breath 0 22;
        grain [RAGGED 25 15 15];
        mouth [50 1100 450 0 2400 800 -5 4200 1400 -14];
    }
    /// A mouse: two or three thin squeaks at the edge of what one hears.
    SQUEAK 1 1 {
        note 75 90 2 4;
        fall 2 0 -1;
        pitch 0 4300 35 6100 100 5200;
        loud 0 -10 30 0 100 -18;
        breath 0 6;
        grain [OVER 10 2 0];
    }
    /// A hedgehog at work: puffs of breath, in and out.
    SNUFFLE 1 1 {
        note 150 110 4 7;
        fall 0 0 -1;
        pitch 0 60;
        loud 0 -14 30 0 100 -20;
        breath 0 97;
        grain [ROUGH 45 40 0];
        mouth [50 900 900 -10 2200 1500 0 5200 3000 -3];
    }
    /// Breath pressed out between the teeth: a warning that needs no throat.
    HISS 1 1 {
        note 950 0 1 1;
        pitch 0 80;
        loud 0 -18 12 -2 40 0 80 -5 100 -26;
        breath 0 100;
        grain [ROUGH 30 18 0];
        mouth [20 1400 1500 -14 3600 2200 -3 6400 3600 0]
            [90 1100 1300 -12 3000 2200 -2 5600 3600 0];
    }
    /// A grasshopper: bursts of dry ticks, 18 to the second.
    CHIRP 1 1 {
        note 420 230 3 5;
        pitch 0 17 100 19;
        loud 0 -8 40 0 100 -10;
        breath 0 96;
        grain [RAGGED 20 10 0 AIR 0 100 0];
        mouth [50 4200 2200 -12 6800 1600 0 9200 2000 -5];
    }
    /// A raccoon's or an otter's chatter: a purring trill that rises and falls.
    PURL 1 1 {
        note 620 160 1 3;
        pitch 0 620 30 820 70 760 100 560;
        loud 0 -14 25 0 75 -3 100 -20;
        breath 0 18;
        grain [RAGGED 15 12 0 TREMBLE 240 3 65];
        mouth [50 800 500 0 1700 700 -5 3200 1200 -12 5200 2200 -20];
    }
    /// An otter calling another: a short piercing whistle.
    WHISTLE 1 1 {
        note 260 340 1 3;
        pitch 0 5200 30 6900 70 6600 100 5600;
        loud 0 -14 25 0 75 -2 100 -18;
        breath 0 6;
        grain [OVER 12 3 0];
    }
    /// A hare or a rabbit, which has next to no voice: a hind foot on the ground.
    THUMP 1 1 {
        note 130 330 1 2;
        pitch 0 75 100 48;
        loud 0 -3 8 0 100 -30;
        breath 0 25;
        grain [RAGGED 30 20 0];
        mouth [50 70 70 0 180 140 -8 420 400 -22];
    }
    /// Small furred hunters cornered: a hoarse chattering shriek.
    SCREAM 1 1 {
        note 160 70 3 6;
        fall -2 2 -1;
        pitch 0 900 35 1250 100 820;
        loud 0 -10 20 0 70 -2 100 -18;
        breath 0 38;
        grain [RAGGED 90 35 35];
        mouth [50 1500 800 -2 2900 1100 0 4800 1700 -6 7600 2500 -14];
    }
    /// A great dinosaur at rest, as science has it: a swelling boom with the mouth
    /// shut, as the crocodiles and the cassowary make it.
    BOOM 1 1 {
        note 1900 700 1 2;
        pitch 0 48 30 62 70 58 100 42;
        loud 0 -22 30 -3 55 0 100 -26;
        breath 0 7;
        grain [RAGGED 10 8 0 ROUGH 11 22 0];
        mouth [50 65 50 0 128 70 -5 260 160 -15 560 300 -30];
    }
    /// The same one angry: nobody was there to hear it, so here the films have their
    /// say, over the boom.
    TERROR 1 1 {
        note 2100 0 1 1;
        pitch 0 95 10 175 35 160 70 120 100 62;
        loud 0 -12 8 -1 35 0 70 -4 100 -26;
        breath 0 30 60 40 100 55;
        grain [RAGGED 110 40 45 ROUGH 34 50 0 SECOND 139 45 0];
        mouth [8 190 160 -4 520 260 0 1150 420 -3 2400 900 -9 4600 2200 -17]
            [45 170 150 -2 640 300 0 1350 480 -4 2600 900 -10 4800 2200 -18]
            [95 110 100 0 330 220 -5 800 400 -14 1900 900 -22 4000 2200 -30];
    }
    /// Parasaurolophus: a hollow horn a good two metres long in its head.
    CREST 1 1 {
        note 1700 0 1 1;
        pitch 0 72 20 88 60 92 100 70;
        loud 0 -18 15 -2 60 0 100 -22;
        breath 0 8;
        grain [RAGGED 6 6 0 TREMBLE 48 1 12];
        mouth [20 90 60 0 265 70 -2 440 100 -7 700 180 -13 1200 400 -24]
            [80 92 60 0 280 70 -3 470 100 -9 740 180 -17 1250 400 -28];
    }
    /// A great dragon: a rumble like a landslip with breath behind it.
    DRAGON 1 1 {
        note 3000 0 1 1;
        pitch 0 34 20 46 55 42 80 50 100 28;
        loud 0 -20 15 -3 45 0 75 -2 100 -24;
        breath 0 25 60 35 100 70;
        grain [RAGGED 90 40 30 ROUGH 17 45 0 SECOND 151 50 0 AIR 0 60 0];
        mouth [15 70 60 0 210 150 -1 520 300 -7 1300 700 -17 3400 2200 -26]
            [60 80 70 0 260 170 0 640 350 -5 1600 800 -14 3800 2400 -22]
            [95 60 60 0 170 140 -5 430 300 -12 1500 900 -16 4200 2600 -18];
    }
    /// A dragonet, no bigger than a cat: a rolled, questioning chirr.
    CHIRR 1 1 {
        note 480 260 1 2;
        pitch 0 520 45 700 100 980;
        loud 0 -14 25 -1 70 0 100 -16;
        breath 0 14;
        grain [RAGGED 20 12 0 TREMBLE 270 2 70];
        mouth [10 700 350 0 1500 500 -6 3100 1000 -14]
            [95 1000 450 0 2100 700 -5 3900 1300 -13];
    }
}
