# Resilience and consistency rules: design

Status: draft, awaiting the owner. Once merged, `constitution/resilience.md` is authoritative for the wording of each rule.

## Intent

The constitution bans fixed waits in tests and asks nothing of production when a dependency fails, a request arrives twice or two changes meet. Roadmap item 4, goal G-1, work item #6.

## Approaches

- Prescribe patterns (circuit breaker, outbox, saga): a pattern can be present and the failure still happen.
- Two parts, one per topic: retries are safe only if operations are idempotent, so each rule would point at the other.
- **Chosen:** one part that states behaviour and proves it with tests.

## Words

An **outbound call** is a call from `infrastructure/out/` to another process. An **attempt** is one call, the first included. An **operation** is what a surface does, as `interfaces.md` names surfaces.

## Rules

A new part, `constitution/resilience.md`. All class A, limit 0.

| id | phase | measure |
|---|---|---|
| RES-1 | hook | an outbound call with no finite time limit |
| RES-2 | pr | a retry outside `infrastructure/out/` or in two places for one call; more than 3 attempts; waits whose upper bound does not grow geometrically, or that are not drawn at random; a retry of an error that will not pass by itself |
| RES-3 | pr | a dependency in another process with no test that it fails, and none that it does not answer in time, each returning an error with a `code` or a degraded result that the interface description names |
| RES-4 | pr | an input, a result, a queue or a concurrency with no declared maximum, or no test that going over it is rejected |
| CON-1 | pr | an operation that changes state with no test that receiving it twice leaves the same state and returns an equivalent result as once |
| CON-2 | pr | writes that are not one atomic transaction with no test that a failure between them ends, after recovery, with all applied or none |
| CON-3 | pr | a write computed from an earlier read with no test that of two concurrent changes neither is lost: both apply, or one returns a conflict error |

No rule accepts an exception. All enter `pending-rules` dated 2027-06-22.

## Calls made while writing

- **Redelivery is a retry.** A message broker or job runner configured to redeliver counts towards RES-2. After the third attempt the work is kept, never dropped.
- **Later runs.** A scheduled run that picks up kept work starts a new execution with its own three attempts. Without this, CON-2 recovery could not finish after a long outage.
- **Keys.** Where two identical requests can be meant as two, the consumer sends a key. The same key with different content returns an error, and the description states how long a key is remembered.
- **Built-in retries** of a client library count as the product's.

## What an adapter fixes

A language adapter names the outbound clients, how their time limit is set, and the retry mechanisms allowed; a retry written outside them fails. A surface adapter states how a key travels. For HTTP it is the `Idempotency-Key` header of the IETF draft 09, which is not yet an RFC.

## Standards

| source | rules |
|---|---|
| [Google SRE book, ch. 21](https://sre.google/sre-book/handling-overload/): 3 attempts, retry in one layer | RES-2 |
| [Google SRE book, ch. 22](https://sre.google/sre-book/addressing-cascading-failures/): deadlines, randomised exponential backoff, queue limits | RES-1, RES-2, RES-4 |
| [AWS Builders' Library](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/): idempotent operations | CON-1 |

CON-3 has no normative source: lost updates are a known anomaly, and we require the test.

## Elsewhere

- `rules.md`: Parts.
- `pending-rules`: the seven ids.
- #6 keeps: data, performance, versioning of the standard, evidence, cost, accessibility; exceptions partial.

## Not covered

Retry budgets across requests, load shedding by criticality and load tests. A repository test cannot show the first two, and the third belongs to performance.

## Risks

- Seven more rules with no check, on the same date.
- Adding a required key to a released creation operation is incompatible under API-3, so an adopter needs a new major.
- A test of two concurrent changes must force the order; one that relies on timing passes by luck.
