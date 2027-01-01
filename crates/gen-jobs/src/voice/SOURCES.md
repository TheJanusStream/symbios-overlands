# Where the numbers of the voices come from

The tables `beasts.rs`, `birds.rs` and `small.rs` hold numbers that were read off recordings of real calls: the
pitch line, the loudness line, the share of breath and the resonances of the mouth. No recording, and no part of
one, is in this repository or in the game: every sound is made from the numbers when it is needed.

## Recordings that were measured

All of them are on Wikimedia Commons.

- Public domain or CC0: sheep, goats, donkey, goose, raven, magpie, wolf, heron, alligator, peacock, white-headed
  eagle, moose, hen, blackbird, an elephant's trumpet, one cat, hedgehog, black cockatoo.
- CC BY: horse (Lemasson et al., PLOS ONE 0118468), lion, falcon, bear, bee (Spanac), an elephant's rumble
  (PLOS ONE 0010346).
- CC BY-SA: both dogs, cow (Mudchute), a calling cow, duck, pig, a cat's purring, rooster, crow (XC24828), fox, red
  deer, golden eagle, tokay, macaw, crane (XC156368), squirrel, swan (XC96531), king penguins, eagle owl (XC604112),
  barn owl (XC436948, Joost van Bruggen).
- GFDL: another cat.

## Not measured

- From published numbers, without a recording: a horse's nicker, a dog's whine, a cat's trill, a pig's squeal, the
  tune of a hen's cackle, a wolf's line, snowy owl, mouse, hare, otter, raccoon, penguin, dragonfly, grasshopper,
  camel, hippopotamus, rhinoceros, a tiger's chuff, a bear's hum, a raven's knocks, a parrot's whistles.
- Made up, because nobody can measure them: dinosaurs, dragons and other animals of tales. The large ones boom with
  the mouth shut, as the living relatives of the dinosaurs do, and roar only when they are angry.
- People: eight throats on the vowels that Peterson and Barney measured in 1952. They have no words on purpose.
- A kind without a row of its own in `cast.rs` takes the call of its family, pitched by its height.

## When a voice sounds wrong

| What is heard | Where to change it |
| --- | --- |
| too high, too low, too small | the three numbers behind the call in `cast.rs`: pitch, mouth, length |
| too clean, like a toy | more `RAGGED`, `ROUGH` and breath in the note; too hoarse: less |
| buzzing or electric | `RAGGED` is too small, or the breath is near nought |
| hollow, like a pipe | the widths of the mouth are too small: the second number of each resonance |
| too often, too loud | `every` and `loud` in `cast.rs` |
| people like a machine | the fall of the pitch and the lengths in `people.rs` |
