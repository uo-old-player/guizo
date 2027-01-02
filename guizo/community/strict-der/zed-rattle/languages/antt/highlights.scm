; Syntax highlighting for AnTT in Zed (adapted from antt/editors/tree-sitter/queries/highlights.scm)

; What a name is depends on its scope, so these go by its spelling.
([(name) (projection)] @type
 (#match? @type "^\\.?[A-Zℕℤℚℝ]"))
((name) @operator
 (#not-match? @operator "\\w|[[:lower:][:upper:]«'ℕℤℚℝℓ]"))
((projection) @property
 (#not-match? @property "^\\.[A-Zℕℤℚℝ]"))

(keyword) @keyword
(sort) @operator
(sign) @operator
((sort) @type.builtin
 (#any-of? @type.builtin "𝕀" "𝔽"))

; After `let`, `instance` is a mark.
((keyword) @keyword.let . (name) @keyword . (name)
 (#eq? @keyword.let "let")
 (#eq? @keyword "instance"))

(signature
  name: (name) @function
  (#not-match? @function "^[A-Zℕℤℚℝ]"))
(ruleset_declaration name: (name) @function)
(data_declaration name: (name) @type)
(record_declaration name: (name) @type)
(module_declaration name: (name) @type)
(mod_declaration name: (name) @type)

[(numeral) (byte)] @number
(text) @string
[(comment) (block_comment)] @comment
[(hole) "{!" "!}"] @punctuation.special

["(" ")" "{" "}" "[" "]" "⦃" "⦄"] @punctuation.bracket
["." "," ";"] @punctuation.delimiter
