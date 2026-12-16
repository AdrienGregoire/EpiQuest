# UML diagrams

These diagrams describe the project as it is in the repository. They are deliberately high level: they show the parts and how they depend on each other, not every type or function. For the details, read the code and the pages linked under each diagram.

They are written in [PlantUML](https://plantuml.com/). The sources (`.puml`) and the rendered images (`.svg`) are both committed in `docs/project/diagrams/`, so the site needs no plugin.

| Diagram | What it shows |
|---------|---------------|
| [Global architecture](#global-architecture) | Clients, crates, database and external services. |
| [API layers](#api-layers) | How a request goes through the `api` crate. |
| [Data model](#data-model) | The main tables and their relations. |
| [Rules and dice](#rules-and-dice) | The effect format, the derived stats and the dice types they use. |
| [SRD import](#srd-import) | From Open5e to the database. |
| [Clients](#clients) | How the web and mobile apps are organized. |
| [Request flow](#request-flow-updating-a-map) | What happens when a game master updates a map. |

## Global architecture

Arrows between crates are Cargo dependencies. The dotted grey arrow is planned: the API does not call the rules engine yet.

![Global architecture](diagrams/01-architecture.svg)

## API layers

The `api` crate in three layers: the HTTP layer (router, permission middleware, routes), the domain logic with no database or HTTP code (`MapGrid`, hashing), and the persistence models, one per table. See [Backend API](../developer/api.md) and [Maps and vision](../developer/maps.md).

![API layers](diagrams/02-api.svg)

## Data model

The main tables, grouped by purpose. Only foreign keys are drawn. The full list of columns is in the [database schema](database/Schema.md).

![Data model](diagrams/03-data-model.svg)

## Rules and dice

An action (a spell, a weapon attack, a monster action) is described by data, not code, in the [generic effect format](effects.md). The [derived stats](derived-stats.md) computation turns a `CharacterInput` into a `DerivedStats` where every value comes with its breakdown. Dice formulas are checked with the `dice` crate.

![Rules and dice](diagrams/04-rules.svg)

## SRD import

The `srd-import` command, step by step. See the [SRD importer](srd/IMPORTER.md) and the [SRD mapper](srd/MAPPER.md).

![SRD import](diagrams/05-srd-pipeline.svg)

## Clients

Both clients end at the same HTTP API. The web client keeps server state in TanStack Query; the mobile client keeps screen state in an `AuthController`.

![Clients](diagrams/06-clients.svg)

## Request flow: updating a map

A game master sends `PATCH /campaigns/{id}/maps/{map_id}`. The middleware checks who the caller is, the handler checks the map, and the database is only written when everything is valid.

![Request flow](diagrams/07-sequence-map-update.svg)

## Updating the diagrams

When a change in the code makes a diagram wrong, edit the `.puml` file and regenerate the image in the same pull request. You need Java and [Graphviz](https://graphviz.org/) installed, and the [PlantUML jar](https://plantuml.com/download):

```sh
cd docs/project/diagrams
java -jar plantuml.jar -tsvg *.puml
```

`_style.iuml` holds the shared colors and fonts and is included by every diagram.
