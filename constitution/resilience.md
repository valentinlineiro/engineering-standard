# Resilience and consistency rules

Part of the [engineering constitution](rules.md); its conventions apply here. An **outbound call** is a call from `infrastructure/out/` to another process. An **attempt** is one try, the first included. An **operation** is what a [surface](interfaces.md) does.

## Resilience
| id | class | phase | measure | limit |
|---|---|---|---|---|
| RES-1 | A | hook | an outbound call with no finite time limit | 0 |
| RES-2 | A | pr | a retry written outside `infrastructure/out/`, or two retries around one call; more than 3 attempts; waits whose upper bound does not grow geometrically, or that are not drawn at random; a retry of an error that will not pass by itself | 0 |
| RES-3 | A | pr | a dependency in another process with no test that it fails, or none that it does not answer in time, each returning an error with a `code` or a degraded result that the interface description names | 0 |
| RES-4 | A | pr | an input, a result, a queue or a concurrency with no declared maximum, or no test that going over it is rejected | 0 |

## Consistency
| id | class | phase | measure | limit |
|---|---|---|---|---|
| CON-1 | A | pr | an operation that changes state with no test that receiving it twice leaves the same state and returns an equivalent result as receiving it once; where the consumer sends a key to tell requests apart, the same key with different content accepted, or no statement in the description of how long a key is remembered | 0 |
| CON-2 | A | pr | writes that are not one atomic transaction with no test that a failure between them ends, after recovery, with all applied or none | 0 |
| CON-3 | A | pr | a write computed from an earlier read with no test, forcing the order, that neither of two concurrent changes is lost: both apply, or one returns a conflict error | 0 |

Retries that a client library makes by itself count as the product's. What runs work again, such as a queue or a scheduler, is bound by its own runtime adapter: how a redelivery counts as an attempt, where work goes after the last one so that it is not lost, and when a later run takes it up again. These rules accept no exception.

## Standards
| standard | rules |
|---|---|
| [Google SRE book](https://sre.google/sre-book/handling-overload/), chapter 21: 3 attempts, retry in one layer | RES-2 |
| [Google SRE book](https://sre.google/sre-book/addressing-cascading-failures/), chapter 22: deadlines, randomised exponential backoff, queue limits | RES-1, RES-2, RES-4 |
| [AWS Builders' Library](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/): idempotent operations | CON-1 |
