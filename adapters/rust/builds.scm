; What may build a value (CMP-1), and what a shared unit may not hold (MOD-1).
(struct_expression) @literal
(identifier) @value
(function_item) @function
(static_item (mutable_specifier)) @state

; A type written where one of its functions is called.
(scoped_identifier path: (generic_type type: (type_identifier) @typed))
(scoped_identifier path: (bracketed_type (type_identifier) @typed))
(scoped_identifier path: (bracketed_type (qualified_type type: (type_identifier) @typed)))

; Control flow that CC-1 does not count (CMP-1): errors, iteration, conditions.
(try_expression) @flow
(binary_expression operator: ["&&" "||"]) @flow
(call_expression
  function: (field_expression field: (field_identifier) @flow)
  (#any-of? @flow "unwrap" "unwrap_or" "unwrap_or_default" "unwrap_or_else" "expect" "ok" "or" "or_else" "and_then" "map" "map_err" "filter" "filter_map" "flat_map" "fold" "for_each" "iter" "into_iter" "collect" "then" "then_some"))
(macro_invocation
  macro: (identifier) @flow
  (#any-of? @flow "matches" "assert" "assert_eq" "assert_ne" "cfg" "select"))

; Every call, to tell what a double may not do (DBL-1).
(call_expression function: (_) @call)
(macro_invocation macro: (_) @call)
