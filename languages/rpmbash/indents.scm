; config.toml handles the indent, these let fi/done find their block
(_
  "{"
  "}" @end) @indent

(_
  "("
  ")" @end) @indent

(if_statement) @start.if

(elif_clause) @start.elif

(else_clause) @start.else

(for_statement) @start.for

(c_style_for_statement) @start.for

(while_statement) @start.while
