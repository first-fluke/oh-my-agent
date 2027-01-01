// Written by scripts/typescript.ts from tsrs 7.1.1. Do not edit.

use super::{Flags, Kind};

/// The version that everything in this folder was read from.
pub const VERSION: &str = "7.1.1";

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
    pub const UNDEFINED_KEYWORD: Kind = Kind(156);
    pub const QUALIFIED_NAME: Kind = Kind(167);
    pub const COMPUTED_PROPERTY_NAME: Kind = Kind(168);
    pub const TYPE_PARAMETER: Kind = Kind(169);
    pub const PARAMETER: Kind = Kind(170);
    pub const DECORATOR: Kind = Kind(171);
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
    pub const DELETE_EXPRESSION: Kind = Kind(221);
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
    pub const JS_DOC_LINK: Kind = Kind(319);
    pub const JS_DOC_LINK_CODE: Kind = Kind(320);
    pub const JS_DOC_LINK_PLAIN: Kind = Kind(321);
    pub const JS_DOC_PARAMETER_TAG: Kind = Kind(333);
    pub const JS_DOC_PROPERTY_TAG: Kind = Kind(340);
    pub const JS_DOC_SEE_TAG: Kind = Kind(339);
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
