//! The tokens of Dart.

macro_rules! tokens {
    ($($(#[$note:meta])* $name:ident = $text:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum T {
            $($(#[$note])* $name),*
        }

        impl T {
            /// How the token is written, or what it is called in a message.
            pub fn text(self) -> &'static str {
                match self {
                    $(T::$name => $text),*
                }
            }
        }
    };
}

tokens! {
    End = "the end of the file",
    /// Every word that is not reserved, also `late`, `async` or `Function`.
    Name = "a name",
    Number = "a number",
    /// A whole string without interpolation.
    Str = "a string",
    // The pieces of a string with interpolation; ordinary tokens stand between them.
    StrBegin = "a string",
    StrMiddle = "a string",
    StrEnd = "a string",
    /// A body that was stepped over, with its braces.
    Skipped = "a body",
    Odd = "a character that is no Dart",

    LParen = "(",
    RParen = ")",
    LBracket = "[",
    RBracket = "]",
    LBrace = "{",
    RBrace = "}",
    /// The beginning of an interpolation with braces.
    Interpolation = "${",
    Semicolon = ";",
    Comma = ",",
    Dot = ".",
    DotDot = "..",
    Dots = "...",
    DotsQuestion = "...?",
    Question = "?",
    QuestionDot = "?.",
    QuestionDotDot = "?..",
    QuestionQuestion = "??",
    QuestionQuestionEq = "??=",
    Colon = ":",
    Eq = "=",
    EqEq = "==",
    Arrow = "=>",
    Bang = "!",
    BangEq = "!=",
    And = "&",
    AndAnd = "&&",
    AndEq = "&=",
    Or = "|",
    OrOr = "||",
    OrEq = "|=",
    Caret = "^",
    CaretEq = "^=",
    Plus = "+",
    PlusPlus = "++",
    PlusEq = "+=",
    Minus = "-",
    MinusMinus = "--",
    MinusEq = "-=",
    Star = "*",
    StarEq = "*=",
    Slash = "/",
    SlashEq = "/=",
    Percent = "%",
    PercentEq = "%=",
    Tilde = "~",
    TildeSlash = "~/",
    TildeSlashEq = "~/=",
    Lt = "<",
    LtEq = "<=",
    LtLt = "<<",
    LtLtEq = "<<=",
    /// Always alone, because `>>` may close two lists of type arguments. The parser puts the next five together.
    Gt = ">",
    GtEq = ">=",
    GtGt = ">>",
    GtGtEq = ">>=",
    GtGtGt = ">>>",
    GtGtGtEq = ">>>=",
    At = "@",
    Hash = "#",

    Assert = "assert",
    Break = "break",
    Case = "case",
    Catch = "catch",
    Class = "class",
    Const = "const",
    Continue = "continue",
    Default = "default",
    Do = "do",
    Else = "else",
    Enum = "enum",
    Extends = "extends",
    False = "false",
    Final = "final",
    Finally = "finally",
    For = "for",
    If = "if",
    In = "in",
    Is = "is",
    New = "new",
    Null = "null",
    Rethrow = "rethrow",
    Return = "return",
    Super = "super",
    Switch = "switch",
    This = "this",
    Throw = "throw",
    True = "true",
    Try = "try",
    Var = "var",
    Void = "void",
    While = "while",
    With = "with",
}

impl T {
    /// Is this a piece of a string that has more behind it?
    pub fn goes_on(self) -> bool {
        matches!(self, T::StrBegin | T::StrMiddle)
    }

    /// Is this a string or a piece of one?
    pub fn is_text(self) -> bool {
        self.goes_on() || matches!(self, T::Str | T::StrEnd)
    }

    pub fn is_reserved(self) -> bool {
        self as u8 >= T::Assert as u8
    }

    /// The token of a word; words that are not reserved are names.
    pub fn of_word(word: &[u8]) -> T {
        match word {
            b"assert" => T::Assert,
            b"break" => T::Break,
            b"case" => T::Case,
            b"catch" => T::Catch,
            b"class" => T::Class,
            b"const" => T::Const,
            b"continue" => T::Continue,
            b"default" => T::Default,
            b"do" => T::Do,
            b"else" => T::Else,
            b"enum" => T::Enum,
            b"extends" => T::Extends,
            b"false" => T::False,
            b"final" => T::Final,
            b"finally" => T::Finally,
            b"for" => T::For,
            b"if" => T::If,
            b"in" => T::In,
            b"is" => T::Is,
            b"new" => T::New,
            b"null" => T::Null,
            b"rethrow" => T::Rethrow,
            b"return" => T::Return,
            b"super" => T::Super,
            b"switch" => T::Switch,
            b"this" => T::This,
            b"throw" => T::Throw,
            b"true" => T::True,
            b"try" => T::Try,
            b"var" => T::Var,
            b"void" => T::Void,
            b"while" => T::While,
            b"with" => T::With,
            _ => T::Name,
        }
    }
}

pub fn is_name_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$'
}

pub fn is_name_part(c: u8) -> bool {
    is_name_start(c) || c.is_ascii_digit()
}
