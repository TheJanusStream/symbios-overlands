//! The travel journal's book (#2175): one page for each world one has been to, and who
//! was met on the way.
//!
//! It is read and written as the best times are ([`crate::play::best`], whose docs say
//! why): what a slot holds that this build cannot use is dropped alone, a second session
//! of the same account loses nothing by writing later ([`Journal::merged`]), and what
//! was written down longest ago makes room past a cap. Only a page torn out
//! ([`Journal::forget`]) is not brought back by the slot's older copy of it.

use std::collections::HashMap;

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most worlds a journal has pages for, and the most photos it keeps: a page is some
/// 400 bytes and a photo's small copy some 20 KB, and a browser gives a page's storage
/// about 5 MB in all.
pub const MAX_PAGES: usize = 300;
pub const MAX_PHOTOS: usize = 40;

/// The most places and games one page names.
const MAX_ON_PAGE: usize = 64;

/// The longest name written down, in characters, and the longest world's DID, in bytes.
const MAX_NAME_CHARS: usize = 80;
const MAX_WORLD_BYTES: usize = 2048;

/// What one has of one world.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// The world, by its owner's DID.
    pub world: String,
    /// What it was called, and its owner's handle, when one was last there; empty where
    /// neither was known.
    pub name: String,
    pub handle: String,
    /// The days one was there first and last, as `2027-01-02`, and how often.
    pub first: String,
    pub last: String,
    pub visits: u32,
    /// The places found, in the order they were.
    pub places: Vec<String>,
    /// How many more there were to find when one was last there.
    pub left: u32,
    /// The courses, hunts and games brought to their end.
    pub won: Vec<String>,
    /// Who was met there, by the engine's names.
    pub met: Vec<String>,
    /// The photos taken there, by their numbers.
    pub photos: Vec<u32>,
}

/// An animal one knows.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Met {
    /// The engine's name for it.
    pub who: String,
    /// The day and the world one first met it in.
    pub day: String,
    pub world: String,
    /// Whether one of them let itself be stroked, and was fed.
    pub stroked: bool,
    pub fed: bool,
}

/// The journal: its pages, the one written on last at the end, and everybody met, the
/// first at the start.
///
/// Kept by [`super::keep`]; never removed at logout.
#[derive(Resource, Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Journal {
    pub pages: Vec<Page>,
    pub met: Vec<Met>,
}

impl<'de> Deserialize<'de> for Journal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).map(|stored| Self::from_stored(&stored))
    }
}

/// A text of `stored`, no longer than a name may be; empty where there is none.
fn text(stored: &Value, key: &str) -> String {
    let text = stored.get(key).and_then(Value::as_str).unwrap_or_default();
    shortened(text)
}

/// `name` as it is written down: on one line, and no longer than a name may be.
pub(super) fn shortened(name: &str) -> String {
    let line = name.lines().next().unwrap_or_default().trim();
    line.chars().take(MAX_NAME_CHARS).collect()
}

fn number(stored: &Value, key: &str) -> u32 {
    let number = stored.get(key).and_then(Value::as_f64).unwrap_or_default();
    // A cast saturates, and takes what is no number for nought.
    number.round() as u32
}

fn list(stored: &Value, key: &str) -> Vec<String> {
    let all = stored.get(key).and_then(Value::as_array);
    let texts = all.into_iter().flatten().filter_map(Value::as_str);
    let mut list = Vec::new();
    for text in texts {
        add(&mut list, text);
    }
    list
}

/// Writes `name` on `list` where it does not stand there already and there is room.
/// Whether it was written.
fn add(list: &mut Vec<String>, name: &str) -> bool {
    let name = shortened(name);
    let is_new = !name.is_empty() && list.len() < MAX_ON_PAGE && !list.contains(&name);
    if is_new {
        list.push(name);
    }
    is_new
}

