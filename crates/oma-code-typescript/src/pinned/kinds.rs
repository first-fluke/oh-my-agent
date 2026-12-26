// Written by scripts/typescript.ts from tsrs 7.1.0. Do not edit.

use super::{Flags, Kind};

/// The version that everything in this folder was read from.
pub const VERSION: &str = "7.1.0";

/// The version of the encoding in which the compiler hands out a syntax tree.
pub const ENCODING: u8 = 10;

impl Kind {
    pub const UNKNOWN: Kind = Kind(0);
    pub const SOURCE_FILE: Kind = Kind(307);
    pub const IDENTIFIER: Kind = Kind(79);
    pub const PRIVATE_IDENTIFIER: Kind = Kind(80);
    pub const NUMERIC_LITERAL: Kind = Kind(8);
    pub const STRING_LITERAL: Kind = Kind(10);
    pub const NO_SUBSTITUTION_TEMPLATE_LITERAL: Kind = Kind(14);
    pub const EQUALS_TOKEN: Kind = Kind(63);
    pub const COMMA_TOKEN: Kind = Kind(27);
    pub const AMPERSAND_AMPERSAND_TOKEN: Kind = Kind(55);
    pub const BAR_BAR_TOKEN: Kind = Kind(56);
    pub const QUESTION_QUESTION_TOKEN: Kind = Kind(60);
    pub const AMPERSAND_AMPERSAND_EQUALS_TOKEN: Kind = Kind(76);
    pub const BAR_BAR_EQUALS_TOKEN: Kind = Kind(75);
    pub const QUESTION_QUESTION_EQUALS_TOKEN: Kind = Kind(77);
    pub const EQUALS_EQUALS_TOKEN: Kind = Kind(34);
    pub const EQUALS_EQUALS_EQUALS_TOKEN: Kind = Kind(36);
    pub const EXCLAMATION_EQUALS_TOKEN: Kind = Kind(35);
    pub const EXCLAMATION_EQUALS_EQUALS_TOKEN: Kind = Kind(37);
    pub const DECLARE_KEYWORD: Kind = Kind(137);
    pub const DEFAULT_KEYWORD: Kind = Kind(89);
    pub const EXPORT_KEYWORD: Kind = Kind(94);
    pub const PRIVATE_KEYWORD: Kind = Kind(122);
    pub const STATIC_KEYWORD: Kind = Kind(125);
    pub const SUPER_KEYWORD: Kind = Kind(107);
    pub const IMPORT_KEYWORD: Kind = Kind(101);
    pub const IN_KEYWORD: Kind = Kind(102);
    pub const INSTANCE_OF_KEYWORD: Kind = Kind(103);
    pub const NULL_KEYWORD: Kind = Kind(105);
    pub const THIS_KEYWORD: Kind = Kind(109);
    pub const ANY_KEYWORD: Kind = Kind(132);
    pub const NEVER_KEYWORD: Kind = Kind(145);
    pub const STRING_KEYWORD: Kind = Kind(153);
    pub const QUALIFIED_NAME: Kind = Kind(167);
    pub const COMPUTED_PROPERTY_NAME: Kind = Kind(168);
    pub const TYPE_PARAMETER: Kind = Kind(169);
    pub const PARAMETER: Kind = Kind(170);
    pub const PROPERTY_SIGNATURE: Kind = Kind(172);
    pub const PROPERTY_DECLARATION: Kind = Kind(173);
    pub const METHOD_SIGNATURE: Kind = Kind(174);
    pub const METHOD_DECLARATION: Kind = Kind(175);
    pub const CLASS_STATIC_BLOCK_DECLARATION: Kind = Kind(176);
    pub const CONSTRUCTOR: Kind = Kind(177);
    pub const GET_ACCESSOR: Kind = Kind(178);
    pub const SET_ACCESSOR: Kind = Kind(179);
    pub const CALL_SIGNATURE: Kind = Kind(180);
    pub const CONSTRUCT_SIGNATURE: Kind = Kind(181);
    pub const INDEX_SIGNATURE: Kind = Kind(182);
    pub const TYPE_PREDICATE: Kind = Kind(183);
    pub const TYPE_REFERENCE: Kind = Kind(184);
    pub const FUNCTION_TYPE: Kind = Kind(185);
    pub const CONSTRUCTOR_TYPE: Kind = Kind(186);
    pub const TYPE_LITERAL: Kind = Kind(188);
    pub const CONDITIONAL_TYPE: Kind = Kind(195);
    pub const MAPPED_TYPE: Kind = Kind(201);
    pub const TYPE_OPERATOR: Kind = Kind(199);
    pub const TYPE_QUERY: Kind = Kind(187);
    pub const INDEXED_ACCESS_TYPE: Kind = Kind(200);
    pub const INTERSECTION_TYPE: Kind = Kind(194);
    pub const ARRAY_TYPE: Kind = Kind(189);
    pub const TUPLE_TYPE: Kind = Kind(190);
    pub const INFER_TYPE: Kind = Kind(196);
    pub const THIS_TYPE: Kind = Kind(198);
    pub const UNION_TYPE: Kind = Kind(193);
    pub const PARENTHESIZED_TYPE: Kind = Kind(197);
    pub const LITERAL_TYPE: Kind = Kind(202);
    pub const NAMED_TUPLE_MEMBER: Kind = Kind(203);
    pub const IMPORT_TYPE: Kind = Kind(206);
    pub const OBJECT_BINDING_PATTERN: Kind = Kind(207);
    pub const ARRAY_BINDING_PATTERN: Kind = Kind(208);
    pub const BINDING_ELEMENT: Kind = Kind(209);
    pub const ARRAY_LITERAL_EXPRESSION: Kind = Kind(210);
    pub const OBJECT_LITERAL_EXPRESSION: Kind = Kind(211);
    pub const PROPERTY_ACCESS_EXPRESSION: Kind = Kind(212);
    pub const ELEMENT_ACCESS_EXPRESSION: Kind = Kind(213);
    pub const CALL_EXPRESSION: Kind = Kind(214);
    pub const NEW_EXPRESSION: Kind = Kind(215);
    pub const TAGGED_TEMPLATE_EXPRESSION: Kind = Kind(216);
    pub const TYPE_ASSERTION_EXPRESSION: Kind = Kind(217);
    pub const PARENTHESIZED_EXPRESSION: Kind = Kind(218);
    pub const FUNCTION_EXPRESSION: Kind = Kind(219);
    pub const ARROW_FUNCTION: Kind = Kind(220);
    pub const TYPE_OF_EXPRESSION: Kind = Kind(222);
    pub const VOID_EXPRESSION: Kind = Kind(223);
    pub const AWAIT_EXPRESSION: Kind = Kind(224);
    pub const PREFIX_UNARY_EXPRESSION: Kind = Kind(225);
    pub const BINARY_EXPRESSION: Kind = Kind(227);
    pub const CONDITIONAL_EXPRESSION: Kind = Kind(228);
    pub const TEMPLATE_EXPRESSION: Kind = Kind(229);
    pub const YIELD_EXPRESSION: Kind = Kind(230);
    pub const SPREAD_ELEMENT: Kind = Kind(231);
    pub const CLASS_EXPRESSION: Kind = Kind(232);
    pub const AS_EXPRESSION: Kind = Kind(235);
    pub const NON_NULL_EXPRESSION: Kind = Kind(236);
    pub const SATISFIES_EXPRESSION: Kind = Kind(239);
    pub const META_PROPERTY: Kind = Kind(237);
    pub const TEMPLATE_SPAN: Kind = Kind(240);
    pub const BLOCK: Kind = Kind(242);
    pub const EXPRESSION_STATEMENT: Kind = Kind(245);
    pub const EXPRESSION_WITH_TYPE_ARGUMENTS: Kind = Kind(234);
    pub const IF_STATEMENT: Kind = Kind(246);
    pub const DO_STATEMENT: Kind = Kind(247);
    pub const WHILE_STATEMENT: Kind = Kind(248);
    pub const FOR_STATEMENT: Kind = Kind(249);
    pub const FOR_IN_STATEMENT: Kind = Kind(250);
    pub const FOR_OF_STATEMENT: Kind = Kind(251);
    pub const CONTINUE_STATEMENT: Kind = Kind(252);
    pub const BREAK_STATEMENT: Kind = Kind(253);
    pub const RETURN_STATEMENT: Kind = Kind(254);
    pub const LABELED_STATEMENT: Kind = Kind(257);
    pub const TRY_STATEMENT: Kind = Kind(259);
    pub const CASE_BLOCK: Kind = Kind(270);
    pub const VARIABLE_DECLARATION: Kind = Kind(261);
    pub const VARIABLE_DECLARATION_LIST: Kind = Kind(262);
    pub const FUNCTION_DECLARATION: Kind = Kind(263);
    pub const CLASS_DECLARATION: Kind = Kind(264);
    pub const INTERFACE_DECLARATION: Kind = Kind(265);
    pub const TYPE_ALIAS_DECLARATION: Kind = Kind(266);
    pub const JS_TYPE_ALIAS_DECLARATION: Kind = Kind(345);
    pub const ENUM_DECLARATION: Kind = Kind(267);
    pub const MODULE_DECLARATION: Kind = Kind(268);
    pub const MODULE_BLOCK: Kind = Kind(269);
    pub const IMPORT_EQUALS_DECLARATION: Kind = Kind(272);
    pub const EXTERNAL_MODULE_REFERENCE: Kind = Kind(284);
    pub const IMPORT_DECLARATION: Kind = Kind(273);
    pub const JS_IMPORT_DECLARATION: Kind = Kind(346);
    pub const IMPORT_SPECIFIER: Kind = Kind(277);
    pub const IMPORT_CLAUSE: Kind = Kind(274);
    pub const NAMESPACE_IMPORT: Kind = Kind(275);
    pub const EXPORT_ASSIGNMENT: Kind = Kind(278);
    pub const EXPORT_DECLARATION: Kind = Kind(279);
    pub const EXPORT_SPECIFIER: Kind = Kind(282);
    pub const NAMESPACE_EXPORT: Kind = Kind(281);
    pub const HERITAGE_CLAUSE: Kind = Kind(299);
    pub const JSX_ELEMENT: Kind = Kind(285);
    pub const JSX_SELF_CLOSING_ELEMENT: Kind = Kind(286);
    pub const JSX_OPENING_ELEMENT: Kind = Kind(287);
    pub const JSX_CLOSING_ELEMENT: Kind = Kind(288);
    pub const JSX_FRAGMENT: Kind = Kind(289);
    pub const JSX_ATTRIBUTE: Kind = Kind(292);
    pub const JSX_ATTRIBUTES: Kind = Kind(293);
    pub const JSX_SPREAD_ATTRIBUTE: Kind = Kind(294);
    pub const JSX_EXPRESSION: Kind = Kind(295);
    pub const CASE_CLAUSE: Kind = Kind(297);
    pub const DEFAULT_CLAUSE: Kind = Kind(298);
    pub const PROPERTY_ASSIGNMENT: Kind = Kind(303);
    pub const SHORTHAND_PROPERTY_ASSIGNMENT: Kind = Kind(304);
    pub const SPREAD_ASSIGNMENT: Kind = Kind(305);
    pub const ENUM_MEMBER: Kind = Kind(306);
    pub const JS_DOC: Kind = Kind(315);
    pub const JS_DOC_PARAMETER_TAG: Kind = Kind(333);
    pub const JS_DOC_PROPERTY_TAG: Kind = Kind(340);
}

