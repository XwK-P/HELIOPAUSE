# helio-record

What the simulation tells, and by what names: channels and their values, quantities, conditions, failures, events with their causes, the rows of tests, Calls and Inquiries, and the output of the walk back to a cause. Whoever writes, shows, saves or judges it uses these types.

**Governed by** [the log](../../docs/design/record/03-the-log.md), [the Why trace](../../docs/design/record/04-the-why-trace.md), [docs/tech/01](../../docs/tech/01-architecture.md), section 3.

**Rules**
- Every name is one of a table in the documents, with the number that the file has for it. A name that isn't in a table doesn't exist (REC-01).
- An event tells the player nothing by itself. What a page may show is an observation of it.
- `may_cause` is the table of what may lead to what. Nothing writes a link that it refuses.
- What a player is told is a `Phrase`: a key and what goes into its places. `helio-content` has the words.
- `Question` and `Answer` are the one way to ask a model of the simulation documents (docs/tech/10, section 4).
- `night` holds the names of the night engine, until `stand/game` replaces it.
