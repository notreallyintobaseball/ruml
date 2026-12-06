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

#[test]
fn attribute_squares_show_the_attribute_name_and_type() {
    let dot = transpile(SRC).unwrap();
    let node = user_node(&dot);

    assert!(node.contains("email<BR/>String"), "node was: {node}");
    assert!(node.contains("wallet_id<BR/>Wallet"), "node was: {node}");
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
