//! The rolls a window has shown, and every change made to them.
//!
//! It is a row of pages with one of them open. What is new - a roll, or a
//! page with one of its candidates changed - goes in right after the open
//! page, and the pages that were after it stay after that: Back always leads
//! to what was there a moment ago, and nothing anybody saw is dropped.

/// The candidates of a roll, and which of them is picked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Page<M> {
    pub tiles: Vec<M>,
    pub picked: usize,
    /// Those there was no room for since fewer are shown at a time: they are
    /// the first to come back.
    aside: Vec<M>,
    /// All of them were rolled to be like one.
    alike: bool,
    /// The roll it belongs to: the pages of one that follow each other are
    /// the changes made to it.
    roll: u32,
}

impl<M> Page<M> {
    /// The picked candidate.
    pub fn made(&self) -> &M {
        &self.tiles[self.picked]
    }

    /// Whether all of them were rolled to be like one.
    pub fn is_alike(&self) -> bool {
        self.alike
    }
}

/// The pages, one of them open. There is always one.
#[derive(Clone, Debug)]
pub(crate) struct Rolls<M> {
    pages: Vec<Page<M>>,
    at: usize,
    rolled: u32,
    /// The change still being made to the open page, by the name of what is
    /// changed: a slider under the pointer. Its steps are one page.
    under_way: Option<&'static str>,
}

impl<M: Clone + PartialEq> Rolls<M> {
    /// Begin with `tiles`, the first of them picked.
    pub fn new(tiles: Vec<M>) -> Self {
        debug_assert!(!tiles.is_empty());
        Self {
            pages: vec![Page {
                tiles,
                picked: 0,
                aside: Vec::new(),
                alike: false,
                roll: 0,
            }],
            at: 0,
            rolled: 0,
            under_way: None,
        }
    }

    pub fn open(&self) -> &Page<M> {
        &self.pages[self.at]
    }

    fn insert(&mut self, page: Page<M>) {
        self.at += 1;
        self.pages.insert(self.at, page);
        self.under_way = None;
    }

    /// A new roll, its first candidate picked. `alike`: all of them are like
    /// one that was picked before.
    pub fn roll(&mut self, tiles: Vec<M>, alike: bool) {
        debug_assert!(!tiles.is_empty());
        self.rolled += 1;
        self.insert(Page {
            tiles,
            picked: 0,
            aside: Vec::new(),
            alike,
            roll: self.rolled,
        });
    }

    /// Have the open page show `count` candidates, the picked one always
    /// among them. No step back leads over it, as nothing is lost by it: what
    /// there is no room for is laid aside, and comes back before `more` is
    /// asked for what is missing then - round the page's candidates, with
    /// whether they are alike, and how many. Whether anything moved.
    pub fn show(&mut self, count: usize, more: impl FnOnce(&Page<M>, usize) -> Vec<M>) -> bool {
        let page = &mut self.pages[self.at];
        if page.tiles.len() == count || count == 0 {
            return false;
        }
        if page.tiles.len() > count {
            if page.picked >= count {
                page.tiles.swap(page.picked, count - 1);
                page.picked = count - 1;
            }
            let over = page.tiles.split_off(count);
            page.aside.splice(0..0, over);
            return true;
        }
        let missing = count - page.tiles.len();
        let back = missing.min(page.aside.len());
        page.tiles.extend(page.aside.drain(..back));
        if back < missing {
            let rolled = more(page, missing - back);
            page.tiles.extend(rolled);
        }
        true
    }

    /// The picked candidate becomes `made`.
    pub fn change(&mut self, made: M) {
        if *self.open().made() == made {
            return;
        }
        let mut page = self.open().clone();
        page.tiles[page.picked] = made;
        self.insert(page);
    }

    /// The picked candidate becomes `made` for now, while `what` is moved:
    /// every step of it is the same one change, until [`Self::settle`].
    pub fn change_on(&mut self, what: &'static str, made: M) {
        if self.under_way == Some(what) {
            let page = &mut self.pages[self.at];
            page.tiles[page.picked] = made;
        } else if *self.open().made() != made {
            self.change(made);
            self.under_way = Some(what);
        }
    }

    /// What was moved is let go of.
    pub fn settle(&mut self) {
        self.under_way = None;
    }

    /// Whether something is being moved.
    pub fn is_moving(&self) -> bool {
        self.under_way.is_some()
    }

    pub fn pick(&mut self, tile: usize) {
        self.under_way = None;
        let page = &mut self.pages[self.at];
        page.picked = tile.min(page.tiles.len() - 1);
    }

    pub fn has_back(&self) -> bool {
        self.at > 0
    }

    pub fn has_forward(&self) -> bool {
        self.at + 1 < self.pages.len()
    }

    pub fn back(&mut self) {
        self.go(self.at.saturating_sub(1));
    }

    pub fn forward(&mut self) {
        self.go(self.at + 1);
    }

    /// Open the page `at`.
    pub fn go(&mut self, at: usize) {
        self.under_way = None;
        self.at = at.min(self.pages.len() - 1);
    }

