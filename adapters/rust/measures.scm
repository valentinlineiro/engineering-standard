; What CC-1 measures: functions, the constructs that nest, and the decisions
; that add a path. A `match` nests; its arms after the first decide.
[(function_item) (function_signature_item)] @function
(closure_expression) @closure
[(if_expression) (for_expression) (while_expression) (loop_expression)] @branch
(match_expression) @nest
(match_block (match_arm) @arm)
(match_pattern condition: (_) @decision)
(let_declaration alternative: (_) @decision)
(binary_expression operator: ["&&" "||"] @decision)
(let_chain "&&" @decision)
