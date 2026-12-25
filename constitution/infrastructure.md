# Infrastructure and configuration rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Production as described
The **description** is the files that declare production: its resources, their versions and its configuration. It is in the product's tree, or in one infrastructure repository that the product names, which adopts the standard. Only the deployment writes [production](data.md), by applying the description; configuration that changes behaviour, feature flags included, changes the same way.

An **infrastructure adapter** states, for one tool or platform, how a description is validated and applied, how production is observed, and which kinds of resource are observed. Production is observed by reading it, never from what the apply reported. What was last applied is read from a source the builder cannot write.

A person may change production by hand in an emergency. It is an [incident](operation.md), so OPS-6 asks a change that answers it.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| INF-1 | A | pr | a description that does not validate, names anything by a moving reference, declares one resource twice, or lacks or fails the schema of a configuration value the product reads | 0 |
| INF-2 | A | ship | a difference between observed production and the description last applied, or production that cannot be observed; a resource of an observed kind that the description does not declare is a difference | 0 |
| INF-3 | A | rc | a description that fails to create the environment from nothing, or that changes something when applied a second time | 0 |
| INF-4 | A | pr | an agent environment, or a pipeline that runs unmerged code, that can write production | 0 |
| INF-5 | A | pr | a resource added to the description without a justification in the change record | 0 |

INF-2 also runs nightly. A difference that an incident entry names does not stop the deployment that answers it. Before the first production deployment it passes. A product that states `Deploys: nothing` passes all of these rules. There are no exceptions.
