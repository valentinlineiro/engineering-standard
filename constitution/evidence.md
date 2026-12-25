# Evidence rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- A **run record** is a [SLSA Verification Summary Attestation 1.2](https://slsa.dev/spec/v1.2/verification_summary), as an [in-toto Statement v1](https://github.com/in-toto/attestation/tree/main/spec/v1) in a DSSE envelope, for one run of one phase over one subject: the commit for `pr` and `nightly`, the artifact digest for `rc`, `release` and `ship`. `policy` names the declared release of the standard and its digest. `inputAttestations` names a [test-result](https://github.com/in-toto/attestation/blob/main/spec/predicates/test-result.md) statement with the id of every rule that passed and of every rule that failed; not-assessed counts as failed. What a rubric cites is a file that statement names by digest.
- A **verifier** is the identity that signs run records. The file `verifiers` at the root lists those the repository accepts.
- A `hook` run is not a gate and leaves no record.
- Every run of another phase leaves one, whatever its outcome.
- Wherever a rule reads an earlier result, as REL-2 and REL-3 do, it means a record signed by an accepted verifier. Where the first complete run decides, it is the first such record for that digest and rule.
- The record of a final version is kept as long as its artifact can be fetched; any other, 180 days.

## Evidence
| id | class | phase | measure | limit |
|---|---|---|---|---|
| EVD-1 | A | pr | a verifier's signing identity that a process running code of the change under review can reach | 0 |
| EVD-2 | A | release | an `rc` rule of the digest, or a `pr` rule of its commit, that is not pending and has no result in a record signed by an accepted verifier for that subject and release of the standard | 0 |
| EVD-3 | A | nightly | a record store that lets a record be removed or overwritten before its retention ends | 0 |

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

EVD-3 and the retention are this constitution's own.
