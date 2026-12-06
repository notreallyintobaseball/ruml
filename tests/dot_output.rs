//! What the generated DOT shows for entities.

use ruml::transpile;

const SRC: &str = r#"
entity {
  name = "User"
  attributes {
    email String { we dispatch notifications }
    wallet_id Wallet { reference }
  }
}
entity { name = "Wallet" }
entity_relationship { title = "t" body { User.wallet_id o2o Wallet } }
"#;

fn user_node(dot: &str) -> &str {
    dot.lines().find(|l| l.trim_start().starts_with("\"User\" [")).expect("User node")
}

/// The `<TABLE>` of one attribute square.
fn attribute_table<'a>(dot: &'a str, attribute: &str) -> &'a str {
    let start = dot.find(&format!("<TABLE PORT=\"{attribute}\"")).expect("attribute table");
    let end = dot[start..].find("</TABLE>").unwrap() + start;
    &dot[start..end]
}

#[test]
fn top_region_has_the_name_on_the_left_and_the_type_on_the_right() {
    let dot = transpile(SRC).unwrap();
    let table = attribute_table(&dot, "email");
    let first_row = &table[..table.find("</TR>").unwrap()];

    let name = first_row.find(">email<").expect("name in the top row");
    let ty = first_row.find(">String<").expect("type in the top row");
    assert!(name < ty, "name must be left of the type: {first_row}");
    assert_eq!(first_row.matches("<TD ").count(), 2, "two splits: {first_row}");
}

#[test]
fn the_comment_is_the_bottom_region_below_the_top_region() {
    let dot = transpile(SRC).unwrap();
    let table = attribute_table(&dot, "wallet_id");

    let top_end = table.find("</TR>").unwrap();
    let comment = table.find("reference").expect("comment is rendered");
    assert!(comment > top_end, "comment must come after the top row: {table}");
    assert!(table.contains("COLSPAN=\"2\""), "comment spans both splits: {table}");
    assert_eq!(table.matches("<TR>").count(), 2);
}

#[test]
fn an_attribute_without_a_comment_has_no_bottom_region() {
    let src = r#"
        entity { name = "User" attributes { id Integer {} note String { has a comment } } }
        entity { name = "Other" }
        entity_relationship { title = "t" body { User o2o Other } }
    "#;
    let dot = transpile(src).unwrap();

    let without = attribute_table(&dot, "id");
    assert_eq!(without.matches("<TR>").count(), 1, "only the top region: {without}");
    assert!(!without.contains("COLSPAN"));
    // The top region stays at its minimum height instead of filling a square.
    assert!(without.contains(r#"HEIGHT="30""#), "table was: {without}");
    assert!(!attribute_table(&dot, "note").contains(r#"FIXEDSIZE="TRUE" WIDTH="124" HEIGHT="30""#));
    assert_eq!(attribute_table(&dot, "note").matches("<TR>").count(), 2);
}

#[test]
fn attribute_squares_are_stacked_one_per_row() {
    let dot = transpile(SRC).unwrap();
    let node = user_node(&dot);

    let email = node.find("PORT=\"email\"").unwrap();
    let wallet_id = node.find("PORT=\"wallet_id\"").unwrap();
    let between = &node[email..wallet_id];
    assert!(between.contains("</TD></TR><TR><TD>"), "one square per row: {between}");
}

#[test]
fn the_entity_name_is_drawn_inside_the_entity_not_as_an_outside_label() {
    let dot = transpile(SRC).unwrap();
    let node = user_node(&dot);

    assert!(node.contains("<B>User</B>"), "node was: {node}");
    assert!(!dot.contains("xlabel"));
}

#[test]
fn entities_without_attributes_keep_a_plain_label() {
    let dot = transpile(SRC).unwrap();

    assert!(dot.contains("\"Wallet\" [pos="));
    assert!(dot.contains("label=\"Wallet\""));
}

#[test]
fn attribute_cells_stay_connectable_as_ports() {
    let dot = transpile(SRC).unwrap();

    assert!(user_node(&dot).contains("PORT=\"wallet_id\""));
    assert!(dot.contains("\"User\":\"wallet_id\" -> \"Wallet\""));
}
