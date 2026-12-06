//! The entity with the most connections decides the base tile polygon.
//! A hub with N connections gives an N-sided regular polygon. Arrows leave
//! the center of an entity and cross the midpoint of a polygon side, so
//! consecutive arrows of the hub are 360/N degrees apart.

use ruml::{Arrow, Layout, PlacedEntity, Point, Rect, Square, layout_source};

const EPS: f64 = 1e-6;

fn entity<'a>(layout: &'a Layout, name: &str) -> &'a PlacedEntity {
    layout
        .entities
        .iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("entity {name} not placed"))
}

fn arrows_from<'a>(layout: &'a Layout, name: &str) -> Vec<&'a Arrow> {
    layout.arrows.iter().filter(|a| a.from == name).collect()
}

fn contains(outer: &Square, inner: &Rect) -> bool {
    let o = outer.side / 2.0;
    let (w, h) = (inner.width / 2.0, inner.height / 2.0);
    (inner.center.x - w) >= (outer.center.x - o) - EPS
        && (inner.center.x + w) <= (outer.center.x + o) + EPS
        && (inner.center.y - h) >= (outer.center.y - o) - EPS
        && (inner.center.y + h) <= (outer.center.y + o) + EPS
}

fn angle_deg(from: Point, to: Point) -> f64 {
    (to.y - from.y).atan2(to.x - from.x).to_degrees().rem_euclid(360.0)
}

fn distance(a: Point, b: Point) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[test]
fn hub_with_three_connections_selects_triangle() {
    let src = include_str!("assets/scenario_a.ruml");
    let layout = layout_source(src).expect("scenario_a parses");

    assert_eq!(layout.base_tile.hub, "Foo");
    assert_eq!(layout.base_tile.sides, 3);
}

#[test]
fn hub_with_four_connections_selects_square() {
    let src = r#"
        entity { name = "Foo" }
        entity { name = "A" }
        entity { name = "B" }
        entity { name = "C" }
        entity { name = "D" }
        entity_relationship {
          title = "four"
          body {
            Foo o2o A
            Foo o2o B
            Foo o2o C
            Foo o2o D
            A o2o B
          }
        }
    "#;
    let layout = layout_source(src).expect("parses");

    // Foo has 4 connections; A and B have 2 each.
    assert_eq!(layout.base_tile.hub, "Foo");
    assert_eq!(layout.base_tile.sides, 4);
}

#[test]
fn hub_arrows_start_at_center_and_cross_side_midpoints() {
    let src = include_str!("assets/scenario_a.ruml");
    let layout = layout_source(src).expect("parses");
    let sides = layout.base_tile.sides;
    let foo = entity(&layout, "Foo").square.center;

    let arrows = arrows_from(&layout, "Foo");
    assert_eq!(arrows.len(), sides);

    // Every arrow starts at the center of its source entity.
    for a in &layout.arrows {
        let origin = entity(&layout, &a.from).square.center;
        assert!(distance(a.start, origin) < EPS, "{} -> {} not from center", a.from, a.to);
    }

    // Consecutive hub arrows are 360/sides degrees apart, which is the
    // direction of the midpoints of a regular polygon's sides.
    let mut angles: Vec<f64> = arrows.iter().map(|a| a.direction_deg).collect();
    angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let step = 360.0 / sides as f64;
    for i in 0..sides {
        let next = if i + 1 < sides { angles[i + 1] } else { angles[0] + 360.0 };
        assert!((next - angles[i] - step).abs() < 1e-4, "gap {} != {step}", next - angles[i]);
    }

    // Each arrow aims at its target: the target center lies on the ray,
    // and all targets are equally far (adjacent tiles share a side midpoint).
    let dists: Vec<f64> = arrows
        .iter()
        .map(|a| {
            let target = entity(&layout, &a.to).square.center;
            let d = (angle_deg(foo, target) - a.direction_deg).rem_euclid(360.0);
            assert!(d < 1e-4 || (360.0 - d) < 1e-4, "{} off its ray", a.to);
            distance(foo, target)
        })
        .collect();
    assert!(dists.iter().all(|d| (d - dists[0]).abs() < 1e-4));
}

