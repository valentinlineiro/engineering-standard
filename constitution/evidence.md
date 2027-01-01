# Evidence rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A **run record** is a [SLSA Verification Summary Attestation 1.2](https://slsa.dev/spec/v1.2/verification_summary), as an [in-toto Statement v1](https://github.com/in-toto/attestation/tree/main/spec/v1) in a DSSE envelope, for one run of one phase over one subject: the git tree for `pr`, `main` and `nightly`, so that a merge or a squash of the same content keeps it, and the artifact digest for `rc`, `release` and `ship`. The files it names are part of it.
- In it, `policy` names the declared release of the standard and its digest, `resourceUri` the repository or the artifact, and `timeVerified` is required. `verificationResult` is `PASSED` when no rule that is not pending failed or was not assessed; `verifiedLevels` is empty, or `FAILED` when the result is.
- `inputAttestations` names a [test-result](https://github.com/in-toto/attestation/blob/main/spec/predicates/test-result.md) statement over the same subject. `passedTests` and `failedTests` hold the id of every rule that passed or failed, and each test that SEC-6, LOOP-2 or LOOP-6 takes as evidence, by file and title. A rule that is not-assessed or pending is in neither. What a rubric cites is a file the statement names by digest.
- The test-result statement also gives how long the run took, counted as [COST-8](cost.md) counts it, for a `pr` run how long its `hook` rules took, as COST-7 does, and how long each group of rules read together took, so that what judging costs can be audited.
- A **verifier** is the identity that signs run records. The file `verifiers` at the root, read from the main branch, lists those the repository accepts; one is removed only if compromised.
- A rule that escalated and that the human approved is listed in `passedTests`, and the statement names the approval as a file by digest. The builder cannot make an approval.
- A `hook` run is not a gate and leaves no record. A `pr` run includes the `hook` rules.
- Wherever a rule reads an earlier result, as REL-2, REL-3 and SEC-6 do, it means a record signed by an accepted verifier. Where the first complete run decides, it is the earliest record for that digest that lists the rule.
- The commit of a digest is the one its build provenance names, verified as SEC-5 says.
- Every record over the digest of a final version, or over the tree of its commit, is kept as long as the artifact can be fetched; any other, 180 days.

## Evidence
| id | class | phase | measure | limit |
|---|---|---|---|---|
| EVD-1 | A | pr | a verifier's signing identity that the builder, or a process running the code being judged or its dependencies, can read or have sign content of its choosing | 0 |
| EVD-2 | A | release | an `rc` rule of the digest, or a `hook`, `pr` or `main` rule of the tree of its commit, that is not pending and has not passed in a record signed by an accepted verifier for that subject and release of the standard | 0 |
| EVD-3 | A | nightly | a record store that lets the builder, a verifier or the code being judged remove or overwrite a record before its retention ends | 0 |
| EVD-4 | A | pr | a gate job whose record the builder or the code being judged can prevent from being signed when the run fails or is stopped | 0 |

None accepts an exception.

## Not assessed

- `verifiers` is missing or names none.
- The record store cannot be read.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [SLSA VSA 1.2](https://slsa.dev/spec/v1.2/verification_summary) | the record, and accepting only known signers | EVD-2 |
| [SLSA build requirements 1.2](https://slsa.dev/spec/v1.2/build-requirements), level 3 | the signing identity is out of the builder's reach | EVD-1 |
| [in-toto test-result 0.1](https://github.com/in-toto/attestation/blob/main/spec/predicates/test-result.md) | the lists of passed and failed | EVD-2 |

EVD-3, EVD-4 and the retention are this constitution's own.
