# Resilience and consistency rules

Part of the [engineering constitution](rules.md); its conventions apply here.

- An **outbound call** is any call from `src/main` to another process. The language adapter lists the clients and retry mechanisms allowed; any other fails.
- An **attempt** is one call or one delivery, the first included. A client library that retries by itself makes attempts too.
- An **operation** is what one entry through `infrastructure/in/` does, a timer included. It **changes state** when it writes, publishes, or asks another process to do either. For an entry that receives no data, receiving it twice means running twice for the same due time.
- The tests these rules ask for are [integration tests](tests.md) that run the production adapter on its real engine or, for a contract listed in `externals`, against a stand-in for the other process. A test that only uses doubles does not count. The test kit provides the means to make two executions overlap. A test may shorten time limits and waits; RES-1 and RES-2 read the production values.

## Resilience
| id | class | phase | measure | limit |
|---|---|---|---|---|
| RES-1 | A | hook | an outbound call with no declared limit on its total time, from start to last byte; for a stream, on the time without data | 0 |
| RES-2 | A | pr | a retry written outside `infrastructure/out/`, or two retries around one call; more than 3 attempts, or work lost after the last one; a wait whose upper bound does not at least double, that is not drawn at random, or that is shorter than the one the other process asked for; a retry of an error that will not pass by itself, a conflict included; a retry of a call that changes state there, unless every attempt carries the same key or what is called states that repeating it is safe | 0 |
| RES-3 | A | pr | an operation that calls another process with no test that the process fails, or none that it does not answer in time, each ending with an error whose `code` names the unavailability, not the generic fallback, or with a degraded result that the interface description names | 0 |
| RES-4 | A | pr | an input, a result, a queue or a concurrency with no declared maximum; no test that an input or a queue over it is rejected, that a result over it comes in parts, or that work over the concurrency waits in a queue with a maximum or is rejected | 0 |

## Consistency
| id | class | phase | measure | limit |
|---|---|---|---|---|
| CON-1 | A | pr | an operation that changes state with no test that receiving the same request twice, one after the other and overlapping, leaves the same state and makes the same outbound calls as once and returns the same outcome, telemetry and records of the receipt aside; an operation whose repetition has a further effect that takes no key; a key shared between consumers, recorded outside the transaction of the change it protects, accepting different content, or kept for a time the description does not state; a failure that changed nothing remembered under its key | 0 |
| CON-2 | A | pr | writes that are not one atomic transaction with no test that a failure after each of them ends, once the recovery that production itself starts has run, with all applied or none; an operation whose description returns one result per item is judged per item | 0 |
| CON-3 | A | pr | a write that replaces a value the consumer or the product read earlier, with no test that two concurrent changes end as if one had run after the other, or that one returns a conflict error | 0 |

The request is the same when its key is, or, with no key, when what it changes and its content are. A queue, a scheduler or anything else that runs work again is bound by its own runtime adapter: how its redelivery counts as an attempt, where work goes after the last one, and when a later run, with its own attempts, takes it up. These rules accept no exception.

## Standards
Read 2026-12-25.

| source | taken from it | rules |
|---|---|---|
| [Google SRE book](https://sre.google/sre-book/handling-overload/), chapter 21 | 3 attempts, retry in one layer | RES-2 |
| [Google SRE book](https://sre.google/sre-book/addressing-cascading-failures/), chapter 22 | deadlines, randomised exponential backoff, no retry of permanent errors, queue limits | RES-1, RES-2, RES-4 |
| [AWS Builders' Library](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) | keys, equivalent results, rejecting other parameters under one key | CON-1 |

Added, because a gate cannot tell which operation will be retried or which value will grow: CON-1 covers every operation that changes state, and RES-4 every input and result. RES-3, CON-2 and CON-3 are this constitution's own. Chapter 21's immediate retry is not taken: waits follow chapter 22. Its budget of retries across requests is not required.