#[test]
fn entities_are_squares_and_attributes_are_inner_squares() {
    let src = r#"
        entity {
          name = "User"
          attributes {
            email String { notifications }
            wallet_id Wallet { reference }
          }
        }
        entity { name = "Wallet" }
        entity { name = "Log" }
        entity { name = "Audit" }
        entity_relationship {
          title = "t"
          body {
            User o2o Wallet
            User o2o Log
            User o2o Audit
          }
        }
    "#;
    let layout = layout_source(src).expect("parses");

    let user = entity(&layout, "User");
    assert!(user.square.side > 0.0);
    assert_eq!(user.attributes.len(), 2);
    for attr in &user.attributes {
        assert!(attr.width > 0.0 && attr.width < user.square.side);
        assert!(contains(&user.square, attr), "attribute escapes entity square");
    }
    assert!(entity(&layout, "Wallet").attributes.is_empty());
}

fn chain(connections: &[(&str, &str)]) -> String {
    let mut names: Vec<&str> = connections.iter().flat_map(|(a, b)| [*a, *b]).collect();
    names.sort();
    names.dedup();
    let entities: String = names.iter().map(|n| format!("entity {{ name = \"{n}\" }}\n")).collect();
    let body: String = connections.iter().map(|(a, b)| format!("{a} o2o {b}\n")).collect();
    format!("{entities}entity_relationship {{ title = \"t\" body {{\n{body}}} }}")
}

#[test]
fn hub_with_one_connection_falls_back_to_triangle() {
    let layout = layout_source(&chain(&[("Foo", "Bar")])).expect("parses");

    assert_eq!(layout.base_tile.sides, 3);
}

#[test]
fn hub_with_two_connections_falls_back_to_triangle() {
    // Bar has 2 connections, Foo and Doo have 1 each.
    let layout = layout_source(&chain(&[("Foo", "Bar"), ("Bar", "Doo")])).expect("parses");

    assert_eq!(layout.base_tile.hub, "Bar");
    assert_eq!(layout.base_tile.sides, 3);
}

#[test]
fn arrows_of_an_underfilled_triangle_use_distinct_side_midpoints() {
    let layout = layout_source(&chain(&[("Foo", "Bar"), ("Foo", "Doo")])).expect("parses");
    let arrows = arrows_from(&layout, "Foo");
    assert_eq!(arrows.len(), 2);

    // Two of the three triangle sides are used: the angle between the
    // arrows is a multiple of 120 degrees, and never 0.
    let gap = (arrows[0].direction_deg - arrows[1].direction_deg).rem_euclid(120.0);
    assert!(gap < 1e-4 || (120.0 - gap) < 1e-4, "arrows not on triangle side midpoints");
    assert!(
        (arrows[0].direction_deg - arrows[1].direction_deg).abs() > 1e-4,
        "two arrows share a side"
    );
}

/// Zed and Abe both have 3 connections. Only the entity declaration order
/// differs between the two sources, so the winner cannot come from sorting
/// by name or from the order of relationships.
fn tied_source(first: &str, second: &str) -> String {
    format!(
        r#"
        entity {{ name = "{first}" }}
        entity {{ name = "{second}" }}
        entity {{ name = "L1" }}
        entity {{ name = "L2" }}
        entity {{ name = "L3" }}
        entity {{ name = "L4" }}
        entity_relationship {{
          title = "tie"
          body {{
            Abe o2o L3
            Abe o2o L4
            Zed o2o L1
            Zed o2o L2
            Zed o2o Abe
          }}
        }}
    "#
    )
}

#[test]
fn tie_goes_to_the_entity_declared_first_zed() {
    let layout = layout_source(&tied_source("Zed", "Abe")).expect("parses");

    assert_eq!(layout.base_tile.hub, "Zed");
    assert_eq!(layout.base_tile.sides, 3);
}

#[test]
fn tie_goes_to_the_entity_declared_first_abe() {
    let layout = layout_source(&tied_source("Abe", "Zed")).expect("parses");

    assert_eq!(layout.base_tile.hub, "Abe");
    assert_eq!(layout.base_tile.sides, 3);
}

// ---------------------------------------------------------------------------
// The number of connections picks the Fibonacci number that sizes the tile.
// ---------------------------------------------------------------------------

use ruml::layout::{DIAMETER_UNIT, fibonacci};

