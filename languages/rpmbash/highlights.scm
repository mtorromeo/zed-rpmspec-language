; Based on tree-sitter-bash's queries/highlights.scm (MIT)
;
; RPM macros and conditionals are left uncaptured so the rpmspec layer's
; highlights show through.

; =============================================================================
; LITERALS
; =============================================================================

[
  (string)
  (raw_string)
  (ansi_c_string)
  (translated_string)
  (heredoc_body)
  (heredoc_start)
  (heredoc_end)
] @string

(regex) @string.regex

[
  (number)
  (file_descriptor)
] @number

(comment) @comment

; =============================================================================
; COMMANDS
; =============================================================================

; Command names: make, install, sed, find, ...
(command_name
  (word) @function)

(function_definition
  name: (word) @function)

; Flags: -p, -Dpm, --prefix=/usr, ...
((command
  argument: (word) @constant)
  (#match? @constant "^-"))

((command
  argument: (concatenation
    .
    (word) @constant))
  (#match? @constant "^-"))

; =============================================================================
; VARIABLES
; =============================================================================

(variable_name) @variable

(special_variable_name) @variable.special

(simple_expansion
  "$" @punctuation.special)

(expansion
  "${" @punctuation.special
  "}" @punctuation.special)

(command_substitution
  "$(" @punctuation.special
  ")" @punctuation.special)

(arithmetic_expansion
  [
    "$(("
    "$["
    "))"
    "]"
  ] @punctuation.special)

; =============================================================================
; KEYWORDS
; =============================================================================

[
  "export"
  "function"
  "unset"
  "local"
  "declare"
  "readonly"
  "typeset"
] @keyword

[
  "case"
  "do"
  "done"
  "elif"
  "else"
  "esac"
  "fi"
  "for"
  "if"
  "in"
  "select"
  "then"
  "until"
  "while"
] @keyword

(test_operator) @operator

; =============================================================================
; OPERATORS AND PUNCTUATION
; =============================================================================

[
  "&&"
  "||"
  "|"
  "|&"
  "&"
  ">"
  ">>"
  ">&"
  ">&-"
  ">|"
  "&>"
  "&>>"
  "<"
  "<<"
  "<<-"
  "<<<"
  "<&"
  "<&-"
  "="
  "+="
  "=="
  "!="
  "=~"
  "!"
] @operator

[
  ";"
  ";;"
] @punctuation.delimiter

[
  "("
  ")"
  "(("
  "))"
  "["
  "]"
  "[["
  "]]"
] @punctuation.bracket

; Per node, so the "}" of an RPM %{macro} keeps rpmspec's highlight
(compound_statement
  [
    "{"
    "}"
  ] @punctuation.bracket)

(brace_expression
  [
    "{"
    "}"
  ] @punctuation.bracket)

; Globs: *.la (no glob node, so the whole word is colored)
((word) @string.regex
  (#match? @string.regex "[*?]"))
