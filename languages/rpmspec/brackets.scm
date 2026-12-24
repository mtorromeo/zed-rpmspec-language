; Not matched: the "(" in Requires(post): and %config(...) is part of the token

("%{" @open "}" @close)
("%(" @open ")" @close)
("%[" @open "]" @close)

("(" @open ")" @close)

; %files brace expansion: {a,b}
(brace_expansion
  "{" @open
  "}" @close)

("\"" @open "\"" @close)

; Only the named statement nodes, hidden variants fold into their parent
(if_statement
  "%if" @open
  "%endif" @close)

(ifarch_statement
  [
    "%ifarch"
    "%ifnarch"
  ] @open
  "%endif" @close)

(ifos_statement
  [
    "%ifos"
    "%ifnos"
  ] @open
  "%endif" @close)