fn star(connections: usize) -> String {
    let mut src = String::from("entity { name = \"Hub\" }\n");
    let mut body = String::new();
    for i in 0..connections {
        src.push_str(&format!("entity {{ name = \"N{i}\" }}\n"));
        body.push_str(&format!("Hub o2o N{i}\n"));
    }
    format!("{src}entity_relationship {{ title = \"t\" body {{\n{body}}} }}")
}

#[test]
fn fibonacci_sequence_starts_at_one_one() {
    let first: Vec<u64> = (1..=8).map(fibonacci).collect();
    assert_eq!(first, [1, 1, 2, 3, 5, 8, 13, 21]);
}

#[test]
fn diameter_is_the_fibonacci_number_of_the_connections_times_the_unit() {
    // (connections, fibonacci number): 3 -> 2, 4 -> 3, 5 -> 5, 6 -> 8, 7 -> 13
    for (connections, fib) in [(3, 2), (4, 3), (5, 5), (6, 8), (7, 13)] {
        let layout = layout_source(&star(connections)).expect("parses");

        assert_eq!(layout.base_tile.sides, connections);
        let expected = DIAMETER_UNIT * fib as f64;
        assert!(
            (layout.base_tile.diameter - expected).abs() < 1e-6,
            "{connections} connections: diameter {} != {expected}",
            layout.base_tile.diameter
        );
    }
}

#[test]
fn fewer_than_three_connections_use_the_triangle_fibonacci_number() {
    for connections in [1, 2] {
        let layout = layout_source(&star(connections)).expect("parses");

        assert_eq!(layout.base_tile.sides, 3);
        assert!((layout.base_tile.diameter - DIAMETER_UNIT * fibonacci(3) as f64).abs() < 1e-6);
    }
}

#[test]
fn neighbours_sit_two_apothems_from_the_hub() {
    for connections in [3, 4, 5, 6] {
        let layout = layout_source(&star(connections)).expect("parses");
        let hub = entity(&layout, "Hub").square.center;
        // apothem = radius * cos(pi / sides), radius = diameter / 2
        let apothem = layout.base_tile.diameter / 2.0 * (std::f64::consts::PI / connections as f64).cos();

        for a in arrows_from(&layout, "Hub") {
            let target = entity(&layout, &a.to).square.center;
            assert!(
                (distance(hub, target) - 2.0 * apothem).abs() < 1e-6,
                "{connections} connections: {} is not 2 apothems away",
                a.to
            );
        }
    }
}

#[test]
fn a_large_entity_enlarges_the_diameter_instead_of_overlapping_neighbours() {
    // Nine attributes make the User square far wider than the triangle
    // diameter of 200 leaves room for.
    let attrs: String = (0..9).map(|i| format!("a{i} String {{ x }}\n")).collect();
    let src = format!(
        r#"entity {{ name = "User" attributes {{ {attrs} }} }}
        entity {{ name = "A" }} entity {{ name = "B" }} entity {{ name = "C" }}
        entity_relationship {{ title = "t" body {{ User o2o A
 User o2o B
 User o2o C }} }}"#
    );
    let layout = layout_source(&src).expect("parses");

    assert!(layout.base_tile.diameter > DIAMETER_UNIT * fibonacci(3) as f64);
    let user = entity(&layout, "User");
    for name in ["A", "B", "C"] {
        let other = entity(&layout, name);
        assert!(
            distance(user.square.center, other.square.center) > user.square.side,
            "{name} overlaps User"
        );
    }
}

// ---------------------------------------------------------------------------
// The entity name and the attributes are drawn inside the entity square.
// ---------------------------------------------------------------------------

use ruml::layout::{HEADER_HEIGHT, PADDING};

fn single_entity(name: &str, attributes: &str) -> Layout {
    let src = format!(
        r#"entity {{ name = "{name}" attributes {{ {attributes} }} }}
        entity {{ name = "Other" }}
        entity_relationship {{ title = "t" body {{ {name} o2o Other }} }}"#
    );
    layout_source(&src).expect("parses")
}

