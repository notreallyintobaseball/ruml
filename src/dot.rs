//! Graphviz DOT output. Nodes are pinned at the layout positions, so render
//! with `neato` (or `dot -Kneato`).

use crate::Layout;
use crate::parser::{Document, Relationship};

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

/// Inner squares as a table whose cells match the layout's attribute squares.
fn attribute_table(entity: &crate::parser::Entity) -> String {
    let count = entity.attributes.len();
    let cols = (count as f64).sqrt().ceil() as usize;
    let mut t = String::from(r#"<TABLE BORDER="0" CELLBORDER="1" CELLSPACING="10" CELLPADDING="0">"#);
    for row in entity.attributes.chunks(cols) {
        t.push_str("<TR>");
        for a in row {
            t.push_str(&format!(
                r#"<TD PORT="{}" WIDTH="20" HEIGHT="20" FIXEDSIZE="TRUE" TOOLTIP="{}"></TD>"#,
                html_escape(&a.name),
                html_escape(&format!("{}: {}", a.name, a.ty)),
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
    out.push_str("  layout=neato;\n  splines=line;\n  overlap=true;\n  forcelabels=true;\n");
    out.push_str("  node [shape=box, margin=0];\n");

    for (entity, placed) in doc.entities.iter().zip(&layout.entities) {
        let c = placed.square.center;
        let size = inches(placed.square.side);
        let label = if entity.attributes.is_empty() {
            format!("label={}", quote(&entity.name))
        } else {
            format!("label=<{}>, xlabel={}", attribute_table(entity), quote(&entity.name))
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
