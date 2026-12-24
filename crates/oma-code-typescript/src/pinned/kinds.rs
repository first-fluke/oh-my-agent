// Written by scripts/typescript.ts from typescript 7.0.2. Do not edit.

use super::{Flags, Kind};

/// The version that everything in this folder was read from.
pub const VERSION: &str = "7.0.2";

/// The version of the encoding in which the compiler hands out a syntax tree.
pub const ENCODING: u8 = 5;

impl Kind {
    pub const UNKNOWN: Kind = Kind(0);
    pub const SOURCE_FILE: Kind = Kind(307);
    pub const IDENTIFIER: Kind = Kind(79);
    pub const PRIVATE_IDENTIFIER: Kind = Kind(80);
    pub const JSX_TEXT: Kind = Kind(11);
    pub const STRING_LITERAL: Kind = Kind(10);
    pub const NO_SUBSTITUTION_TEMPLATE_LITERAL: Kind = Kind(14);
    pub const JS_DOC: Kind = Kind(315);
}

/// `TypeFlags` of the compiler.
pub mod types {
    use super::Flags;

    pub const ANY: Flags = Flags(1 << 0);
    pub const UNKNOWN: Flags = Flags(1 << 1);
}

/// `SymbolFlags` of the compiler.
pub mod symbols {
    use super::Flags;

    pub const ALIAS: Flags = Flags(1 << 21);
}

/// What a child is to its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Name,
    Type,
    Initializer,
    Body,
}

/// Which of the children that a node of this kind can have is this one? They stand in the tree in this
/// order, and a bit for each says whether the node has it.
pub fn place(kind: Kind, part: Part) -> Option<u32> {
    Some(match (part, kind.0) {
        (Part::Name, 261 | 306 | 275 | 281 | 237 | 302 | 292 | 309 | 274 | 319 | 321 | 320) => 0,
        (
            Part::Name,
            264 | 232 | 265 | 266 | 345 | 267 | 271 | 282 | 178 | 179 | 174 | 172 | 173 | 303 | 304
            | 203 | 296 | 268 | 272 | 277 | 169 | 333 | 340,
        ) => 1,
        (Part::Name, 170 | 209 | 263 | 175 | 219 | 212 | 331 | 338) => 2,
        (Part::Type, 217 | 199 | 191 | 192 | 197 | 205 | 308 | 312 | 311 | 314 | 313) => 0,
        (Part::Type, 278 | 235 | 239) => 1,
        (Part::Type, 261 | 180 | 181 | 182 | 227 | 183 | 185 | 318) => 2,
        (Part::Type, 266 | 345 | 177 | 172 | 173 | 220 | 303 | 304 | 203 | 186) => 3,
        (Part::Type, 170 | 178 | 179 | 201) => 4,
        (Part::Type, 263 | 174 | 219) => 5,
        (Part::Type, 175) => 6,
        (Part::Initializer, 249) => 0,
        (Part::Initializer, 250 | 251 | 306 | 292) => 1,
        (Part::Initializer, 261 | 209) => 3,
        (Part::Initializer, 172 | 173 | 303) => 4,
        (Part::Initializer, 170) => 5,
        (Part::Body, 176) => 1,
        (Part::Body, 268) => 2,
        (Part::Body, 177) => 4,
        (Part::Body, 178 | 179 | 220) => 5,
        (Part::Body, 263 | 219) => 6,
        (Part::Body, 175) => 7,
        _ => return None,
    })
}
