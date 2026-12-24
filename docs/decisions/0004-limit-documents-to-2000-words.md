---
status: proposed
date: 2026-12-24
---
# Limit documents to 2000 words

## Context and Problem Statement

A document the human cannot read in one sitting is not supervised. The constitution had grown to about 4000 words. No published standard sets a length.

## Considered Options

- No limit, left to the judge: the judge is not calibrated.
- 200 lines, as FMT-1 sets for code: a Markdown paragraph can be one line, so it is easy to satisfy without being shorter.
- 2000 words, about ten minutes of reading.

## Decision Outcome

2000 words (DOC-9). The constitution is split by topic to meet it. Splitting a file satisfies the rule without reducing what there is to read; that is accepted, since each part can be read on its own.
