; What UT-4 judges in a unit test: control flow in a test body, and state a
; module keeps and changes. Rust has no test inheritance.
[(if_expression) (match_expression) (for_expression) (while_expression)
 (loop_expression)] @flow
(let_declaration alternative: (_)) @flow
(static_item) @static
((macro_invocation
   macro: [(identifier) @name (scoped_identifier name: (identifier) @name)]) @local
 (#eq? @name "thread_local"))
