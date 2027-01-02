; Syntax highlighting queries for Rattle (compatible with Zed & standard Tree-sitter)

; ---- Comments & Doc Comments
(line_comment) @comment
((line_comment) @comment.doc
  (#match? @comment.doc "^//[/!]"))
(block_comment) @comment
((block_comment) @comment.doc
  (#match? @comment.doc "^/\\*[\\*!]"))

; ---- Literals
(boolean_literal) @boolean
(integer_literal) @number
(float_literal) @number
(char_literal) @string
(string_literal) @string
(raw_string_literal) @string

; ---- Types & Primitives
(primitive_type) @type.builtin
(type_identifier) @type
((identifier) @type
  (#match? @type "^[A-Z][a-zA-Z0-9_]*$"))
((identifier) @constant
  (#match? @constant "^[A-Z][A-Z0-9_]+$"))

; ---- Attributes
(attribute_item) @attribute
(inner_attribute_item) @attribute

; ---- Identifiers, Fields, Parameters, Lifetimes & Labels
(self) @variable.special
(super) @keyword
(crate) @keyword
(lifetime) @lifetime
(label) @label
(metavariable) @variable.special

(field_declaration name: (identifier) @property)
(ghost_field_declaration name: (identifier) @property)
(field_initializer field: (identifier) @property)
(shorthand_field_initializer (identifier) @property)
(field_expression field: (identifier) @property)

(enum_variant name: (identifier) @constructor)

; ---- Functions & Macros
(function_item name: (identifier) @function)
(function_signature_item name: (identifier) @function)
(call_expression
  function: (identifier) @function)
(call_expression
  function: (scoped_identifier name: (identifier) @function))
(call_expression
  function: (field_expression field: (identifier) @function.method))
(macro_definition name: (identifier) @function.macro)
(macro_invocation
  macro: (identifier) @function.macro
  "!" @function.macro)
(macro_invocation
  macro: (scoped_identifier name: (identifier) @function.macro)
  "!" @function.macro)
(prove_statement
  "prove" @keyword
  "!" @keyword)

; ---- Rattle Contract & Verification Keywords
(clause_keyword) @keyword
(contract_clause name: (identifier) @label)
(prove_statement name: (identifier) @label)
(ghost_item name: (identifier) @type)
(level_parameter "level" @keyword name: (identifier) @type)
(logic_predicate "logic" @keyword name: (identifier) @type)
(pin_modifier "pin" @keyword)
(field_declaration "pin" @keyword)
(ordered_field_declaration_list "pin" @keyword)

; ---- Keywords
[
  "as"
  "asm"
  "async"
  "await"
  "break"
  "const"
  "continue"
  "dyn"
  "else"
  "enum"
  "extern"
  "fn"
  "for"
  "ghost"
  "if"
  "impl"
  "in"
  "let"
  "loop"
  "macro_rules"
  "match"
  "mod"
  "move"
  "mut"
  "pub"
  "ref"
  "return"
  "static"
  "struct"
  "trait"
  "type"
  "unsafe"
  "use"
  "where"
  "while"
] @keyword

; ---- Operators
[
  "+"
  "-"
  "*"
  "/"
  "%"
  "="
  "+="
  "-="
  "*="
  "/="
  "%="
  "&="
  "|="
  "^="
  "<<="
  ">>="
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "!"
  "&"
  "|"
  "^"
  "<<"
  ">>"
  ".."
  "..="
  "->"
  "=>"
  "?"
  "@"
] @operator

; ---- Punctuation
[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  ","
  "."
  ":"
  "::"
  ";"
] @punctuation.delimiter