#[test]
fn attributes_sit_below_the_name_row_and_never_cover_it() {
    let layout = single_entity("User", "a String { x } b String { x } c String { x } d String { x }");
    let user = entity(&layout, "User");
    let entity_top = user.square.center.y + user.square.side / 2.0;

    for attr in &user.attributes {
        let attr_top = attr.center.y + attr.height / 2.0;
        assert!(
            attr_top <= entity_top - PADDING - HEADER_HEIGHT + EPS,
            "attribute reaches into the name row"
        );
    }
}

#[test]
fn attribute_squares_are_big_enough_for_their_labels() {
    let layout = single_entity("User", "wallet_recharge_id Integer { x } id Integer { x }");
    let user = entity(&layout, "User");

    // The name and the type each get half of the top region, so half of the
    // square must hold 18 characters.
    for attr in &user.attributes {
        assert!(attr.width / 2.0 >= 18.0 * 6.0, "width {} too small for the label", attr.width);
    }
    // All attributes of an entity share one width.
    assert!(user.attributes.iter().all(|a| (a.width - user.attributes[0].width).abs() < EPS));
}

#[test]
fn a_long_entity_name_fits_inside_its_square() {
    let layout = single_entity("WalletRechargeHistoryEntry", "id Integer { x }");
    let entity_side = entity(&layout, "WalletRechargeHistoryEntry").square.side;

    assert!(entity_side >= 26.0 * 7.5 + 2.0 * PADDING, "side {entity_side} too small for the name");
}

#[test]
fn attribute_squares_are_stacked_in_one_column() {
    let layout = single_entity("User", "a String { x } b String { x } c String { x }");
    let user = entity(&layout, "User");

    assert_eq!(user.attributes.len(), 3);
    for pair in user.attributes.windows(2) {
        let (upper, lower) = (&pair[0], &pair[1]);
        assert!((upper.center.x - lower.center.x).abs() < EPS, "not in one column");
        let gap = (upper.center.y - upper.height / 2.0) - (lower.center.y + lower.height / 2.0);
        assert!((gap - ruml::layout::ATTRIBUTE_GAP).abs() < EPS, "gap {gap} between squares");
    }
    // Declaration order is top to bottom.
    assert!(user.attributes[0].center.y > user.attributes[2].center.y);
}

#[test]
fn attribute_square_is_big_enough_for_its_wrapped_comment() {
    use ruml::layout::{COMMENT_LINE_HEIGHT, TEXT_PADDING, TOP_REGION_HEIGHT, comment_lines};
    let comment = "we will use this to dispatch all sorts of notifications to the user";
    let layout = single_entity("User", &format!("email String {{ {comment} }}"));
    let side = entity(&layout, "User").attributes[0].width;

    let lines = comment_lines(comment, side);
    let needed = TOP_REGION_HEIGHT + lines.len() as f64 * COMMENT_LINE_HEIGHT + 2.0 * TEXT_PADDING;
    assert!(needed <= side, "comment needs {needed} but the square is {side}");
    // No words are lost by wrapping.
    assert_eq!(lines.join(" "), comment);
}

#[test]
fn comment_lines_collapse_whitespace_and_do_not_exceed_the_width() {
    use ruml::layout::comment_lines;
    let lines = comment_lines("  we will use this\n   to dispatch\tall  ", 100.0);

    assert_eq!(lines.join(" "), "we will use this to dispatch all");
    assert!(lines.iter().all(|l| l.chars().count() <= 16), "lines: {lines:?}");
    assert!(comment_lines("", 100.0).is_empty());
    assert!(comment_lines("  \n ", 100.0).is_empty());
}

#[test]
fn top_region_is_kept_to_its_minimum_height_without_a_comment() {
    use ruml::layout::TOP_REGION_HEIGHT;
    let layout = single_entity("User", "id Integer {} note String { has a comment }");
    let user = entity(&layout, "User");
    let (plain, commented) = (&user.attributes[0], &user.attributes[1]);

    // Without a comment the attribute is only the top region.
    assert!((plain.height - TOP_REGION_HEIGHT).abs() < EPS, "height {}", plain.height);
    // With a comment it is a square whose comment region takes the rest.
    assert!((commented.height - commented.width).abs() < EPS);
    assert!(commented.height > TOP_REGION_HEIGHT);
    // Same width, so the column stays aligned.
    assert!((plain.width - commented.width).abs() < EPS);
    assert!(contains(&user.square, plain) && contains(&user.square, commented));
}
