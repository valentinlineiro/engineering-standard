; What stops a run without a typed error, and what errors declare (ERR-1).
(macro_invocation
  macro: [(identifier) @raised (scoped_identifier name: (identifier) @raised)]
  (#any-of? @raised "panic" "unreachable" "todo" "unimplemented"))
(call_expression
  function: (field_expression field: (field_identifier) @raised)
  (#any-of? @raised "unwrap" "expect"))
(scoped_identifier
  path: (identifier) @_holder
  name: (identifier) @raised
  (#any-of? @_holder "Option" "Result")
  (#any-of? @raised "unwrap" "expect"))
(function_item return_type: (_) @returned)
(function_signature_item return_type: (_) @returned)
(type_item) @alias
((function_item name: (identifier) @code)
  (#eq? @code "code"))
