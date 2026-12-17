("(" @open ")" @close)
("[" @open "]" @close)
("{" @open "}" @close)
("[[" @open "]]" @close)
("((" @open "))" @close)
("\"" @open "\"" @close)

; $(cmd), $((math)), ${var}, <(cmd), >(cmd)
("$(" @open ")" @close)
("$((" @open "))" @close)
("${" @open "}" @close)
("<(" @open ")" @close)
(">(" @open ")" @close)

(rpm_macro_expansion
  "%{" @open
  "}" @close)

(if_statement
  "if" @open
  "fi" @close)

(case_statement
  "case" @open
  "esac" @close)

(do_group
  "do" @open
  "done" @close)