/// Whether `world` can be a world's DID.
fn is_world(world: &str) -> bool {
    !world.is_empty() && world.len() <= MAX_WORLD_BYTES
}

impl Page {
    fn from_stored(stored: &Value) -> Option<Self> {
        let world = stored.get("world")?.as_str()?;
        is_world(world).then(|| Self {
            world: world.to_owned(),
            name: text(stored, "name"),
            handle: text(stored, "handle"),
            first: text(stored, "first"),
            last: text(stored, "last"),
            visits: number(stored, "visits"),
            places: list(stored, "places"),
            left: number(stored, "left"),
            won: list(stored, "won"),
            met: list(stored, "met"),
            photos: {
                let all = stored.get("photos").and_then(Value::as_array);
                let numbers = all.into_iter().flatten().filter_map(Value::as_u64);
                numbers.filter_map(|one| one.try_into().ok()).collect()
            },
        })
    }

    /// What was written on this page since it was as `then`, as a page of its own: `None`
    /// where nothing was.
    fn since(&self, then: &Self) -> Option<Self> {
        let fresh = |all: &[String], old: &[String]| {
            let fresh = all.iter().filter(|one| !old.contains(one));
            fresh.cloned().collect()
        };
        (self != then).then(|| Self {
            first: self.last.clone(),
            visits: self.visits.saturating_sub(then.visits).max(1),
            places: fresh(&self.places, &then.places),
            won: fresh(&self.won, &then.won),
            met: fresh(&self.met, &then.met),
            photos: {
                let all = self.photos.iter().copied();
                all.filter(|photo| !then.photos.contains(photo)).collect()
            },
            ..self.clone()
        })
    }

    /// This page with all that `later` has of the same world.
    fn with(mut self, later: Self) -> Self {
        let days = |a: String, b: String, first: bool| match (a.is_empty(), b.is_empty()) {
            (true, _) => b,
            (_, true) => a,
            _ if first => a.min(b),
            _ => a.max(b),
        };
        // What the world was like is told by who was there last.
        let (then, now) = if later.last >= self.last {
            (&self, &later)
        } else {
            (&later, &self)
        };
        let told = |now: &String, then: &String| if now.is_empty() { then } else { now }.clone();
        let (name, handle) = (told(&now.name, &then.name), told(&now.handle, &then.handle));
        let left = now.left;
        self.first = days(self.first, later.first, true);
        self.last = days(self.last, later.last, false);
        self.visits = self.visits.max(later.visits);
        (self.name, self.handle, self.left) = (name, handle, left);
        for (own, others) in [
            (&mut self.places, &later.places),
            (&mut self.won, &later.won),
            (&mut self.met, &later.met),
        ] {
            others.iter().for_each(|one| {
                add(own, one);
            });
        }
        for photo in later.photos {
            if !self.photos.contains(&photo) {
                self.photos.push(photo);
            }
        }
        self
    }
}

impl Met {
    fn from_stored(stored: &Value) -> Option<Self> {
        let flag = |key: &str| stored.get(key).and_then(Value::as_bool) == Some(true);
        let met = Self {
            who: text(stored, "who"),
            day: text(stored, "day"),
            world: stored
                .get("world")
                .and_then(Value::as_str)
                .filter(|world| is_world(world))
                .unwrap_or_default()
                .to_owned(),
            stroked: flag("stroked"),
            fed: flag("fed"),
        };
        (!met.who.is_empty()).then_some(met)
    }
}

/// Lets go of all pages but `most`: first of those one was on the longest ago.
fn drop_pages(pages: &mut Vec<Page>, most: usize) {
    let over = pages.len().saturating_sub(most);
    if over == 0 {
        return;
    }
    let mut oldest: Vec<usize> = (0..pages.len()).collect();
    oldest.sort_by(|&a, &b| pages[a].last.cmp(&pages[b].last));
    oldest.truncate(over);
    let mut at = 0..;
    pages.retain(|_| at.next().is_some_and(|at| !oldest.contains(&at)));
}

