//! The voices of the birds, read off recordings like the beasts'.

use super::score::{Call, LATE, Note, OVER, RAGGED, ROUGH, SECOND, TREMBLE, calls};

calls! {
    /// A raven: deep, wooden and hoarse, two to four of them.
    KRAA 1 1 {
        note 219 620 2 4;
        pitch 0 489 20 507 43 628 52 650 64 630 93 517 98 520;
        loud 0 -23 20 -8 39 -2 77 0 98 -5;
        breath 0 38 70 10 98 35;
        grain [RAGGED 50 20 30 ROUGH 30 40 0];
        mouth [24 510 430 -21 960 450 -3 1150 500 -1 1340 450 0 5540 8870 -24]
            [73 530 370 -20 980 510 -4 1170 610 -5 1370 630 0 3850 6150 -26];
    }
    /// A duck: a loud first quack or two and a falling row after it.
    QUACK 1 1 {
        note 159 75 4 8;
        fall -1 -3 -2;
        pitch 0 324 9 324 16 234 22 212 31 155 53 171 62 215 97 216;
        loud 0 -6 44 -1 59 -7 75 -18 97 -22;
        breath 0 62 53 50 69 71 97 71;
        grain [RAGGED 50 25 30];
        mouth [24 320 440 -34 760 260 -18 1580 1420 -4 3450 1280 0 4370 4350 -12]
            [72 280 440 -31 630 640 -23 1620 1600 -7 3520 1070 0 4780 5520 -10];
    }
    /// A goose: the voice breaks up into its octave and back, one honk after another.
    GOOSE 1 1 {
        note 220 210 1 2;
        pitch 0 735 20 731 32 657 48 627 66 775 89 683 98 683;
        loud 0 -14 7 -8 23 -3 52 -1 84 -9 91 -15 98 -28;
        breath 0 25 9 13 30 42 98 10;
        grain [RAGGED 15 12 45];
        mouth [16 440 110 -12 1140 870 -12 1620 1120 0 2300 940 -9 3500 4130 -13]
            [48 510 70 -13 1220 590 -7 1620 1100 0 2240 840 -1 4000 1840 -9]
            [81 440 120 -11 1190 830 -6 1630 980 0 2470 1100 -11 3530 2480 -11];
        note 199 190 1 3;
        fall 2 0 -1;
        pitch 0 671 78 611 82 622 90 683 98 699;
        loud 0 -13 12 -3 25 0 70 -1 98 -12;
        breath 0 65 48 59 72 18 98 52;
        grain [RAGGED 15 12 45];
        mouth [16 780 50 -12 1260 90 0 1570 210 -7 2150 1280 -7 3350 5360 -17]
            [48 1010 70 -20 1250 100 0 1520 300 -8 2460 680 -11 3120 5000 -17]
            [81 770 60 -11 1250 100 0 1540 340 -15 2210 1940 -13 3930 6290 -21];
    }
    /// A cock: two short notes, a longer one, and the last held and let sag.
    CROW 1 1 {
        note 150 70 1 1;
        pitch 0 683 14 698 22 812 31 856 56 885 78 849 89 777 97 645;
        loud 0 -6 47 0 75 -2 97 -8;
        breath 0 24 69 3 97 38;
        grain [RAGGED 20 15 10];
        mouth [24 560 500 -25 1660 410 -2 1940 450 0 6240 1010 -6 8410 6090 -17]
            [72 620 380 -20 1560 390 -2 1820 380 0 5990 1120 -11 8870 7750 -18];
        note 190 -22 1 1;
        pitch 0 786 38 977 53 981 71 887 79 759 97 603;
        loud 0 -5 38 0 97 -3;
        breath 0 42 32 3 97 23;
        grain [RAGGED 15 10 10];
        mouth [24 400 30 -19 950 1310 -9 1770 1820 0 2120 890 -5 6230 9960 -14]
            [72 420 30 -10 970 1010 -9 1760 1940 0 2350 1050 -3 5990 9590 -12];
        note 399 -35 1 1;
        pitch 0 734 15 867 25 895 99 855;
        loud 0 -2 99 -1;
        breath 0 7 99 0;
        grain [RAGGED 10 8 5];
        mouth [16 440 30 -9 1050 1620 -3 1740 1270 0 3640 260 -4 9050 12290 -14]
            [49 430 40 -6 1110 910 -4 1670 990 0 3710 260 -3 10050 8360 -10]
            [82 430 40 -3 1140 910 -1 1720 1060 0 3660 260 -7 9890 5730 -6];
        note 1050 0 1 1;
        pitch 0 767 7 653 16 741 23 743 34 826 88 859 94 821 99 714;
        loud 0 -4 8 -8 17 -3 32 -6 75 0 99 -4;
        breath 0 18 17 0 93 0 99 24;
        grain [RAGGED 8 8 5];
        mouth [16 420 30 -20 710 870 -12 1280 1880 -4 1930 690 0 5690 9110 -18]
            [49 410 30 -11 870 570 -17 1820 2910 -10 1640 950 0 5810 9290 -13]
            [82 390 30 -13 820 660 -18 1610 2580 -9 1640 870 0 5850 9360 -14];
    }
    /// A hen going about: soft low clucks, now and then one drawn out.
    CLUCK 1 1 {
        note 120 230 3 6;
        pitch 0 792 96 825;
        loud 0 -16 21 -2 42 0 58 -3 79 -18 96 -19;
        breath 0 54 25 18 96 50;
        grain [RAGGED 20 15 10];
        mouth [47 820 130 0 920 200 -7 2040 1310 -17 3100 2350 -15 5290 8470 -23];
        note 260 200 0 1;
        pitch 0 620 40 760 100 560;
        loud 0 -16 21 -2 42 0 58 -3 79 -18 96 -19;
        breath 0 54 25 18 96 50;
        grain [RAGGED 20 15 10];
        mouth [47 820 130 0 920 200 -7 2040 1310 -17 3100 2350 -15 5290 8470 -23];
    }
    /// A hen that has laid, or been frightened: short notes that gather, and the one
    /// they were for. The mouth is the cock's, the notes are not measured.
    CACKLE 1 1 {
        note 95 150 2 5;
        fall 2 3 1;
        pitch 0 560 40 690 100 540;
        loud 0 -16 21 -2 42 0 58 -3 79 -18 96 -19;
        breath 0 54 25 18 96 50;
        grain [RAGGED 30 20 15];
        mouth [47 820 130 0 920 200 -7 2040 1310 -17 3100 2350 -15 5290 8470 -23];
        note 420 0 1 1;
        pitch 0 620 20 880 45 1080 70 980 100 640;
        loud 0 -10 15 -2 45 0 75 -4 100 -20;
        breath 0 18;
        grain [RAGGED 40 25 30];
        mouth [24 400 30 -19 950 1310 -9 1770 1820 0 2120 890 -5 6230 9960 -14]
            [72 420 30 -10 970 1010 -9 1760 1940 0 2350 1050 -3 5990 9590 -12];
    }
    /// A carrion crow: three or four rough caws on one note, evenly spaced.
    CAW 1 1 {
        note 419 330 3 4;
        pitch 0 604 18 775 54 745 67 365 74 286 79 334 87 595 99 595;
        loud 0 -14 12 -4 31 0 58 -1 99 -9;
        breath 0 32 17 61 50 43 99 62;
        grain [RAGGED 70 30 20 ROUGH 70 35 0];
        mouth [16 520 830 -37 1750 1070 0 3440 990 -11 6010 4980 -4 9600 4900 -6]
            [49 570 920 -39 1670 780 0 3440 1150 -5 5950 4840 -4 9580 4560 -11]
            [82 640 910 -35 1590 860 -1 3690 610 0 5580 3420 -2 9100 4890 -10];
    }
    /// A blackbird's verse: a few round whistled notes that are never quite the same,
    /// and a thin scratch of an end.
    SONG 1 2 {
        note 210 60 1 1;
        pitch 0 1714 46 1819 73 1783 90 1656 99 1749;
        loud 0 -35 13 -10 37 -2 48 -9 62 -9 70 0 87 -1 99 -11;
        breath 0 1;
        grain [OVER 4 1 0];
        note 230 40 0 1;
        pitch 0 2394 8 2450 25 1703 33 1562 49 2496 55 2446 65 2696 99 2628;
        loud 0 -35 4 -16 17 -1 32 -15 40 -2 54 -7 64 0 99 -23;
        breath 0 1;
        grain [OVER 4 1 0];
        note 260 150 1 1;
        pitch 0 2085 16 2098 21 2227 28 2173 39 2312 45 2079 52 2149 99 2165;
        loud 0 -18 12 -7 14 -14 61 0 77 -14 81 -4 92 -28 99 -30;
        breath 0 1;
        grain [OVER 4 1 0 TREMBLE 420 5 20];
        note 300 60 1 2;
        pitch 0 2657 21 2868 23 2685 28 2179 30 2095 99 2060;
        loud 0 -35 8 -13 22 -17 63 0 82 -6 89 -18 92 -35 99 -35;
        breath 0 1;
        grain [OVER 12 6 0];
        note 320 110 0 1;
        pitch 0 1351 34 1351 52 1401 64 1540 77 1831 94 1847 99 1784;
        loud 0 -32 6 -17 52 -5 56 -11 70 0 86 -4 92 -26 99 -22;
        breath 0 1;
        grain [OVER 4 1 0];
        note 46 -4 3 6;
        fall 3 0 -1;
        pitch 0 2600 50 5400 100 7600;
        loud 0 -22 30 -14 70 -12 100 -24;
        breath 0 8;
        grain [OVER 20 0 0];
    }
    /// The same bird with a cat below it: hard ticks that run together.
    TICK 1 1 {
        note 42 95 4 9;
        fall 1 0 0;
        pitch 0 2300 40 3600 100 2500;
        loud 0 -8 25 0 100 -20;
        breath 0 18;
        grain [OVER 40 20 0];
    }
    /// The white-headed eagle, which looks better than it sounds: a thin yelping
    /// row of chirps.
    EAGLE 1 1 {
        note 200 200 1 1;
        pitch 0 1796 51 2007 69 1986 89 1813 99 1901;
        loud 0 -33 12 -13 18 -16 40 -2 65 0 78 -4 85 -17 99 -17;
        breath 0 1;
        grain [OVER 45 8 0];
        note 180 230 3 5;
        fall -1 0 -1;
        pitch 0 1310 8 1319 28 1532 35 1917 39 2040 68 2136 79 2317 99 2095;
        loud 0 -27 7 -10 31 -11 39 -3 72 0 99 -14;
        breath 0 1;
        grain [OVER 45 8 0];
    }
    /// A peacock: a loud wide-open cry that climbs and drops again, once or several times.
    PEACOCK 1 1 {
        note 819 620 1 3;
        pitch 0 582 55 585 71 550 87 489 99 490;
        loud 0 -40 2 -31 4 -25 17 -13 29 -12 52 0 80 -6 89 -17 99 -35;
        breath 0 4 99 7;
        grain [RAGGED 8 8 8];
        mouth [18 900 60 -4 1110 90 -2 1260 130 -1 1800 640 0 7730 12370 -18]
            [49 900 60 -4 1100 80 0 1380 160 0 1940 380 -14 8080 6150 -20]
            [81 810 60 -3 1000 70 0 1280 150 0 1720 610 -29 8380 7040 -25];
    }
    /// A golden eagle: single yelps that step down, with long rests.
    YELP 1 1 {
        note 135 600 2 4;
        pitch 0 2500 35 2420 37 1950 62 1780 64 1400 100 1080;
        loud 0 -7 7 0 48 -1 59 -5 67 -13 78 -15 91 -35 98 -35;
        breath 0 2;
        grain [OVER 25 2 0];
    }
    /// A falcon at its rock: a harsh whining scold, over and over.
    KEE 1 1 {
        note 330 90 1 3;
        pitch 0 765 70 860 98 845;
        loud 0 -24 17 -9 76 0 86 -3 98 -18;
        breath 0 25 38 0 92 42 98 20;
        grain [RAGGED 15 12 20];
        mouth [16 460 170 -34 1260 110 0 1730 400 0 3130 1100 -11 4740 4580 -26]
            [49 480 180 -31 1320 90 0 1850 490 0 2950 2140 -14 4730 1960 -26]
            [82 490 190 -34 1370 120 -1 1880 420 0 3220 1890 -18 4970 2210 -19];
        note 480 80 2 4;
        fall 0 -3 -1;
        pitch 0 630 6 634 23 743 47 760 54 714 55 763 61 816 99 854;
        loud 0 -12 24 -7 52 -7 80 0 86 -3 93 -16 99 -20;
        breath 0 36 41 79 69 1 99 16;
        grain [RAGGED 25 18 45];
        mouth [16 690 1110 -34 1400 470 -2 1700 520 0 2970 960 -5 4590 4790 -22]
            [49 880 1410 -36 1430 640 -3 1790 710 0 3430 740 -9 4800 3110 -19]
            [82 940 1380 -25 1530 450 -1 1790 450 0 3510 910 -10 4700 2170 -19];
    }
    /// A scarlet macaw: a torn scream with the whole beak in it.
    PARROT 1 1 {
        note 559 420 1 3;
        pitch 0 640 20 690 70 670 100 590;
        loud 0 -21 8 -12 18 -13 25 -3 33 0 80 -3 99 -19;
        breath 0 48 40 75 99 70;
        grain [RAGGED 70 30 25 ROUGH 60 30 0];
        mouth [16 1130 80 -9 1480 260 -6 2090 1390 -5 3300 2500 0 6990 3740 -8]
            [49 1050 70 -8 1550 220 -16 2290 1010 -6 3330 2330 0 7340 3940 -8]
            [82 1060 70 -6 1540 220 -14 2250 1010 -4 3410 3060 0 7370 3630 -7];
    }
    /// A magpie scolding: dry rattled notes, ten to the second.
    CHATTER 1 1 {
        note 94 4 5 9;
        pitch 0 396 40 401 65 379 80 324 85 247 90 234 95 234;
        loud 0 -20 28 -2 45 0 70 -8 100 -22;
        breath 0 55 60 49 95 68;
        grain [RAGGED 90 40 20 ROUGH 40 30 0];
        mouth [47 870 1390 -47 2020 440 0 2270 380 -3 4830 2390 -14 7570 4150 -18];
    }
    /// A king penguin: five or six brayed notes in two voices at once, one throat each,
    /// that beat against each other. From published numbers; the recording is a crowd.
    ROOKERY 1 1 {
        note 330 70 4 6;
        fall -1 4 0;
        pitch 0 390 20 470 70 450 100 370;
        loud 0 -16 15 -1 75 0 100 -18;
        breath 0 18;
        grain [RAGGED 15 12 15 SECOND 107 75 0];
        mouth [30 700 420 -3 1350 500 0 2400 800 -7 4200 1600 -18]
            [80 620 380 -2 1200 480 0 2200 800 -9 4000 1600 -20];
    }
    /// A crane: a clattering trumpet, 27 knocks a second, down its long windpipe.
    BUGLE 1 1 {
        note 400 170 2 4;
        pitch 0 525 15 562 39 549 48 491 55 556 68 558 90 477 99 636;
        loud 0 -8 22 -1 46 -5 78 0 86 -2 99 -12;
        breath 0 71 28 23 48 58 99 62;
        grain [RAGGED 20 15 15 TREMBLE 270 2 70 LATE 1 0 0];
        mouth [24 650 120 -26 1150 310 -2 2140 820 0 4330 5480 -11 9610 7650 -21]
            [74 610 70 -19 1120 340 0 2110 740 0 3950 3440 -13 9460 9250 -21];
    }
    /// A heron that has been walked in on: one dreadful croak.
    FRAAK 1 1 {
        note 460 650 1 3;
        pitch 0 251 23 267 26 244 39 320 58 275 72 294 80 376 99 317;
        loud 0 -13 49 0 78 -4 99 -12;
        breath 0 70 99 79;
        grain [RAGGED 80 35 30 ROUGH 60 35 0];
        mouth [24 470 750 -21 1080 90 -14 2080 530 -6 3570 1030 0 5100 1730 -5]
            [74 510 800 -24 1080 120 -12 2030 480 -9 3580 990 0 5170 1940 -4];
    }
    /// A black cockatoo: it climbs, holds, breaks, and lets the rest out as breath.
    KEEOW 1 1 {
        note 1050 500 1 2;
        pitch 0 800 9 1700 17 1800 18 2400 52 2450 54 1950 70 1720 85 1900 100 1650;
        loud 0 -30 2 -29 6 -14 13 -5 28 -1 34 -4 58 -1 69 -6 100 -10;
        breath 0 5 52 7 58 45 100 55;
        grain [RAGGED 10 8 25];
        mouth [12 1150 770 -14 1560 1100 -6 2190 1620 0 2760 1230 -4 4130 5540 -16]
            [37 740 1190 -27 1750 740 -8 2350 1300 -1 3010 1220 0 4450 2580 -15]
            [62 1060 1090 -14 1630 1110 -8 2370 1930 0 3050 1190 -2 4240 6780 -10]
            [87 1090 1050 -18 1560 1110 -7 2280 2060 0 2910 1530 -2 4010 6420 -7];
    }
    /// A swan: short honks through a long neck, hoarse at the edges.
    SWAN 1 1 {
        note 160 70 1 2;
        pitch 0 415 41 453 69 451 97 424;
        loud 0 -3 44 0 97 -3;
        breath 0 48 38 17 97 33;
        grain [RAGGED 12 10 20];
        mouth [24 490 780 -16 740 110 -16 1200 1550 0 3510 550 -3 9300 14880 -18]
            [72 500 790 -20 740 110 -18 1300 1600 0 3480 500 -5 8850 14160 -18];
        note 210 420 1 1;
        pitch 0 392 27 395 53 441 97 433;
        loud 0 -3 43 0 97 -8;
        breath 0 77 47 37 97 47;
        grain [RAGGED 20 15 25];
        mouth [24 460 30 -24 900 1320 0 3160 650 -3 3640 260 -6 8750 13990 -17]
            [72 460 30 -27 1060 1140 -3 2300 570 0 3630 250 -12 8950 14310 -22];
    }
    /// An eagle owl: one deep round hoot that sinks at its end. The pitch and the length
    /// were measured, the mouth is the least there can be.
    HOOT 1 1 {
        note 390 180 1 1;
        pitch 0 285 18 340 60 332 100 275;
        loud 0 -16 15 -2 45 0 80 -4 100 -22;
        breath 0 5;
        grain [RAGGED 3 2 0];
        mouth [50 310 190 0 640 160 -16 980 260 -30];
    }
    /// A snowy owl: a hoarse low hoot, two to four of them.
    SNOWY 1 1 {
        note 330 420 2 4;
        pitch 0 190 30 225 100 185;
        loud 0 -14 20 -1 60 0 100 -20;
        breath 0 12;
        grain [RAGGED 12 8 10];
        mouth [50 230 170 0 460 180 -9 900 400 -22];
    }
    /// A barn owl, which does not hoot: a drawn-out tearing hiss. Where it is strongest
    /// and how long it is were measured, the rest lay under the wind.
    SCREECH 1 1 {
        note 1300 0 1 1;
        pitch 0 900 12 980 70 950 100 860;
        loud 0 -16 10 -7 45 0 70 -2 100 -24;
        breath 0 60 50 72 100 80;
        grain [RAGGED 150 45 30 ROUGH 65 45 0];
        mouth [10 1850 420 0 2900 900 -10 4300 1400 -15 6800 2500 -24]
            [90 1750 420 0 2800 900 -9 4100 1400 -14 6600 2500 -23];
    }
    /// A raven among friends: round knocks like a drop on a hollow log.
    TOCK 1 1 {
        note 70 150 2 4;
        fall 3 0 0;
        pitch 0 420 30 560 100 380;
        loud 0 -4 12 0 100 -26;
        breath 0 6;
        grain [RAGGED 15 10 0];
        mouth [50 540 200 0 1150 300 -7 2300 700 -20];
    }
    /// A parrot that has lived with people: two whistles it was not taught on purpose.
    WOLFWHISTLE 1 1 {
        note 430 110 1 1;
        pitch 0 1250 70 2450 100 2600;
        loud 0 -16 20 -2 80 0 100 -18;
        breath 0 3;
        grain [OVER 7 2 0];
        note 620 300 1 1;
        pitch 0 1500 30 2350 45 2300 100 1050;
        loud 0 -14 25 0 70 -2 100 -20;
        breath 0 3;
        grain [OVER 7 2 0];
    }
}
