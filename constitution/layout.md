# Layout

Part of the [engineering constitution](rules.md); its conventions apply here.

Production code lives under `src/main/`, tests under `src/test/`. The layout is fixed: no repo declares it. The adapter maps each element kind to files; `<role>` is free but sits under `in/` or `out/`. The names `main`, `shared`, `catalogs`, `composition`, `domain`, `application`, `infrastructure` are reserved and cannot be a module or an aggregate.
```
src/main/main                                    process entry; the only element that depends on composition
src/main/composition/<module>/                   composition root per module; composition/shared/ for cross-cutting wiring (server, pool, logger)
src/main/shared/                                 cross-module kernel: value objects and domain errors only
src/main/catalogs/                               product texts, one catalog per language: data; only infrastructure/ depends on it
src/main/<module>/                               one public entry listing use cases and exported domain types
src/main/<module>/domain/<aggregate>/            aggregate root, entities, value objects, errors, events; one public entry
src/main/<module>/domain/shared/                 value objects and errors used by more than one aggregate
src/main/<module>/application/                   use cases (event subscribers are use cases); the contracts they depend on, in units holding only contracts
src/main/<module>/infrastructure/in/<role>/      http, cli, message...: handlers, mappers, one error mapper
src/main/<module>/infrastructure/out/<role>/     persistence, message, clock, config...: implement application contracts; fakes/ inside the role
src/test/{unit,it,e2e,fuzz,doubles,kit}/         unit, it and fuzz mirror src/main by path; contract suites in it/contract/; doubles/ and kit/ hold no tests
```
Not checked by the layout: anything outside `src/`, type-declaration-only files, and generated code, which must be reproducible (the generator command is a control path, CI regenerates and diffs, and only `infrastructure/` may depend on it).
