//! Places entities on a canvas tiled by a regular polygon.
//!
//! The entity with the most connections (first declared wins ties) gives the
//! polygon: N connections -> N sides, with a minimum of 3. Entities sit at
//! tile centers. An arrow leaves the center of an entity and crosses the
//! midpoint of a tile side, so neighbours are placed `2 * apothem` away in
//! the direction of a side midpoint.
//!
//! The size of the tile follows the Fibonacci sequence: the diameter of the
//! polygon (of its circumscribed circle) is `DIAMETER_UNIT * fibonacci(sides)`.
//! The diameter grows when needed so that the largest entity never overlaps
//! its neighbours.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::parser::Document;
use crate::{Arrow, BaseTile, Layout, ParseError, PlacedEntity, Point, Square};

const MIN_ENTITY_SIDE: f64 = 60.0;
const PADDING: f64 = 10.0;
const ATTRIBUTE_SIDE: f64 = 20.0;
const ATTRIBUTE_GAP: f64 = 10.0;
const TILE_GAP: f64 = 40.0;
/// Diameter of the base tile per Fibonacci step.
pub const DIAMETER_UNIT: f64 = 100.0;

/// Fibonacci number `n` where `fibonacci(1) == fibonacci(2) == 1`.
/// Saturates instead of overflowing.
pub fn fibonacci(n: usize) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a.saturating_add(b));
    }
    a
}

#[derive(Clone, Copy)]
struct Slot {
    x: f64,
    y: f64,
    /// Angle in degrees of the first side midpoint of this tile.
    offset: f64,
}

struct Placer {
    distance: f64,
    sides: usize,
    slots: Vec<Option<Slot>>,
    occupied: HashSet<(i64, i64)>,
}

impl Placer {
    fn key(&self, x: f64, y: f64) -> (i64, i64) {
        ((x / self.distance * 1000.0).round() as i64, (y / self.distance * 1000.0).round() as i64)
    }

    fn step(&self) -> f64 {
        360.0 / self.sides as f64
    }

    /// Slot of the adjacent tile through side `k`. A neighbour's side must
    /// point back at us, which for odd polygons needs a half turn.
    fn adjacent(&self, from: Slot, k: usize) -> Slot {
        let angle = (from.offset + k as f64 * self.step()).to_radians();
        let offset = if self.sides % 2 == 1 { from.offset + 180.0 } else { from.offset };
        Slot {
            x: from.x + self.distance * angle.cos(),
            y: from.y + self.distance * angle.sin(),
            offset,
        }
    }

    fn is_free(&self, s: Slot) -> bool {
        !self.occupied.contains(&self.key(s.x, s.y))
    }

    fn place(&mut self, entity: usize, slot: Slot) {
        self.occupied.insert(self.key(slot.x, slot.y));
        self.slots[entity] = Some(slot);
    }

    /// Closest free tile reachable by walking through side midpoints.
    fn nearest_free(&self, from: Slot) -> Slot {
        let mut visited = HashSet::from([self.key(from.x, from.y)]);
        let mut queue = VecDeque::from([from]);
        while let Some(current) = queue.pop_front() {
            for k in 0..self.sides {
                let next = self.adjacent(current, k);
                if self.is_free(next) {
                    return next;
                }
                if visited.insert(self.key(next.x, next.y)) {
                    queue.push_back(next);
                }
            }
        }
        unreachable!("the tile lattice is unbounded")
    }
}

fn attribute_columns(count: usize) -> usize {
    (count as f64).sqrt().ceil() as usize
}

fn entity_side(attributes: usize) -> f64 {
    if attributes == 0 {
        return MIN_ENTITY_SIDE;
    }
    let cols = attribute_columns(attributes) as f64;
    let inner = cols * ATTRIBUTE_SIDE + (cols - 1.0) * ATTRIBUTE_GAP;
    (inner + 2.0 * PADDING).max(MIN_ENTITY_SIDE)
}

fn attribute_squares(center: Point, count: usize) -> Vec<Square> {
    if count == 0 {
        return Vec::new();
    }
    let cols = attribute_columns(count);
    let rows = count.div_ceil(cols);
    let pitch = ATTRIBUTE_SIDE + ATTRIBUTE_GAP;
    let width = cols as f64 * ATTRIBUTE_SIDE + (cols - 1) as f64 * ATTRIBUTE_GAP;
    let height = rows as f64 * ATTRIBUTE_SIDE + (rows - 1) as f64 * ATTRIBUTE_GAP;
    (0..count)
        .map(|i| {
            let (row, col) = (i / cols, i % cols);
            Square {
                center: Point {
                    x: center.x - width / 2.0 + ATTRIBUTE_SIDE / 2.0 + col as f64 * pitch,
                    y: center.y + height / 2.0 - ATTRIBUTE_SIDE / 2.0 - row as f64 * pitch,
                },
                side: ATTRIBUTE_SIDE,
            }
        })
        .collect()
}

