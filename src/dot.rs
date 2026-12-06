//! Graphviz DOT output. Nodes are pinned at the layout positions, so render
//! with `neato` (or `dot -Kneato`).

use crate::layout::{ATTRIBUTE_GAP, HEADER_HEIGHT, attribute_columns};
use crate::parser::{Document, Entity, Relationship};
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

/// The entity as a table: the name on top, then the inner squares, each
/// showing the attribute name and type. Sizes and spacing follow the layout,
/// so the table fills the entity square.
fn entity_table(entity: &Entity, placed: &PlacedEntity) -> String {
    let side = placed.attributes.first().map_or(0.0, |a| a.side);
    let cols = attribute_columns(entity.attributes.len());
    let mut t = format!(
        r#"<TABLE BORDER="0" CELLBORDER="1" CELLSPACING="{}" CELLPADDING="0">"#,
        ATTRIBUTE_GAP
    );
    t.push_str(&format!(
        r#"<TR><TD COLSPAN="{cols}" BORDER="0" HEIGHT="{}"><B>{}</B></TD></TR>"#,
        HEADER_HEIGHT,
        html_escape(&entity.name)
    ));
    for row in entity.attributes.chunks(cols) {
        t.push_str("<TR>");
        for a in row {
            t.push_str(&format!(
                r#"<TD PORT="{}" WIDTH="{side}" HEIGHT="{side}" FIXEDSIZE="TRUE" TOOLTIP="{}"><FONT POINT-SIZE="10">{}<BR/>{}</FONT></TD>"#,
                html_escape(&a.name),
                html_escape(&format!("{}: {}", a.name, a.ty)),
                html_escape(&a.name),
                html_escape(&a.ty),
            ));
        }
        t.push_str("</TR>");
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
