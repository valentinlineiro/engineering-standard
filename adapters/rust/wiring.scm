; What a unit declares and passes around: LAY-2 and UT-1.
[(trait_item) (struct_item) (enum_item) (union_item) (type_item)] @declaration
(function_item) @function
(impl_item trait: (_)) @implementation
(arguments) @arguments
(let_declaration value: (_)) @binding
(use_declaration argument: (_) @use)
[(scoped_identifier) (scoped_type_identifier)] @path

; What a crate declares by `extern`, and what an attribute adds or starts.
(extern_crate_declaration) @use
(attribute) @attribute
