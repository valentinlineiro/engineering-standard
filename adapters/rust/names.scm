; The names a source declares. @grouping: a module or a type.
(mod_item name: (identifier) @grouping)
(struct_item name: (type_identifier) @grouping)
(enum_item name: (type_identifier) @grouping)
(union_item name: (type_identifier) @grouping)
(trait_item name: (type_identifier) @grouping)
(type_item name: (type_identifier) @grouping)

(function_item name: (identifier) @name)
(function_signature_item name: (identifier) @name)
(const_item name: (identifier) @name)
(static_item name: (identifier) @name)
(enum_variant name: (identifier) @name)
(field_declaration name: (field_identifier) @name)
(macro_definition name: (identifier) @name)
(const_parameter name: (identifier) @name)
(type_parameter name: (type_identifier) @name)
(associated_type name: (type_identifier) @name)
(lifetime_parameter name: (lifetime (identifier) @name))
(for_lifetimes (lifetime (identifier) @name))
(use_as_clause alias: (identifier) @name)
(extern_crate_declaration alias: (identifier) @name)

; @pattern: every identifier in it that starts lowercase is bound.
(let_declaration pattern: (_) @pattern)
(let_condition pattern: (_) @pattern)
(parameter pattern: (_) @pattern)
(match_arm pattern: (match_pattern) @pattern)
(for_expression pattern: (_) @pattern)
(closure_parameters (_) @pattern)

; @body: a macro body is not parsed, its declarations are read by keyword.
(token_tree) @body
