//! Drawing a paper: each rule gets `count` of the questions that meet it, no question twice.

use std::collections::{HashMap, HashSet};

use super::{BlueprintRule, Difficulty, meets_rule};

/// An approved question as a paper may draw it: the version, with what the rules look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawCandidate {
    /// The question.
    pub question_id: String,
    /// The approved version.
    pub version_id: String,
    /// Its number.
    pub version: i32,
    /// Its tags, normalised.
    pub tags: Vec<String>,
    /// Its difficulty.
    pub difficulty: Difficulty,
    /// Its marks.
    pub marks: i32,
}

/// A rule that found fewer questions than it asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortfall {
    /// The rule's place in the blueprint, from 0.
    pub rule: usize,
    /// How many it asked for.
    pub wanted: i64,
    /// How many it got.
    pub found: usize,
}

/// A small deterministic generator (mulberry32) over a hash of the seed text (FNV-1a), as the legacy
/// wrote it, on 32-bit words.
struct Seeded(u32);

impl Seeded {
    fn new(seed: &str) -> Self {
        let mut hash: u32 = 0x811c_9dc5;
        for character in seed.chars() {
            hash ^= u32::from(character);
            hash = hash.wrapping_mul(0x0100_0193);
        }
        Self(hash)
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let state = self.0;
        let mut mixed = (state ^ (state >> 15)).wrapping_mul(state | 1);
        mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 0x3d));
        f64::from(mixed ^ (mixed >> 14)) / 4_294_967_296.0
    }
}

struct Matching {
    candidates: Vec<Vec<usize>>,
    holder: HashMap<usize, usize>,
    held: Vec<HashSet<usize>>,
}

impl Matching {
    fn take(&mut self, rule: usize, visited: &mut HashSet<usize>) -> bool {
        let options = self.candidates.get(rule).cloned().unwrap_or_default();
        for candidate in &options {
            if self.holder.contains_key(candidate) {
                continue;
            }
            self.assign(rule, *candidate);
            return true;
        }
        for candidate in &options {
            let Some(&other) = self.holder.get(candidate) else {
                continue;
            };
            if other == rule || visited.contains(&other) {
                continue;
            }
            visited.insert(other);
            if !self.take(other, visited) {
                continue;
            }
            if let Some(set) = self.held.get_mut(other) {
                set.remove(candidate);
            }
            self.assign(rule, *candidate);
            return true;
        }
        false
    }

    fn assign(&mut self, rule: usize, candidate: usize) {
        self.holder.insert(candidate, rule);
        if let Some(set) = self.held.get_mut(rule) {
            set.insert(candidate);
        }
    }
}

/// What a draw picked, rule by rule, and the rules it could not satisfy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The questions picked, in the order of the rules and, within a rule, as the seed shuffled them.
    pub picked: Vec<DrawCandidate>,
    /// The rules that found fewer questions than they asked for.
    pub shortfalls: Vec<Shortfall>,
}

/// Draws a paper. The pool is put in a fixed order and each rule's candidates are shuffled by the
/// seed, so the same seed over the same bank always gives the same paper, whatever order the
/// database answered in. A question wanted by two rules goes where it is needed: a rule that would
/// be left short takes it from one that has another to use, so a paper that can be drawn is never
/// refused by bad luck.
///
/// # Differs from the legacy
///
/// The pool is ordered by question id as bytes; the legacy used `localeCompare`, which orders the
/// hexadecimal ids of this database the same way.
///
/// ```
/// use domain_academic::questions::{BlueprintRule, Difficulty, DrawCandidate, draw_paper};
///
/// let pool = vec![DrawCandidate {
///     question_id: "q1".into(), version_id: "v1".into(), version: 1,
///     tags: vec!["algebra".into()], difficulty: Difficulty::Easy, marks: 2,
/// }];
/// let rule = BlueprintRule { tag: None, difficulty: None, count: 2 };
/// let drawn = draw_paper(&pool, &[rule], "seed");
/// assert_eq!(drawn.picked.len(), 1);
/// assert_eq!(drawn.shortfalls[0].found, 1);
/// ```
#[must_use]
pub fn draw_paper(pool: &[DrawCandidate], rules: &[BlueprintRule], seed: &str) -> Drawn {
    let mut random = Seeded::new(seed);
    let mut ordered: Vec<&DrawCandidate> = pool.iter().collect();
    ordered.sort_by(|a, b| a.question_id.cmp(&b.question_id));

    let candidates: Vec<Vec<usize>> = rules
        .iter()
        .map(|rule| {
            let mut matching: Vec<usize> = ordered
                .iter()
                .enumerate()
                .filter(|(_, candidate)| meets_rule(&candidate.tags, candidate.difficulty, rule))
                .map(|(index, _)| index)
                .collect();
            for i in (1..matching.len()).rev() {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    clippy::cast_precision_loss
                )]
                let j = (random.next() * (i + 1) as f64).floor() as usize;
                matching.swap(i, j);
            }
            matching
        })
        .collect();

    let mut matching = Matching {
        held: vec![HashSet::new(); rules.len()],
        candidates,
        holder: HashMap::new(),
    };
    for (index, rule) in rules.iter().enumerate() {
        for _ in 0..rule.count.max(0) {
            matching.take(index, &mut HashSet::from([index]));
        }
    }

    let mut picked = Vec::new();
    let mut shortfalls = Vec::new();
    for (index, (options, rule)) in matching.candidates.iter().zip(rules).enumerate() {
        let held = matching.held.get(index);
        picked.extend(
            options
                .iter()
                .filter(|candidate| held.is_some_and(|set| set.contains(candidate)))
                .filter_map(|candidate| ordered.get(*candidate).copied().cloned()),
        );
        let found = held.map_or(0, HashSet::len);
        if i64::try_from(found).unwrap_or(i64::MAX) < rule.count {
            shortfalls.push(Shortfall {
                rule: index,
                wanted: rule.count,
                found,
            });
        }
    }
    Drawn { picked, shortfalls }
}
