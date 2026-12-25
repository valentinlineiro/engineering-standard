# Usability rules

Part of the [engineering constitution](rules.md); its conventions apply here.

A **destructive operation** removes something a person or consumer stored, or changes several such things in one call. It is **undoable** when an operation of the product brings back what it removed or changed for at least 7 days. A **user interface** is the one [accessibility](accessibility.md) defines.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| USE-1 | A | pr | an operation that removes stored data, or changes several items in one call, that its [interface description](interfaces.md) does not mark destructive | 0 |
| USE-2 | A | rc | a destructive operation a person does through a user interface that is neither undoable nor completed only after a separate step that names what will be lost | 0 |
| USE-3 | A | pr | a destructive operation whose targets the caller does not name one by one, such as by a filter or "all", that is neither undoable nor offers a preview that changes nothing and refuses to run unless the caller confirms what it affects | 0 |

A call through a machine interface that names its one target needs no confirmation. USE-2 and USE-3 are met only by a test that shows it. Erasing personal data ([DATA-7](data.md)) is not made undoable, so it confirms. What a timer or a retention period removes is not an operation of a person or consumer. A surface adapter states how a description marks an operation destructive; a language or store adapter, how a removal or a change of several items is recognised. A user interface adapter states how the separate step is recognised. Where an adapter cannot, the rule is not-assessed. No rule accepts an exception.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| ISO/IEC 25010:2023, user error protection, read through [arc42](https://quality.arc42.org/qualities/user-error-protection) | protecting users against operation errors | USE-1 to USE-3 |
| [Command Line Interface Guidelines](https://clig.dev/) | confirming what is dangerous; a dry run | USE-2, USE-3 |
| [WCAG 2.2](https://www.w3.org/TR/WCAG22/), 3.3.4 | reversible, or confirmed before it is final | USE-2 |

Added, because none of these sets it: the 7 days, and marking the operation.
