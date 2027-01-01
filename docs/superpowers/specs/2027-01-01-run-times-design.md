# Run times

The gate says how long each run took, pass or fail, so that the cost of applying the
standard can be watched and audited. Until now a time was printed only over its limit.

## Approaches

1. Print the times. Observable at once; the history is a CI log, which expires and is
   not signed.
2. The same, and `constitution/evidence.md` asks the run record to hold them. Chosen:
   it binds any adapter.
3. A file of times written by the gate. A second record beside the one evidence already
   defines.

## Design

- `run` prints, before the summary, one `time` line per group of rules read together,
  then `time hook` and `time run` with their limits. A group is named by its first rule.
- A group is the rules read in one step, so no time is shared out between rules. A tool
  that takes long on its own, as the secret scanner does, is a step of its own.
- A time the clock could not give is left out; COST-7 and COST-8 still say why.
- The `time run` line needs `--triggered`.

Run records are not built yet, so there is no auditable history until they are.
