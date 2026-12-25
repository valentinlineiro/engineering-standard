# Access and governance rules: design

## Intent
Only the owners decide, and nobody, person or agent, holds access that they did not give. An access that appears another way is seen, and the system stops on it.

## Approaches
- **A. Declared and watched (chosen).** A control file declares who holds which access; more than that, observed, blocks.
- **B. Properties only.** Second factor, protected main, agents without administration: an extra access goes unseen.
- **C. Two people per change.** Meets OSPS QA-07 and SLSA Source L4, ends human on the loop and needs a second person.

## Design
A new part, `constitution/access.md`.

- The **owners** are the people the ownership file names. Only they give the approvals the constitution asks of the human.
- A **resource** is what the product is built or run from: its repositories, its infrastructure repository, production, where artifacts are published, where secrets are stored, its registers, and the accounts that control these, the domain included.
- An **identity** is what a platform authenticates: a person's, an agent's or an automation job's.
- **Sensitive access** is writing, approving, administering, or reading a secret or data that is not public.
- The file `access` at the root, a control path, lists for every identity with sensitive access: identity, resource, access, reason. Giving access is a change to it, which CTL-1 asks an owner to approve, before the access is given.
- An **access adapter** states, for one platform, how identities, their access, their second factor and the protections are observed, with a credential that cannot change them. It is an eighth axis of adapters.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| ACC-1 | A | pr | a sensitive access observed that `access` does not declare, or access that cannot be observed. Also nightly | 0 |
| ACC-2 | A | pr | a person with sensitive access without a second factor | 0 |
| ACC-3 | A | pr | a main branch or release tag that can be rewritten or deleted, a way into main that skips the gate on the merge result, or an identity that can bypass either. Also nightly | 0 |
| ACC-4 | A | pr | an identity that is not an owner's and can approve or administer a resource | 0 |
| ACC-5 | A | pr | an identity used by more than one person, or by a person and an agent or job | 0 |
| ACC-6 | A | pr | a repository of the product that does not adopt the standard | 0 |

- Declared but not observed is not a difference: a grant is declared first, and a removal is safe.
- An owner can always turn a protection off; ACC-3 sees it off and does not prevent it.
- Independent review of a normal change is the judge's, in another run (AGT-7). A second human is not required: OSPS QA-07 and SLSA Source L4 are not claimed.
- Exceptions: none.
- ADR 0026, `pending-rules`, `control-paths`, coverage pages.

## What it means for this repository
A local session that uses the owner's admin login breaks ACC-4 and ACC-5. It goes on working while the rules are in `pending-rules`; before their date the agent needs its own credential without administration or approval.

## Non-goals
Reviewing whether a declared access is still used; recovering the account of a single owner; public discussion (OSPS GV-02); the contribution guide (DOC-1); independent release of modules, which moves to release and end of life.

## Sources
OSPS Baseline 2026.08.28, AC and GV; SLSA 1.2 Source Track; NIST agent identity tenets, proposed, read from a summary.

## After review
Where this differs from the design above, `constitution/access.md` holds.

- Sensitive access is what a platform grants, so users of the product are not listed.
- A step outside the run observes, and may hold a credential that can change; what a platform does not report, an owner attests for 90 days.
- ACC rules do not stop the repair of an incident or vulnerability, nor a change to `access` or an adapter.
- `access` is read from the change under review; a line not observed after 7 days fails.
- A bot is not an owner; tokens and keys that outlast a run are listed; the deployment may administer what it applies.
- ACC-5 reads what an agent or job can use, which is observable.
- `access` lists the resources, and every rule also runs nightly.
