; @attribute and @body are judged by their words: see `marks.rs`.
(attribute) @attribute
(token_tree) @body

; @silenced: a comment that tells a scanner or a coverage tool to look away.
((line_comment) @silenced
  (#match? @silenced "ast-grep-ignore|gitleaks:allow|LCOV_EXCL|GRCOV_EXCL"))
((block_comment) @silenced
  (#match? @silenced "ast-grep-ignore|gitleaks:allow|LCOV_EXCL|GRCOV_EXCL"))
((identifier) @silenced (#any-of? @silenced "transmute" "transmute_copy"))

; @skipped: work left for later.
((line_comment) @skipped (#match? @skipped "(?i)\\b(todo|fixme)\\b"))
((block_comment) @skipped (#match? @skipped "(?i)\\b(todo|fixme)\\b"))
((macro_invocation macro: (identifier) @skipped) (#eq? @skipped "todo"))

(integer_literal) @number
(float_literal) @number