/// `NodeFlags` of the compiler.
pub mod nodes {
    use super::Flags;

    pub const THIS_NODE_OR_ANY_SUB_NODES_HAS_ERROR: Flags = Flags(1 << 17);
}

/// `TypeFlags` of the compiler.
pub mod types {
    use super::Flags;

    pub const ANY: Flags = Flags(1 << 0);
    pub const UNKNOWN: Flags = Flags(1 << 1);
    pub const UNDEFINED: Flags = Flags(1 << 2);
    pub const NULL: Flags = Flags(1 << 3);
    pub const STRING: Flags = Flags(1 << 5);
    pub const NUMBER: Flags = Flags(1 << 6);
    pub const BOOLEAN: Flags = Flags(1 << 8);
    pub const ES_SYMBOL: Flags = Flags(1 << 9);
    pub const NEVER: Flags = Flags(1 << 18);
    pub const TYPE_PARAMETER: Flags = Flags(1 << 19);
    pub const OBJECT: Flags = Flags(1 << 20);
    pub const INDEX: Flags = Flags(1 << 21);
    pub const UNION: Flags = Flags(1 << 27);
    pub const INTERSECTION: Flags = Flags(1 << 28);
}

/// `ObjectFlags` of the compiler.
pub mod objects {
    use super::Flags;

