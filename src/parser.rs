//! Parser for the RUML v0.1.0 `entity` and `entity_relationship` artifacts.

use crate::ParseError;

const RELATIONSHIP_KINDS: &[&str] = &[
    "one_to_one",
    "one_to_many",
    "many_to_many",
    "o2o",
    "o2m",
    "m2m",
    "arrow",
    "a",
    "both_ways_arrow",
    "ba",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub ty: String,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub name: String,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relationship {
    pub from: String,
    pub from_attribute: Option<String>,
    pub kind: String,
    pub to: String,
    pub to_attribute: Option<String>,
    pub label: Option<String>,
}

impl Relationship {
    pub fn is_both_ways(&self) -> bool {
        matches!(self.kind.as_str(), "both_ways_arrow" | "ba")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Title of the first `entity_relationship` block that has one.
    pub title: Option<String>,
    /// In declaration order.
    pub entities: Vec<Entity>,
    /// In declaration order, across all `entity_relationship` blocks.
    pub relationships: Vec<Relationship>,
}

struct Scanner {
    chars: Vec<char>,
    pos: usize,
}

impl Scanner {
    fn new(src: &str) -> Self {
        Scanner { chars: src.chars().collect(), pos: 0 }
    }

    fn err(&self, msg: impl std::fmt::Display) -> ParseError {
        let line = 1 + self.chars[..self.pos.min(self.chars.len())].iter().filter(|c| **c == '\n').count();
        ParseError(format!("line {line}: {msg}"))
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn skip_inline_ws(&mut self) {
        while self.peek().is_some_and(|c| c != '\n' && c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, want: char) -> Result<(), ParseError> {
        self.skip_ws();
        match self.peek() {
            Some(c) if c == want => {
                self.pos += 1;
                Ok(())
            }
            Some(c) => Err(self.err(format!("expected `{want}`, found `{c}`"))),
            None => Err(self.err(format!("expected `{want}`, found end of input"))),
        }
    }

    fn ident(&mut self) -> Result<String, ParseError> {
        self.skip_ws();
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        if start == self.pos {
            return Err(match self.peek() {
                Some(c) => self.err(format!("expected a name, found `{c}`")),
                None => self.err("expected a name, found end of input"),
            });
        }
        Ok(self.chars[start..self.pos].iter().collect())
    }

    /// Double or single quoted string. May contain new lines.
    fn string(&mut self) -> Result<String, ParseError> {
        self.skip_ws();
        let quote = match self.peek() {
            Some(q @ ('"' | '\'')) => q,
            _ => return Err(self.err("expected a quoted string")),
        };
        self.pos += 1;
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c == quote {
                let s = self.chars[start..self.pos].iter().collect();
                self.pos += 1;
                return Ok(s);
            }
            self.pos += 1;
        }
        Err(self.err("unterminated string"))
    }

    /// Reads free text up to the `}` that closes an already opened `{`.
    fn raw_block(&mut self) -> Result<String, ParseError> {
        let start = self.pos;
        let mut depth = 1;
        while let Some(c) = self.peek() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let s = self.chars[start..self.pos].iter().collect();
                        self.pos += 1;
                        return Ok(s);
                    }
                }
                _ => {}
            }
            self.pos += 1;
        }
        Err(self.err("unclosed `{`"))
    }

    /// Consumes a closing `}` if it is next.
    fn close(&mut self) -> bool {
        self.skip_ws();
        if self.peek() == Some('}') {
            self.pos += 1;
            true
        } else {
            false
        }
    }
}

pub fn parse(src: &str) -> Result<Document, ParseError> {
    let mut s = Scanner::new(src);
    let mut entities: Vec<Entity> = Vec::new();
    let mut relationships = Vec::new();
    let mut title = None;

    loop {
        s.skip_ws();
        if s.peek().is_none() {
            break;
        }
        let keyword = s.ident()?;
        s.expect('{')?;
        match keyword.as_str() {
            "entity" => {
                let entity = parse_entity(&mut s)?;
                if entities.iter().any(|e| e.name == entity.name) {
                    return Err(s.err(format!("entity `{}` is declared twice", entity.name)));
                }
                entities.push(entity);
            }
            "entity_relationship" => parse_diagram(&mut s, &mut relationships, &mut title)?,
            other => return Err(s.err(format!("unknown keyword `{other}`"))),
        }
    }

    validate(&entities, &relationships)?;
    Ok(Document { title, entities, relationships })
}

fn parse_entity(s: &mut Scanner) -> Result<Entity, ParseError> {
    let mut name = None;
    let mut attributes = Vec::new();
    while !s.close() {
        match s.ident()?.as_str() {
            "name" => {
                s.expect('=')?;
                name = Some(s.string()?);
            }
            "attributes" => {
                s.expect('{')?;
                while !s.close() {
                    let attr_name = s.ident()?;
                    let ty = s.ident()?;
                    s.expect('{')?;
                    let comment = s.raw_block()?.trim().to_string();
                    attributes.push(Attribute { name: attr_name, ty, comment });
                }
            }
            other => return Err(s.err(format!("unknown entity key `{other}`"))),
        }
    }
    let name = name.ok_or_else(|| s.err("entity without a `name`"))?;
    Ok(Entity { name, attributes })
}

fn parse_diagram(
    s: &mut Scanner,
    out: &mut Vec<Relationship>,
    first_title: &mut Option<String>,
) -> Result<(), ParseError> {
    while !s.close() {
        match s.ident()?.as_str() {
            "title" => {
                s.expect('=')?;
                let t = s.string()?;
                first_title.get_or_insert(t);
            }
            "body" => {
                s.expect('{')?;
                while !s.close() {
                    out.push(parse_relationship(s)?);
                }
            }
            other => return Err(s.err(format!("unknown entity_relationship key `{other}`"))),
        }
    }
    Ok(())
}

fn parse_reference(s: &mut Scanner) -> Result<(String, Option<String>), ParseError> {
    let entity = s.ident()?;
    if s.peek() == Some('.') {
        s.pos += 1;
        let attribute = s.ident()?;
        return Ok((entity, Some(attribute)));
    }
    Ok((entity, None))
}

fn parse_relationship(s: &mut Scanner) -> Result<Relationship, ParseError> {
    let (from, from_attribute) = parse_reference(s)?;
    let kind = s.ident()?;
    if !RELATIONSHIP_KINDS.contains(&kind.as_str()) {
        return Err(s.err(format!("unknown relationship type `{kind}`")));
    }
    s.skip_ws();
    let (to, to_attribute) = parse_reference(s)?;
    s.skip_inline_ws();
    let label = if matches!(s.peek(), Some('"' | '\'')) { Some(s.string()?) } else { None };
    Ok(Relationship { from, from_attribute, kind, to, to_attribute, label })
}

fn validate(entities: &[Entity], relationships: &[Relationship]) -> Result<(), ParseError> {
    let check = |entity: &str, attribute: &Option<String>| -> Result<(), ParseError> {
        let found = entities
            .iter()
            .find(|e| e.name == entity)
            .ok_or_else(|| ParseError(format!("relationship uses undefined entity `{entity}`")))?;
        if let Some(a) = attribute {
            if !found.attributes.iter().any(|x| &x.name == a) {
                return Err(ParseError(format!("entity `{entity}` has no attribute `{a}`")));
            }
        }
        Ok(())
    };
    for r in relationships {
        check(&r.from, &r.from_attribute)?;
        check(&r.to, &r.to_attribute)?;
    }
    Ok(())
}