    /// The page that shows `made`, the open one before any other.
    pub fn find(&self, made: &M) -> Option<(usize, usize)> {
        let on = |at: usize| Some((at, self.pages[at].tiles.iter().position(|m| m == made)?));
        on(self.at).or_else(|| (0..self.pages.len()).rev().find_map(on))
    }

    /// The rolls in their order, each by the page it was left on: that page's
    /// place, the page, and whether it is the open one's roll. What stands in
    /// the strip.
    pub fn strip(&self) -> Vec<(usize, &Page<M>, bool)> {
        let mut strip: Vec<(usize, &Page<M>, bool)> = Vec::new();
        for (at, page) in self.pages.iter().enumerate() {
            let is_open = at == self.at;
            match strip.last_mut() {
                // Changes to one roll share a place; the open page is shown
                // for its own, and the last one for another.
                Some((_, last, open)) if last.roll == page.roll => {
                    if is_open || !*open {
                        let was_open = *open;
                        *strip.last_mut().expect("just met") = (at, page, is_open || was_open);
                    }
                }
                _ => strip.push((at, page, is_open)),
            }
        }
        strip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picked(rolls: &Rolls<u32>) -> u32 {
        *rolls.open().made()
    }

    /// Back leads to what was there a moment ago, whatever was done, and all
    /// of it can be walked to again.
    #[test]
    fn nothing_seen_is_lost() {
        let mut rolls = Rolls::new(vec![1, 2, 3]);
        rolls.pick(1);
        rolls.roll(vec![4, 5, 6], false);
        rolls.change(40);
        rolls.back();
        assert_eq!(picked(&rolls), 4);
        rolls.back();
        assert_eq!(picked(&rolls), 2, "and its pick is as it was");
        assert!(!rolls.has_back());
        // A roll in the middle keeps what came after.
        rolls.roll(vec![7, 8, 9], false);
        rolls.back();
        assert_eq!(picked(&rolls), 2);
        let mut seen = vec![picked(&rolls)];
        while rolls.has_forward() {
            rolls.forward();
            seen.push(picked(&rolls));
        }
        assert_eq!(seen, [2, 7, 4, 40]);
        assert_eq!(rolls.find(&5), Some((3, 1)), "the page it was seen on last");
        assert_eq!(rolls.find(&50), None);
    }

    /// A slider under the pointer is one change however far it goes, and the
    /// next one is another.
    #[test]
    fn a_drag_is_one_step_back() {
        let mut rolls = Rolls::new(vec![1, 2]);
        for step in 10..20 {
            rolls.change_on("settled", step);
        }
        assert!(rolls.is_moving());
        rolls.settle();
        rolls.change_on("settled", 30);
        rolls.back();
        assert_eq!(picked(&rolls), 19);
        rolls.back();
        assert_eq!(picked(&rolls), 1);
        rolls.change(1);
        assert!(!rolls.has_back(), "no change is no step");
    }

    /// Fewer at a time keep the picked one, and nothing is lost by it: what
    /// was laid aside comes back before anything new is rolled.
    #[test]
    fn fewer_and_more_at_a_time() {
        let none = |_: &Page<u32>, _: usize| -> Vec<u32> { panic!("nothing is missing") };
        let mut rolls = Rolls::new(vec![1, 2, 3, 4, 5, 6]);
        rolls.pick(4);
        assert!(rolls.show(4, none));
        assert_eq!(rolls.open().tiles, [1, 2, 3, 5]);
        assert_eq!(picked(&rolls), 5);
        assert!(!rolls.show(4, none), "as it is");
        assert!(!rolls.has_back(), "it is no step");
        assert!(rolls.show(6, none));
        assert_eq!(rolls.open().tiles, [1, 2, 3, 5, 4, 6]);
        rolls.show(4, none);
        let new = |page: &Page<u32>, count: usize| {
            assert_eq!((page.tiles.len(), page.is_alike(), count), (6, false, 3));
            vec![7, 8, 9]
        };
        assert!(rolls.show(9, new));
        assert_eq!(rolls.open().tiles, [1, 2, 3, 5, 4, 6, 7, 8, 9]);
        assert_eq!(picked(&rolls), 5);
        // A change of the picked one keeps what is aside with it.
        rolls.show(4, none);
        rolls.change(50);
        rolls.show(6, none);
        assert_eq!(rolls.open().tiles, [1, 2, 3, 50, 4, 6]);
        rolls.roll(vec![10, 11, 12, 13], true);
        assert!(rolls.open().is_alike());
        rolls.back();
        assert_eq!(rolls.open().tiles.len(), 6, "each page has its own");
    }

    #[test]
    fn the_strip_has_a_place_for_each_roll() {
        let mut rolls = Rolls::new(vec![1, 2]);
        rolls.change(10);
        rolls.roll(vec![3, 4], false);
        rolls.change(30);
        rolls.change(31);
        let shown = |rolls: &Rolls<u32>| {
            let strip = rolls.strip();
            strip
                .iter()
                .map(|(_, page, open)| (*page.made(), *open))
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(&rolls), [(10, false), (31, true)]);
        rolls.back();
        assert_eq!(shown(&rolls), [(10, false), (30, true)]);
        rolls.go(0);
        assert_eq!(shown(&rolls), [(1, true), (31, false)]);
    }
}
