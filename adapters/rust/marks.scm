; @attribute is judged by its words: see `attributes.rs`.
(attribute) @attribute

; @silenced: a comment that tells a scanner or a coverage tool to look away.
((line_comment) @silenced
  (#match? @silenced "ast-grep-ignore|gitleaks:allow|LCOV_EXCL|GRCOV_EXCL"))
((block_comment) @silenced
  (#match? @silenced "ast-grep-ignore|gitleaks:allow|LCOV_EXCL|GRCOV_EXCL"))
; The unchecked cast, called: a macro of the same name checks what it casts.
((call_expression
   function: [(identifier) @silenced
              (scoped_identifier name: (identifier) @silenced)
              (generic_function function: (identifier) @silenced)
              (generic_function
                function: (scoped_identifier name: (identifier) @silenced))])
  (#any-of? @silenced "transmute" "transmute_copy"))

; @skipped: work left for later.
((line_comment) @skipped (#match? @skipped "(?i)\\b(todo|fixme)\\b"))
((block_comment) @skipped (#match? @skipped "(?i)\\b(todo|fixme)\\b"))
((macro_invocation
   macro: [(identifier) @skipped (scoped_identifier name: (identifier) @skipped)])
  (#eq? @skipped "todo"))

(integer_literal) @number
(float_literal) @number
