# Usability rules

Part of the [engineering constitution](rules.md); its conventions apply here.

In this part, a **user interface** is anything through which a person operates the product, used by a [critical journey](accessibility.md) or not. A **destructive operation** is one of a surface or a user interface after which something a person or consumer stored can no longer be read through the product, hiding or flagging it included, or is overwritten with a value they did not choose; a change of several things in one call is destructive too when no other call sets their earlier values back. What the product can rebuild, such as a [derived store](data.md), does not count. It is **undoable** when an operation of the product brings back what was lost for at least 7 days.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| USE-1 | A | pr | a destructive operation of a surface that its [interface description](interfaces.md) does not mark destructive | 0 |
| USE-2 | A | rc | a destructive operation a person does through a user interface that is neither undoable nor completed only after a separate step that names what will be lost | 0 |
| USE-3 | A | pr | a destructive operation whose targets the caller does not name one by one, such as by a filter or "all", that is neither undoable nor offers a preview and refuses to run unless the caller confirms what the preview showed | 0 |

USE-2 and USE-3 are met only by tests that show, for what applies:

- undoable: after the operation, with the clock advanced 7 days, the undo leaves the state equal to what it was;
- separate step: nothing has changed before it, and it shows the name of the target, or how many there are;
- preview: it returns the targets or their number and changes nothing; the operation is refused without a value the preview returned, and refused when the targets have changed since.

A call to a surface that names its one target needs no further confirmation. In a user interface, a command line included, the separate step may be an option or an input that names the target. Erasing a person ([DATA-7](data.md)) is not made undoable and is not a bulk operation: it needs only that call or that step. What a timer or a retention period removes is not an operation of a surface or a user interface. A surface adapter states how a description marks an operation destructive; a language or store adapter, how a loss is recognised; a user interface adapter, how the separate step is. Where an adapter cannot, the rule is not-assessed. No rule accepts an exception.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| ISO/IEC 25010:2023, user error protection, read through [arc42](https://quality.arc42.org/qualities/user-error-protection) | protecting users against operation errors | USE-1 to USE-3 |
| [Command Line Interface Guidelines](https://clig.dev/) | confirming what is dangerous; a dry run | USE-2, USE-3 |
| [WCAG 2.2](https://www.w3.org/TR/WCAG22/), 3.3.4 | reversible, or confirmed before it is final; its third option, checking the input, is cut, because a deletion has none to check | USE-2 |

Added, because none of these sets it: the 7 days, and marking the operation.
