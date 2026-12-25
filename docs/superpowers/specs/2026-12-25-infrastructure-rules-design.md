# Infrastructure and configuration rules: design

## Intent
What runs in production is what was reviewed. A change made another way is seen, and the system stops on it.

## Approaches
- **A. Declared and watched (chosen).** Production is described, only the deployment applies it, and a difference stops.
- **B. Full GitOps.** An agent also reverts differences: it imposes a tool and can undo an emergency repair.
- **C. Description only.** A change by hand goes unnoticed.

## Design
A new part, `constitution/infrastructure.md`.

- The **description** is the files that declare production: resources, their versions and configuration. It is in the product's tree, or in one infrastructure repository the product names, which adopts the standard.
- An **infrastructure adapter** states, for one tool or platform, how a description is validated and applied, how production is observed, and which kinds of resource it observes.
- Production is observed by reading it, never from what the apply reported.
- A change by hand is allowed in an emergency. It is an **incident** (added to the definition in `operation.md`), so OPS-6 asks a change answering it within 7 days.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| INF-1 | A | pr | a description that does not validate, names anything by a moving reference, declares one resource twice, or lacks or fails the schema of a configuration value the product reads | 0 |
| INF-2 | A | ship | a difference between observed production and the description last applied, or production that cannot be observed; a resource of an observed kind that the description does not declare is a difference. Also nightly | 0 |
| INF-3 | A | rc | a description that fails to create the environment from nothing, or that changes something when applied a second time | 0 |
| INF-4 | A | pr | an agent environment, or a pipeline that runs unmerged code, that can write production | 0 |
| INF-5 | A | pr | a resource added to the description without a justification in the change record | 0 |

- A difference that an incident entry names does not stop the deployment that answers it.
- Configuration that changes behaviour changes through the description, feature flags included.
- A product that states `Deploys: nothing` passes all of them.
- Exceptions: none.
- ADR 0025, `pending-rules`, coverage pages.

## Non-goals
Reverting differences automatically; choosing a tool or a provider; who among people holds access (Access and governance); a layout for infrastructure repositories (`Open` already lists profiles).

## Sources
OpenGitOps 1.0.0; NIST SP 800-53 CM-2, CM-3, CM-6 (read from a mirror, csf.tools); DORA version control; Twelve-Factor III; Google SRE, release engineering and configuration design. An existing Ansible setup of the owner: idempotent apply, verification independent of the apply, pinned versions.

## After review
Where this differs from the design above, `constitution/infrastructure.md` holds.

- INF-2 no longer stops the repair: answering an incident, unobservable production, or a failed apply.
- INF-2 compares with the description of the last completed deployment of a final version, so an unreviewed apply is a difference.
- Self-change can be declared within bounds; data the product keeps is not a write; secrets are declared by name.
- The description declares removals; removing a store's resource falls under DATA-10.
- The adapter must compare every kind the deployment can create.
- A shared repository covers all its products; `docs/product.md` names it.
- INF-3 starts from what the adapter lists as existing before, in a disposable environment.
