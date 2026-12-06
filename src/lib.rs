pub mod cli;
pub mod dot;
pub mod layout;
pub mod parser;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Axis-aligned square, used for entities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    pub center: Point,
    pub side: f64,
}

/// Regular polygon chosen from the entity with the most connections.
/// Axis-aligned rectangle, used for the attributes inside an entity. It is a
/// square when the attribute has a comment, and a strip of the minimum top
/// region height when it does not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub center: Point,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseTile {
    /// Name of the entity with the most connections.
    pub hub: String,
    /// Number of polygon sides (== connections of the hub, at least 3).
    pub sides: usize,
    /// Diameter of the polygon's circumscribed circle:
    /// `layout::DIAMETER_UNIT * layout::fibonacci(sides)`, enlarged only when
    /// the largest entity would otherwise overlap its neighbours.
    pub diameter: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedEntity {
    pub name: String,
    pub square: Square,
    pub attributes: Vec<Rect>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arrow {
    pub from: String,
    pub to: String,
    /// Always the center of the `from` entity.
    pub start: Point,
    /// Direction in degrees, normalized to [0, 360).
    pub direction_deg: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub base_tile: BaseTile,
    pub entities: Vec<PlacedEntity>,
    pub arrows: Vec<Arrow>,
}

#[derive(Debug)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

/// Parses RUML source and lays it out on a blank canvas.
pub fn layout_source(source: &str) -> Result<Layout, ParseError> {
    layout::build(&parser::parse(source)?)
}

/// Converts RUML source to Graphviz DOT text.
pub fn transpile(source: &str) -> Result<String, ParseError> {
    let doc = parser::parse(source)?;
    let laid_out = layout::build(&doc)?;
    Ok(dot::render(&doc, &laid_out))
}
