# Access and governance rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Who holds what
The **owners** are the people the ownership file names. Only they give the approvals the constitution asks of the human.

A **resource** is what the product is built or run from: its repositories, its infrastructure repository, [production](data.md), where artifacts are published, where secrets are stored, its registers, and the accounts that control these, the domain included. An **identity** is what a platform authenticates: a person's, an agent's or an automation job's. **Sensitive access** is writing, approving or administering a resource, or reading a secret or data that is not public.

The file `access` at the root lists every sensitive access: identity, resource, access and reason. Giving one is a change to it, approved as CTL-1 asks before the access is given. What is declared and not yet observed is not a difference.

An **access adapter** states, for one platform, how identities, their access, their second factor and the protections are observed. It observes with a credential that cannot change them.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| ACC-1 | A | pr | a sensitive access observed that `access` does not declare, or access that cannot be observed | 0 |
| ACC-2 | A | pr | a person with sensitive access and no second factor | 0 |
| ACC-3 | A | pr | a main branch or release tag that can be rewritten or deleted, a way into main that skips the gate on the merge result, or an identity that can bypass either | 0 |
| ACC-4 | A | pr | an identity that is not an owner's and can approve as the human or administer a resource | 0 |
| ACC-5 | A | pr | an identity used by more than one person, or by a person and an agent or automation job | 0 |
| ACC-6 | A | pr | a repository of the product that does not adopt the standard | 0 |

ACC-1 and ACC-3 also run at `nightly`. An owner can always turn a protection off; ACC-3 sees that it is off. There are no exceptions.

A second person is not required: an independent run judges each change ([AGT-7](agents.md)) and an owner approves intent (CTL-1).

## Basis
| source | used for | rules |
|---|---|---|
| [OSPS Baseline](https://baseline.openssf.org/versions/2026-08-28) 2026.08.28: AC-01 to AC-03, GV-01, GV-04, QA-04 | second factor, least privilege, protected main, members with access, review before access, several repositories | ACC-1 to ACC-4, ACC-6 |
| [SLSA](https://slsa.dev/spec/v1.2/source-requirements) 1.2, Source Track | continuous history and controls on protected references | ACC-3 |
| [NIST agent identity tenets](https://labs.cloudsecurityalliance.org/research/csa-research-note-nist-agent-identity-design-tenets-20261109/), proposed | distinct identities, no combined conflicting privileges | ACC-4, ACC-5 |

OSPS QA-07 and SLSA Source Level 4, two people per change, are not claimed: they ask a person to approve each change.
