//! Graphviz DOT output. Nodes are pinned at the layout positions, so render
//! with `neato` (or `dot -Kneato`).

use crate::layout::{
    ATTRIBUTE_GAP, HEADER_HEIGHT, TOP_REGION_HEIGHT, attribute_height, comment_lines,
};
use crate::parser::{Attribute, Document, Entity, Relationship};
use crate::{Layout, PlacedEntity};

/// Graphviz positions and sizes are in inches, the layout is in points.
const POINTS_PER_INCH: f64 = 72.0;

fn quote(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn inches(points: f64) -> String {
    format!("{:.4}", points / POINTS_PER_INCH)
}

/// One attribute square, split into two regions. The top region has the
/// attribute name on the left and its type on the right. The bottom region
/// holds the comment and is only rendered when there is one; without it the
/// top region fills the square.
fn attribute_square(a: &Attribute, side: f64) -> String {
    let lines = comment_lines(&a.comment, side);
    let has_comment = !lines.is_empty();
    // The table border takes one unit on each side of the fixed size.
    let inner = side - 2.0;
    let height = attribute_height(&a.comment, side);
    // The top region keeps its minimum height; a comment region takes the rest.
    let top_height = if has_comment { TOP_REGION_HEIGHT } else { height - 2.0 };
    let (left, right) = (inner / 2.0, inner / 2.0);
    // Dividers: between name and type, and above the comment region.
    let name_sides = if has_comment { r#" BORDER="1" SIDES="RB""# } else { r#" BORDER="1" SIDES="R""# };
    let type_sides = if has_comment { r#" BORDER="1" SIDES="B""# } else { "" };

    let mut t = format!(
        r#"<TABLE PORT="{}" TOOLTIP="{}" BORDER="1" CELLBORDER="0" CELLSPACING="0" CELLPADDING="0" FIXEDSIZE="TRUE" WIDTH="{side}" HEIGHT="{height}">"#,
        html_escape(&a.name),
        html_escape(&format!("{}: {}", a.name, a.ty)),
    );
    t.push_str(&format!(
        r#"<TR><TD WIDTH="{left}" HEIGHT="{top_height}"{name_sides}><FONT POINT-SIZE="10">{}</FONT></TD><TD WIDTH="{right}" HEIGHT="{top_height}"{type_sides}><FONT POINT-SIZE="10">{}</FONT></TD></TR>"#,
        html_escape(&a.name),
        html_escape(&a.ty),
    ));
    if has_comment {
        let text: String =
            lines.iter().map(|l| format!(r#"{}<BR ALIGN="LEFT"/>"#, html_escape(l))).collect();
        t.push_str(&format!(
            r#"<TR><TD COLSPAN="2" WIDTH="{inner}" HEIGHT="{}" ALIGN="LEFT" BALIGN="LEFT" CELLPADDING="3"><FONT POINT-SIZE="9">{text}</FONT></TD></TR>"#,
            inner - TOP_REGION_HEIGHT,
        ));
    }
    t.push_str("</TABLE>");
    t
}

/// The entity as a table: the name on top, then the attribute squares
/// stacked in one column. Sizes and spacing follow the layout, so the table
/// fills the entity square.
fn entity_table(entity: &Entity, placed: &PlacedEntity) -> String {
    let side = placed.attributes.first().map_or(0.0, |a| a.width);
    let mut t = format!(
        r#"<TABLE BORDER="0" CELLBORDER="0" CELLSPACING="{ATTRIBUTE_GAP}" CELLPADDING="0">"#
    );
    t.push_str(&format!(
        r#"<TR><TD HEIGHT="{HEADER_HEIGHT}"><B>{}</B></TD></TR>"#,
        html_escape(&entity.name)
    ));
    for a in &entity.attributes {
        t.push_str(&format!("<TR><TD>{}</TD></TR>", attribute_square(a, side)));
    }
    t.push_str("</TABLE>");
    t
}

fn endpoint(entity: &str, attribute: &Option<String>) -> String {
    match attribute {
        Some(a) => format!("{}:{}", quote(entity), quote(a)),
        None => quote(entity),
    }
}

fn edge_style(kind: &str) -> &'static str {
    match kind {
        "one_to_one" | "o2o" => "dir=both, arrowtail=tee, arrowhead=tee",
        "one_to_many" | "o2m" => "dir=both, arrowtail=tee, arrowhead=crow",
        "many_to_many" | "m2m" => "dir=both, arrowtail=crow, arrowhead=crow",
        "both_ways_arrow" | "ba" => "dir=both",
        _ => "dir=forward",
    }
}

fn edge(r: &Relationship) -> String {
    let mut attrs = edge_style(&r.kind).to_string();
    if let Some(label) = &r.label {
        attrs.push_str(&format!(", label={}", quote(label)));
    }
    format!(
        "  {} -> {} [{}];\n",
        endpoint(&r.from, &r.from_attribute),
        endpoint(&r.to, &r.to_attribute),
        attrs
    )
}

pub fn render(doc: &Document, layout: &Layout) -> String {
    let mut out = String::from("digraph ruml {\n");
    if let Some(title) = &doc.title {
        out.push_str(&format!("  label={};\n  labelloc=t;\n", quote(title)));
    }
    out.push_str("  layout=neato;\n  splines=line;\n  overlap=true;\n");
    out.push_str("  node [shape=box, margin=0];\n");

    for (entity, placed) in doc.entities.iter().zip(&layout.entities) {
        let c = placed.square.center;
        let size = inches(placed.square.side);
        let label = if entity.attributes.is_empty() {
            format!("label={}", quote(&entity.name))
        } else {
            format!("label=<{}>", entity_table(entity, placed))
        };
        out.push_str(&format!(
            "  {} [pos=\"{},{}!\", width={size}, height={size}, {label}];\n",
            quote(&entity.name),
            inches(c.x),
            inches(c.y),
        ));
    }
    for r in &doc.relationships {
        out.push_str(&edge(r));
    }
    out.push_str("}\n");
    out
}
