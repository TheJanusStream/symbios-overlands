//! Drawing with less: fewer coats for a drawing, fewer rings for a sweep.
//!
//! A coat costs a draw and a ring costs triangles, whether anybody sees them
//! or not. Every craft binds her drawings by the same rule.

use crate::catalogue::items::util::bind_tight;
use crate::pds::generator::{Generator, GeneratorKind};
use crate::pds::texture::{SovereignMaterialSettings, SovereignTextureConfig};

use super::Work;

/// A sweep drawn with `rings` of them from one station to the next, where its
/// stations stand close enough together to need no more.
pub(crate) fn coarse(mut part: Generator, rings: u32) -> Generator {
    if let GeneratorKind::Spine {
        samples_per_segment,
        ..
    } = &mut part.kind
    {
        *samples_per_segment = rings;
    }
    part
}

/// How unlike two coats may be and still be painted from one pot.
const NEAR: f32 = 0.30;

/// [`bound`](super::bound), in no more than `most` coats if that can be done unseen: the
/// two that are most alike become one, by what is painted with them, until
/// there are few enough or none are alike. A coat costs a draw in each part
/// it is in, and what a craft is loaded with brings a new one with every jug.
pub(crate) fn thrift(works: &[Work], most: usize) -> Vec<Generator> {
    let drawn = works.iter().filter(|w| !w.is_empty());
    let mut parts: Vec<Generator> = drawn.map(Work::here).collect();
    let mut pots: Vec<(SovereignMaterialSettings, usize)> = Vec::new();
    for part in &parts {
        let GeneratorKind::Shape {
            materials,
            grammar_source,
            ..
        } = &part.kind
        else {
            continue;
        };
        let mut slots: Vec<_> = materials.iter().collect();
        slots.sort_by_key(|(slot, _)| slot.as_str());
        for (slot, coat) in slots {
            let used = grammar_source.matches(&format!("Mat(\"{slot}\")")).count();
            match pots.iter_mut().find(|(known, _)| known == coat) {
                Some(pot) => pot.1 += used,
                None => pots.push((coat.clone(), used)),
            }
        }
    }
    let plain = |m: &SovereignMaterialSettings| {
        m.emission_strength.0 == 0.0 && m.texture == SovereignTextureConfig::None
    };
    // By what an eye makes of it: dark colours further apart than they are
    // written, a sheen less than a colour.
    let apart = |a: &SovereignMaterialSettings, b: &SovereignMaterialSettings| {
        let rgb: f32 = (0..3)
            .map(|i| (a.base_color.0[i].sqrt() - b.base_color.0[i].sqrt()).powi(2))
            .sum();
        let sheen = 0.25 * (a.roughness.0 - b.roughness.0);
        let metal = 0.35 * (a.metallic.0 - b.metallic.0);
        (rgb + sheen * sheen + metal * metal).sqrt()
    };
    while pots.len() > most {
        let mut best: Option<(f32, usize, usize)> = None;
        for i in 0..pots.len() {
            for j in 0..pots.len() {
                let ((a, n), (b, m)) = (&pots[i], &pots[j]);
                let lesser = i != j && (n < m || (n == m && i > j));
                if !lesser || !plain(a) || !plain(b) {
                    continue;
                }
                let far = apart(a, b);
                // A little of it may change more than a lot of it, but a white
                // that turns brown is seen however little there is.
                let cost = far * far * (*n as f32).powf(0.35);
                if far < NEAR && best.is_none_or(|(least, ..)| cost < least) {
                    best = Some((cost, i, j));
                }
            }
        }
        let Some((_, i, j)) = best else { break };
        let (from, into) = (pots[i].0.clone(), pots[j].0.clone());
        pots[j].1 += pots[i].1;
        pots.remove(i);
        for part in &mut parts {
            if let GeneratorKind::Shape { materials, .. } = &mut part.kind {
                for coat in materials.values_mut().filter(|coat| **coat == from) {
                    *coat = into.clone();
                }
            }
        }
    }
    for part in &mut parts {
        one_name_a_coat(part);
    }
    bind_tight(parts)
}

/// A drawing whose coats of one paint go by one name. A book gives each coat
/// one name by itself, but a drawing that goes alone is not bound into a book,
/// and there the same paint under two names is two draws.
fn one_name_a_coat(part: &mut Generator) {
    let GeneratorKind::Shape {
        materials,
        grammar_source,
        ..
    } = &mut part.kind
    else {
        return;
    };
    let mut slots: Vec<String> = materials.keys().cloned().collect();
    slots.sort();
    for i in (1..slots.len()).rev() {
        let twin = (0..i).find(|&j| materials[&slots[j]] == materials[&slots[i]]);
        if let Some(j) = twin {
            let [from, into] = [i, j].map(|n| format!("Mat(\"{}\")", slots[n]));
            *grammar_source = grammar_source.replace(&from, &into);
            materials.remove(&slots[i]);
        }
    }
}
