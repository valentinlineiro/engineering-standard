# Infrastructure and configuration rules

Part of the [engineering constitution](rules.md); its conventions apply here.

## Production as described
The **description** is the files that declare [production](data.md): its resources, their versions and its configuration, whether or not the product holds a store. It is in the product's tree, or in one infrastructure repository that `docs/product.md` names, which adopts the standard. A resource is declared when any description the repository holds declares it. INF-2 for a product covers that repository, and for OPS-3 a deployment of it is a deployment of each product it declares.

Only the deployment writes production, by applying the description; configuration that changes behaviour, feature flags included, changes the same way. Writing production means changing its resources or configuration, not the data the product keeps. The description may declare what a named process of production changes, such as scaling or certificate renewal, and within what bounds: a change inside them is neither a write nor a difference. A secret is declared by name, never by value or version, and replacing its value is not a difference. A pinned image declares what it provides. What the deployment must not be able to write, such as where copies are kept (DATA-4), is declared as observed only.

A description declares what it removes, and applying it removes it. Removing a resource that holds a store, or replacing it, is removing a store for DATA-10. For the record's [`dependencies`](work.md) field, DEP-1 and JDG-4, a resource is a dependency.

## Observation
An **infrastructure adapter** states, for one tool or platform, how a description is validated and applied, how production is observed, and which kinds of resource and properties are compared. Those include every kind a description declares and every kind the deployment's credentials can create, in every host and account they reach; a kind left out has its reason in the adapter. Production is observed by reading it, never from what the apply reported. What was last applied is read from a source the builder cannot write.

A person may change production by hand in an emergency. It is an [incident](operation.md), so OPS-6 asks a change that answers it.

| id | class | phase | measure | limit |
|---|---|---|---|---|
| INF-1 | A | pr | a description that does not validate; an image, package or module in it not fixed to content that cannot change under the same name; one resource declared twice; a configuration value the product reads that has no schema or fails it | 0 |
| INF-2 | A | ship | a difference between observed production and the description of the last deployment completed from a final version, or production that cannot be observed; a resource of a compared kind that no description declares is a difference | 0 |
| INF-3 | A | rc | a description that fails to create a disposable environment from nothing but what the adapter lists as existing before, such as a blank machine, an account, a domain and secrets, or that changes something when applied a second time | 0 |
| INF-4 | A | pr | an agent environment, or a pipeline that runs unmerged code, that can write production | 0 |
| INF-5 | A | pr | a resource added to the description without its justification in the record's `dependencies` | 0 |

INF-2 also runs nightly. It does not stop the deployment of a change that answers an incident for the differences its entry names, nor because production cannot be observed; nor a description applied again, or a later one, after its apply failed. Before the first production deployment INF-2 passes. A product that states `Deploys: nothing` passes all of these rules. There are no exceptions.
