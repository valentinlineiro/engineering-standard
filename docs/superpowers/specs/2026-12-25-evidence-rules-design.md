# Design: evidence of the gate's runs

Date: 2026-12-25. Status: approach approved by the owner; this text awaits approval. Topic of #6.

## Intent

A later step must be able to trust that the rules passed on this commit or this digest, without repeating them and without taking the builder's word.

Non-goals: build provenance (SEC-5), ASVS evidence (SEC-6), telemetry of the product, where the records are stored.

## Today

REL-2 asks for a "green record" that nothing defines. PERF and A11Y say the first complete run decides, which holds only if a failed one cannot be deleted. The judge cites evidence that is kept nowhere.

## State of the art

- SLSA VSA 1.2: PASSED or FAILED over a digest, with the policy and the verifier; a consumer accepts only signers it already trusts.
- in-toto Statement v1 in a DSSE envelope: the signed wrapper. Its test-result predicate 0.1 lists passed and failed tests.
- SLSA Build L3: the signing key is out of reach of the steps the builder controls.
- SARIF 2.1.0: findings and baselines; says nothing about who produced them.
- None of those read says how long to keep a record. That part is the owner's decision.

## Approaches

- A, chosen: each run leaves a signed record.
- B: unsigned records where the builder cannot write. Trust then rests on one forge's permissions.
- C: keep nothing and repeat the rules in each phase. The judge and load runs are not repeatable, and repeating allows retrying until green.

## Words

- Run record: a VSA for one run of one phase over one subject: the commit for `pr` and `nightly`, the artifact digest for `rc`, `release` and `ship`. `policy` names the declared release of the standard and its digest. `inputAttestations` names a test-result statement with the id of every rule that passed and every rule that failed; not-assessed counts as failed. What a rubric cites is a file named there by digest.
- Verifier: the identity that signs records. The file `verifiers` at the root, a control path, lists those a repository accepts.
- `hook` runs on the builder's machine and leaves no record: it is not a gate.

## Rules (new part `constitution/evidence.md`)

| id | class | phase | measure |
|---|---|---|---|
| EVD-1 | A | pr | a verifier's signing identity reachable by a process that runs code of the change under review |
| EVD-2 | A | release | an `rc` rule of the digest, or a `pr` rule of its commit, without a result in a record signed by an accepted verifier, for that subject and release |
| EVD-3 | A | nightly | a record store that lets a record be removed or overwritten before its retention ends |

- Wherever a rule reads an earlier result (REL-2, REL-3), it means such a record.
- Where the first complete run decides, the first signed record for that digest and rule is the one read.
- A pending rule has no result and EVD-2 does not ask for one.
- Retention: the record of a final version, as long as its artifact can be fetched; any other, 180 days.
- No exceptions.

## Not assessed

- `verifiers` is missing or names none.
- The record store cannot be read.

## Limits

- Code under test can lie about its own tests. Signing protects the record after the gate takes the result, and CTL-1 protects the harness.
- This repo has no signing identity. It needs one the agent cannot use, like the agent identity still pending for CTL-1.
- EVD-2 and EVD-3 run at `release` and `nightly`, which no workflow runs yet (#16).
- All three enter `pending-rules` here.

## Review

An adversarial review found 6 critical, 5 important and 3 minor points; none changed an owner decision. Fixed in the rules, which win over this text: `hook` rules included and a pass required, the digest bound to its commit by provenance, `pr` records keyed by git tree, not-assessed listed in neither list, the builder in EVD-1, EVD-4 for runs that are stopped, and retention of every file of a record.