pub fn build(doc: &Document) -> Result<Layout, ParseError> {
    let count = doc.entities.len();
    if count == 0 {
        return Err(ParseError("no entities declared".into()));
    }
    let index: HashMap<&str, usize> =
        doc.entities.iter().enumerate().map(|(i, e)| (e.name.as_str(), i)).collect();

    // A connection is one relationship touching the entity.
    let mut degree = vec![0usize; count];
    let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); count];
    for r in &doc.relationships {
        let (from, to) = (index[r.from.as_str()], index[r.to.as_str()]);
        degree[from] += 1;
        if from != to {
            degree[to] += 1;
            if !neighbors[from].contains(&to) {
                neighbors[from].push(to);
            }
            if !neighbors[to].contains(&from) {
                neighbors[to].push(from);
            }
        }
    }

    // First declared wins ties because only a strictly greater degree replaces it.
    let mut hub = 0;
    for i in 1..count {
        if degree[i] > degree[hub] {
            hub = i;
        }
    }
    let sides = degree[hub].max(3);

    let sizes: Vec<f64> = doc.entities.iter().map(|e| entity_side(e.attributes.len())).collect();
    let min_distance = sizes.iter().cloned().fold(0.0, f64::max) + TILE_GAP;
    // Neighbouring tile centers are `2 * apothem = diameter * cos(pi / sides)` apart.
    let side_factor = (std::f64::consts::PI / sides as f64).cos();
    let diameter = (DIAMETER_UNIT * fibonacci(sides) as f64).max(min_distance / side_factor);
    let distance = diameter * side_factor;

    let mut placer = Placer { distance, sides, slots: vec![None; count], occupied: HashSet::new() };
    let hub_slot = Slot { x: 0.0, y: 0.0, offset: if sides % 2 == 1 { 90.0 } else { 0.0 } };
    placer.place(hub, hub_slot);

    let mut queue = VecDeque::from([hub]);
    loop {
        while let Some(current) = queue.pop_front() {
            let from = placer.slots[current].expect("queued entities are placed");
            for &next in &neighbors[current] {
                if placer.slots[next].is_some() {
                    continue;
                }
                let slot = (0..sides)
                    .map(|k| placer.adjacent(from, k))
                    .find(|s| placer.is_free(*s))
                    .unwrap_or_else(|| placer.nearest_free(from));
                placer.place(next, slot);
                queue.push_back(next);
            }
        }
        // Entities not connected to the hub get the closest free tile.
        match (0..count).find(|i| placer.slots[*i].is_none()) {
            Some(i) => {
                let slot = placer.nearest_free(hub_slot);
                placer.place(i, slot);
                queue.push_back(i);
            }
            None => break,
        }
    }

    let center = |i: usize| {
        let s = placer.slots[i].expect("all entities are placed");
        Point { x: s.x, y: s.y }
    };

    let entities = doc
        .entities
        .iter()
        .enumerate()
        .map(|(i, e)| PlacedEntity {
            name: e.name.clone(),
            square: Square { center: center(i), side: sizes[i] },
            attributes: attribute_squares(center(i), e.attributes.len()),
        })
        .collect();

    let arrow = |from: usize, to: usize| {
        let (a, b) = (center(from), center(to));
        Arrow {
            from: doc.entities[from].name.clone(),
            to: doc.entities[to].name.clone(),
            start: a,
            direction_deg: (b.y - a.y).atan2(b.x - a.x).to_degrees().rem_euclid(360.0),
        }
    };
    let mut arrows = Vec::new();
    for r in &doc.relationships {
        let (from, to) = (index[r.from.as_str()], index[r.to.as_str()]);
        arrows.push(arrow(from, to));
        if r.is_both_ways() {
            arrows.push(arrow(to, from));
        }
    }

    Ok(Layout {
        base_tile: BaseTile { hub: doc.entities[hub].name.clone(), sides, diameter },
        entities,
        arrows,
    })
}