    pub const CLASS: Flags = Flags(1 << 0);
    pub const INTERFACE: Flags = Flags(1 << 1);
    pub const REFERENCE: Flags = Flags(1 << 2);
}

/// `SymbolFlags` of the compiler.
pub mod symbols {
    use super::Flags;

    pub const TYPE_ALIAS: Flags = Flags(1 << 19);
    pub const ALIAS: Flags = Flags(1 << 21);
    pub const OPTIONAL: Flags = Flags(1 << 24);
    pub const TRANSIENT: Flags = Flags(1 << 25);
}

/// `CheckFlags` of the compiler: what else it says about a symbol that it has made.
pub mod checks {
    use super::Flags;

    pub const INSTANTIATED: Flags = Flags(1 << 0);
}

/// What a child is to its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Name,
    Type,
    Initializer,
    Body,
    Modifiers,
    Expression,
    Arguments,
    Left,
    OperatorToken,
    Right,
    ArgumentExpression,
    ObjectType,
    IndexType,
    PropertyName,
    ParameterName,
    ModuleSpecifier,
    ModuleReference,
    Attributes,
    OpeningElement,
    TagName,
    Tag,
    TypeArguments,
    Condition,
    DotDotDotToken,
    QuestionDotToken,
    Label,
    AsteriskToken,
    Constraint,
    DefaultType,
    NameType,
    TrueType,
    FalseType,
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
        (Part::Body, 268) => 3,
        (Part::Body, 177) => 4,
        (Part::Body, 178 | 179 | 220) => 5,
        (Part::Body, 263 | 219) => 6,
        (Part::Body, 175) => 7,
        (
            Part::Modifiers,
            244 | 170 | 283 | 263 | 264 | 232 | 265 | 266 | 345 | 267 | 273 | 346 | 278 | 271 | 177
            | 178 | 179 | 182 | 174 | 175 | 172 | 173 | 176 | 227 | 220 | 219 | 303 | 304 | 186
            | 268 | 272 | 279 | 169,
        ) => 0,
        (
            Part::Expression,
            168 | 171 | 246 | 248 | 254 | 255 | 256 | 297 | 258 | 245 | 284 | 235 | 239 | 212 | 213
            | 214 | 215 | 236 | 231 | 240 | 218 | 305 | 221 | 222 | 223 | 224 | 234 | 348 | 294
            | 349,
        ) => 0,
        (Part::Expression, 247 | 230 | 217 | 295) => 1,
        (Part::Expression, 250 | 251 | 278) => 2,
        (Part::Expression, 169) => 3,
        (Part::Arguments, 215) => 2,
        (Part::Arguments, 214) => 3,
        (Part::Left, 167) => 0,
        (Part::Left, 227) => 1,
        (Part::OperatorToken, 227) => 3,
        (Part::Right, 167) => 1,
        (Part::Right, 227) => 4,
        (Part::ArgumentExpression, 213) => 2,
        (Part::ObjectType, 200) => 0,
        (Part::IndexType, 200) => 1,
        (Part::PropertyName, 282 | 277) => 0,
        (Part::PropertyName, 209) => 1,
        (Part::ParameterName, 183) => 1,
        (Part::ModuleSpecifier, 273 | 346 | 343 | 279) => 2,
        (Part::ModuleReference, 272) => 2,
        (Part::Attributes, 301) => 0,
        (Part::Attributes, 206) => 1,
        (Part::Attributes, 287 | 286 | 268) => 2,
        (Part::Attributes, 273 | 346 | 343 | 279) => 3,
        (Part::OpeningElement, 285) => 0,
        (
            Part::TagName,
            287 | 286 | 288 | 336 | 322 | 337 | 334 | 326 | 327 | 328 | 329 | 330 | 325 | 339 | 324
            | 323 | 342 | 341 | 335 | 343 | 331 | 332 | 338 | 333 | 340,
        ) => 0,
        (Part::Tag, 216) => 0,
        (Part::TypeArguments, 215 | 184 | 234 | 187 | 287 | 286) => 1,
        (Part::TypeArguments, 214 | 216) => 2,
        (Part::TypeArguments, 206) => 3,
        (Part::Condition, 228) => 0,
        (Part::Condition, 249) => 1,
        (Part::DotDotDotToken, 209 | 203 | 295) => 0,
        (Part::DotDotDotToken, 170) => 1,
        (Part::QuestionDotToken, 212 | 213 | 214 | 216) => 1,
        (Part::Label, 253 | 252 | 257) => 0,
        (Part::AsteriskToken, 230) => 0,
        (Part::AsteriskToken, 263 | 175 | 219) => 1,
        (Part::Constraint, 337) => 1,
        (Part::Constraint, 169) => 2,
        (Part::DefaultType, 169) => 4,
        (Part::NameType, 201) => 2,
        (Part::TrueType, 195) => 2,
        (Part::FalseType, 195) => 3,
        _ => return None,
    })
}