/// One page for each world, at the place of its last, and [`MAX_PAGES`] of them at most.
fn bound(pages: impl DoubleEndedIterator<Item = Page>) -> Vec<Page> {
    let mut newest_first: Vec<Option<Page>> = Vec::new();
    let mut place: HashMap<String, usize> = HashMap::new();
    for page in pages.rev() {
        match place.get(&page.world) {
            Some(&at) => {
                let later = newest_first[at].take().unwrap_or_default();
                newest_first[at] = Some(page.with(later));
            }
            None => {
                place.insert(page.world.clone(), newest_first.len());
                newest_first.push(Some(page));
            }
        }
    }
    let mut pages = newest_first.into_iter().rev().flatten().collect();
    drop_pages(&mut pages, MAX_PAGES);
    pages
}

/// Each kind of animal once, as it was met first.
fn known(met: impl Iterator<Item = Met>) -> Vec<Met> {
    let mut all: Vec<Met> = Vec::new();
    for one in met {
        match all.iter_mut().find(|known| known.who == one.who) {
            Some(known) => {
                known.stroked |= one.stroked;
                known.fed |= one.fed;
            }
            None => all.push(one),
        }
    }
    all
}

impl Journal {
    /// Whether nothing is written in it.
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty() && self.met.is_empty()
    }

    /// The journal a slot holds: whatever of it can be read.
    pub fn from_stored(stored: &Value) -> Self {
        let all = |key: &str| {
            let all = stored.get(key).and_then(Value::as_array);
            all.map(Vec::as_slice).unwrap_or_default()
        };
        let mut journal = Self {
            pages: bound(all("pages").iter().filter_map(Page::from_stored)),
            met: known(all("met").iter().filter_map(Met::from_stored)),
        };
        journal.drop_photos();
        journal
    }

    /// `stored`, what the slot holds now, and `live`, this session's, as one. Both began
    /// as `base`, what the slot held when this session last read or wrote it: a page or a
    /// photo that was there then, and is not in one of the two now, was let go there, and
    /// goes from both.
    pub fn merged(base: &Self, stored: &Self, live: &Self) -> Self {
        let others = stored.pages.iter().filter(|page| {
            let world = &page.world;
            base.page(world).is_none() || live.page(world).is_some()
        });
        let own = live.pages.iter().filter_map(|page| {
            match (base.page(&page.world), stored.page(&page.world)) {
                // Torn out elsewhere: what was written here since begins a new one.
                (Some(then), None) => page.since(then),
                _ => Some(page.clone()),
            }
        });
        let mut both = Self {
            pages: bound(others.cloned().chain(own)),
            met: known(stored.met.iter().chain(&live.met).cloned()),
        };
        let [there, here] = [stored, live].map(|one| one.photos().collect::<Vec<_>>());
        for photo in base.photos() {
            if !there.contains(&photo) || !here.contains(&photo) {
                both.let_go(photo);
            }
        }
        both.drop_photos();
        both
    }

    /// The page of `world`.
    pub fn page(&self, world: &str) -> Option<&Page> {
        self.pages.iter().find(|page| page.world == world)
    }

    /// The page of `world` to write on, the last of all from now on; a new one where
    /// there is none.
    fn open(&mut self, world: &str) -> &mut Page {
        let page = match self.pages.iter().position(|page| page.world == world) {
            Some(at) => self.pages.remove(at),
            None => Page {
                world: world.to_owned(),
                ..Page::default()
            },
        };
        drop_pages(&mut self.pages, MAX_PAGES - 1);
        self.pages.push(page);
        self.pages.last_mut().expect("the page just put there")
    }

    /// One has come to `world` on the day `today`.
    pub fn arrive(&mut self, world: &str, today: &str) {
        if !is_world(world) {
            return;
        }
        let page = self.open(world);
        if page.first.is_empty() {
            page.first = today.to_owned();
        }
        page.last = today.to_owned();
        page.visits = page.visits.saturating_add(1);
    }

    /// What `world` is called, and its owner. Whether that is news.
    pub fn call(&mut self, world: &str, name: &str, handle: &str) -> bool {
        let [name, handle] = [name, handle].map(shortened);
        let Some(page) = self.pages.iter_mut().find(|page| page.world == world) else {
            return false;
        };
        let mut is_news = false;
        for (own, told) in [(&mut page.name, name), (&mut page.handle, handle)] {
            if !told.is_empty() && *own != told {
                *own = told;
                is_news = true;
            }
        }
        is_news
    }

    /// `place` of `world` was found. Whether it is the first time.
    pub fn find(&mut self, world: &str, place: &str) -> bool {
        add(&mut self.open(world).places, place)
    }

    /// There are `left` places still to be found in `world`. Whether that is news.
    pub fn expect(&mut self, world: &str, left: u32) -> bool {
        let page = self.pages.iter_mut().find(|page| page.world == world);
        page.is_some_and(|page| std::mem::replace(&mut page.left, left) != left)
    }

    /// `game` of `world` was brought to its end. Whether it is the first time.
    pub fn win(&mut self, world: &str, game: &str) -> bool {
        add(&mut self.open(world).won, game)
    }

    /// One has met `who` in `world`. Whether nowhere before.
    pub fn meet(&mut self, world: &str, who: &str, today: &str) -> bool {
        add(&mut self.open(world).met, who);
        let is_new = self.knows(who).is_none();
        if is_new {
            self.met.push(Met {
                who: shortened(who),
                day: today.to_owned(),
                world: world.to_owned(),
                ..Met::default()
            });
        }
        is_new
    }

    /// Whether one has met `who`, and how it went.
    pub fn knows(&self, who: &str) -> Option<&Met> {
        self.met.iter().find(|met| met.who == who)
    }

    /// One of `who` was stroked, or was fed. Whether for the first time.
    pub fn be_kind(&mut self, who: &str, fed: bool) -> bool {
        let Some(met) = self.met.iter_mut().find(|met| met.who == who) else {
            return false;
        };
        let mark = if fed { &mut met.fed } else { &mut met.stroked };
        !std::mem::replace(mark, true)
    }

    /// A photo was taken in `world` at the second `now`: its number. The oldest goes for it
    /// where there are [`MAX_PHOTOS`].
    pub fn keep_photo(&mut self, world: &str, now: u32) -> u32 {
        let last = self.photos().max().unwrap_or_default();
        let number = now.max(last.saturating_add(1));
        self.open(world).photos.push(number);
        self.drop_photos();
        number
    }

    /// Lets go of one photo.
    pub fn let_go(&mut self, number: u32) {
        for page in &mut self.pages {
            page.photos.retain(|photo| *photo != number);
        }
    }

    /// Lets go of the oldest photos past [`MAX_PHOTOS`].
    fn drop_photos(&mut self) {
        let mut all: Vec<u32> = self.photos().collect();
        all.sort_unstable();
        all.truncate(all.len().saturating_sub(MAX_PHOTOS));
        for page in &mut self.pages {
            page.photos.retain(|photo| !all.contains(photo));
        }
    }

    /// Tears out the page of `world`: the photos that were on it. Who was met there
    /// stays known.
    pub fn forget(&mut self, world: &str) -> Vec<u32> {
        let Some(at) = self.pages.iter().position(|page| page.world == world) else {
            return Vec::new();
        };
        self.pages.remove(at).photos
    }

    /// Every photo kept, by its number.
    pub fn photos(&self) -> impl Iterator<Item = u32> + '_ {
        self.pages.iter().flat_map(|page| &page.photos).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &str = "did:plc:world";
    const V: &str = "did:plc:other";

    fn read(json: serde_json::Value) -> Journal {
        serde_json::from_value(json).expect("a journal is read whatever it holds")
    }

    /// What is written is read back, and once only.
    #[test]
    fn what_is_written_is_read_back() {
        let mut journal = Journal::default();
        journal.arrive(W, "2027-01-02");
        assert!(journal.call(W, "Crow Harbour\nsecond line", "crow.example"));
        assert!(!journal.call(W, "Crow Harbour", ""), "that is no news");
        assert!(journal.find(W, "The Three Piles"));
        assert!(!journal.find(W, "The Three Piles"), "found already");
        assert!(journal.expect(W, 2) && !journal.expect(W, 2));
        assert!(journal.meet(W, "red fox", "2027-01-02"));
        journal.arrive(V, "2027-01-03");
        assert!(!journal.meet(V, "red fox", "2027-01-03"), "known already");
        assert!(journal.be_kind("red fox", false));
        assert!(!journal.be_kind("red fox", false));
        assert!(!journal.be_kind("cow", true), "nobody one has met");
        assert!(journal.win(V, "Lanterns"));
        assert_eq!(journal.keep_photo(W, 1_798_000_000), 1_798_000_000);

        let back = read(serde_json::to_value(&journal).unwrap());
        assert_eq!(back, journal);
        let page = back.page(W).unwrap();
        assert_eq!(page.name, "Crow Harbour");
        assert_eq!((page.visits, page.left), (1, 2));
        assert_eq!(back.page(V).unwrap().met, ["red fox"]);
        let fox = back.knows("red fox").unwrap();
        assert_eq!((fox.world.as_str(), fox.stroked, fox.fed), (W, true, false));
        assert_eq!(back.pages.last().unwrap().world, W, "written on last");
    }

    /// What cannot be used goes alone, a world has one page, and lists hold each name
    /// once.
    #[test]
    fn a_slot_is_read_leniently() {
        let journal = read(serde_json::json!({
            "pages": [
                {"world": W, "places": ["a", 5, "a", "", "b"], "visits": 2, "last": "2027-01-01",
                 "name": "Old", "left": 4},
                {"world": "", "places": ["c"]},
                "no page",
                {"world": V, "visits": -3, "photos": [1, "x", 2.5, 7]},
                {"world": W, "places": ["d"], "visits": 1, "last": "2027-01-05", "name": "New"},
            ],
            "met": [{"who": "cow"}, {"who": ""}, {"who": "cow", "fed": true}, 3],
            "a later build's": {},
        }));
        assert_eq!(journal.pages.len(), 2);
        let page = journal.page(W).unwrap();
        assert_eq!(page.places, ["a", "b", "d"]);
        assert_eq!((page.visits, page.left), (2, 0));
        assert_eq!(
            (page.name.as_str(), page.last.as_str()),
            ("New", "2027-01-05")
        );
        let other = journal.page(V).unwrap();
        assert_eq!((other.visits, &other.photos[..]), (0, &[1, 7][..]));
        assert_eq!(journal.met.len(), 1);
        assert!(journal.met[0].fed);
        for nothing in [
            serde_json::json!(null),
            serde_json::json!([1]),
            serde_json::json!({"pages": 5}),
        ] {
            assert!(read(nothing).is_empty());
        }
    }

    /// Two sessions of one account write into one slot, and neither loses a page to the
    /// other.
    #[test]
    fn two_sessions_keep_what_both_have() {
        let mut first = Journal::default();
        first.arrive(W, "2027-01-02");
        first.find(W, "a");
        let base = first.clone();
        let mut second = first.clone();
        first.meet(W, "cow", "2027-01-02");
        second.arrive(V, "2027-01-03");
        second.find(W, "b");
        for (one, other) in [(&first, &second), (&second, &first)] {
            let both = Journal::merged(&base, one, other);
            let mut places = both.page(W).unwrap().places.clone();
            places.sort();
            assert_eq!(places, ["a", "b"]);
            assert!(both.page(V).is_some() && both.knows("cow").is_some());
            assert_eq!(
                Journal::merged(&both, &both, &both),
                both,
                "written twice, the same"
            );
        }
    }

    /// A page torn out stays out, with its photos, whoever else has it open; one that was
    /// begun anew is kept, and so is what is written elsewhere on the one that went.
    #[test]
    fn a_page_torn_out_stays_out() {
        let mut base = Journal::default();
        base.arrive(W, "2027-01-02");
        base.find(W, "a");
        base.keep_photo(W, 7);
        base.meet(W, "cow", "2027-01-02");
        base.arrive(V, "2027-01-02");
        base.keep_photo(V, 8);
        let (mut one, mut other) = (base.clone(), base.clone());
        assert_eq!(one.forget(W), [7]);
        let slot = Journal::merged(&base, &base, &one);
        assert!(slot.page(W).is_none() && slot.page(V).is_some());
        assert!(slot.knows("cow").is_some(), "one does not forget a cow");
        // The other session has the page still, and writes of something else.
        other.find(V, "c");
        let seen = Journal::merged(&base, &slot, &other);
        assert!(seen.page(W).is_none());
        assert_eq!(seen.photos().collect::<Vec<_>>(), [8]);
        // Or it writes on that very page.
        other.find(W, "b");
        let seen = Journal::merged(&base, &slot, &other);
        let page = seen.page(W).expect("a page begun anew");
        assert_eq!((&page.places[..], page.visits), (&["b".to_owned()][..], 1));
        assert!(page.photos.is_empty());
        // And the first session, which tore it out, keeps what is there now.
        let back = Journal::merged(&slot, &seen, &slot);
        assert_eq!(back.page(W), Some(page));
    }

    /// Of more worlds than there are pages for the one goes that one was in the longest
    /// ago, whichever session knows it.
    #[test]
    fn the_longest_ago_goes_first() {
        let day = |k: usize| format!("2026-{:02}-{:02}", 1 + k / 28, 1 + k % 28);
        let mut stored = Journal::default();
        let mut live = Journal::default();
        for k in 0..MAX_PAGES {
            live.arrive(&format!("did:plc:old{k}"), &day(k));
        }
        stored.arrive(W, "2027-01-02");
        let both = Journal::merged(&Journal::default(), &stored, &live);
        assert_eq!(both.pages.len(), MAX_PAGES);
        assert!(both.page(W).is_some() && both.page("did:plc:old0").is_none());
    }

    /// A journal stays as large as a browser has room for.
    #[test]
    fn the_oldest_makes_room() {
        let mut journal = Journal::default();
        for k in 0..MAX_PAGES + 5 {
            journal.arrive(&format!("did:plc:{k}"), "2027-01-02");
        }
        assert_eq!(journal.pages.len(), MAX_PAGES);
        assert!(journal.page("did:plc:4").is_none() && journal.page("did:plc:5").is_some());
        for k in 0..MAX_PHOTOS as u32 + 3 {
            journal.keep_photo(W, 100 + k);
        }
        assert_eq!(journal.photos().count(), MAX_PHOTOS);
        assert_eq!(journal.photos().min(), Some(103), "the oldest three went");
        // Two in one second are two.
        let a = journal.keep_photo(W, 5000);
        let b = journal.keep_photo(V, 5000);
        assert_eq!((a, b), (5000, 5001));
        for k in 0..MAX_ON_PAGE + 9 {
            journal.find(W, &format!("place {k}"));
        }
        assert_eq!(journal.page(W).unwrap().places.len(), MAX_ON_PAGE);
        let long = "x".repeat(500);
        journal.win(W, &long);
        assert_eq!(journal.page(W).unwrap().won[0].len(), MAX_NAME_CHARS);
        let full = serde_json::to_string(&journal).unwrap().len();
        assert!(full < 400_000, "{full} bytes");
    }
}
