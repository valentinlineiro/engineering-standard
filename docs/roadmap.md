# Roadmap

## Roadmap

In order.

1. Checks for the documentation rules, with fixtures, run on this repository. Goal G-1. Work item: #2.
2. Document templates, taken from this repository's documents. Goal G-2. Work item: #3.
3. A gate that knows every rule and reports each as passed, failed or not assessed, by phase. Goal G-1. Work item: #5.
4. Rules for the cross-cutting topics the constitution does not cover yet, such as security and observability, listed as pending until a check exists. Goal G-1. Work item: #6.
5. Checks that need no language adapter, before the language-bound ones: size and run time; the form of the change record; open changes and spend; the agent environment. Goal G-1. Work item: #63.
6. A Rust adapter, rule by rule, run on `gates/`: code and test rules first, then the command-line and file surface adapters it needs. Goal G-1. Work item: #5.
7. A read-only scan of a repository with a report of each rule's state, and evidence and a fix for each failure, proven first on the owner's repositories. Goal G-2. Work item: #64.
8. A pilot on one product. Goal G-2. Work item: #15.
9. Calibration sets for the judge rubrics. Goal G-1. Work item: #4.
10. The agent loop, from an event to a verified delivery, with what is learned fed back to the project or the standard. Goal G-1. Work item: #18.
11. The full cycle: end to end, release, ship and nightly checks. Goal G-1. Work item: #16.
12. What a product needs to adopt the standard: versioning and a licence. Goal G-2. Work item: #6.

---

Structure derived from [req42](https://github.com/Hruschka/req42-framework) 2.0.2 by Peter Hruschka and Gernot Starke, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), with sections cut and added; this document is under the same licence.
