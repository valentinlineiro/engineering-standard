# Access and governance rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Who holds what
The **owners** are the people the ownership file on the main branch names as owners; a bot it lists is not one. Only they give the approvals the constitution asks of the human.

A **resource** is what the product is built or run from: its repositories, those `e2e.lock`, `docs/product.md` or a description names included, its infrastructure repository, [production](data.md), where artifacts are published, where secrets are stored, its registers, and the accounts that control these, the domain included. An **identity** is who or what a platform grants access to: a person, an agent or an automation job. A token or key that outlasts a run and gives sensitive access is listed as an identity too. **Sensitive access** is access the platform of a resource grants, not one through the product's own operations, to write its configuration or data, approve, administer, or read a secret or data that is not public.

The file `access` at the root lists the resources and every sensitive access: identity, its kind, resource, access and reason. The access is `read`, `write`, `approve` or `administer`. It is read from the change under review, which CTL-1 holds until an owner approves it, and at `nightly` from main.

An **access adapter** states, for one platform, how identities, their access, their second factor and the protections are observed, and which access each of its roles is. A step outside the run observes and writes what it saw where the builder cannot write; the rules read that, at most 24 hours old. What a platform does not report, an owner attests in `access`, dated at most 90 days earlier.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| ACC-1 | A | pr | a sensitive access observed that `access` does not declare; a line not observed 7 days after it reached main; access neither observed nor attested | 0 |
| ACC-2 | A | pr | a person with sensitive access and no second factor | 0 |
| ACC-3 | A | pr | a main or [LTS](release.md) branch or release tag of a repository of the product that can be rewritten or deleted, a way into such a branch that skips the gate on the merge result, or an identity that can bypass either | 0 |
| ACC-4 | A | pr | an identity, other than an owner's own that only that person uses and the deployment applying the description, that can approve as the human or administer a resource | 0 |
| ACC-5 | A | pr | an agent environment or automation job that can use a person's credential, or an identity more than one person uses | 0 |
| ACC-6 | A | pr | a repository of the product that `access` does not list, whose `standard-version` names no release, or whose main does not require the gate | 0 |

All of them also run at `nightly`. None stops a change whose [source](work.md) is an incident or a vulnerability entry, or one that changes only `access` or an access adapter. To bypass is to act against a protection while it is on: an owner can always turn one off, and ACC-3 sees that it is off. There are no exceptions.

A second person is not required: an independent run judges each change ([AGT-7](agents.md)) and an owner approves intent (CTL-1).

## Basis
| source | used for | rules |
|---|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) 2026.08.28: AC-01 to AC-03, GV-01, GV-04, QA-04 | second factor, least privilege, protected main, members with access, review before access, several repositories | ACC-1 to ACC-4, ACC-6 |
| [SLSA](https://slsa.dev/spec/v1.2/source-requirements) 1.2, Source Track | continuous history and controls on protected references | ACC-3 |
| [NIST agent identity tenets](https://labs.cloudsecurityalliance.org/research/csa-research-note-nist-agent-identity-design-tenets-20261109/), proposed | distinct identities, no combined conflicting privileges | ACC-4, ACC-5 |

OSPS QA-07 and SLSA Source Level 4, two people per change, are not claimed: they ask a person to approve each change.
