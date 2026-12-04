# Talent search POC — Laravel Rust + Inertia/React + pgvector + Voyage

A working proof of the ranking model proposed in `../docs/search-revamp-proposal.md`,
built on [Laravel for Rust](https://laravel.com/rust) 0.1.5 over **2,817 real talents**
imported from the 2026-12-03 production dump.

The point it demonstrates, in one line: **facts filter, interpretation ranks.**

## Interface

The page is an [Inertia](https://inertiajs.com) view in React and TypeScript
(`resources/js/modules/discovery/io/ui/SearchView.tsx`), rendered by `search_controller` with its props.
There is no JSON API in between: changing a filter is an Inertia visit that reloads the
`results` prop, so the URL always carries the search that produced what is on screen.

The page follows the client's chosen design — **variant F** from the Modelwise 3.0 design
(`Talents.dc.html`, "Find talent (chosen layout: variant F)"): Modelwise header, a 300px Search
sidebar, the results column, an Active roles sidebar, and the Ask Wise panel docked at the bottom.
Result cards carry a real match percentage, not a placeholder.

Empty states follow `SearchEmpty.dc.html`: a prompt before searching, and on no results
"No talents match all your filters" with relaxations computed from the filters actually set.

## What it shows

| Query | What happens |
| --- | --- |
| `edgy brunette for swimwear, 175cm+` | `175cm+` becomes a hard filter (1,525 of 2,817 excluded). "edgy", "brunette" and "swimwear" only *rank* — nobody is excluded for them. |
| `tall male catwalk model, no tattoos` | Negation works: `tattoos = false` and `gender = male` filter. "tall" stays soft, so a 170cm catwalk model still appears, ranked lower. |
| `woman in her twenties, 5'10", for a fitness shoot` | Units and age phrases convert: `height_min 175`, `age 20–29`, `gender female`. The parser expands the soft half to "fitness shoot, athletic, sporty". |
| `someone who looks like a surfer` | **text mode: 0 results. semantic mode: 24.** No profile contains the word "surfer" — this is exactly the failure mode of today's exact-tag search. |

## Searching by name

A name is navigation, not discovery: the caster already knows who they want. Typing one takes a
different path, decided before any model call.

| Input | Behaviour |
| --- | --- |
| `Karim Azzoug` | Exact match, shown alone. No parse, no ranking. **11ms**, against 1.59s for a description. |
| `Karim` / `Azzoug` | First name or surname alone, all matches listed. |
| `Karim Azoug` (typo) | Trigram similarity still finds him, labelled "closest match". |
| `Zzyzx Qwerty` | "No talent named Zzyzx Qwerty", then the description search as an explicit fallback. |
| A talent id | Looked up directly. |
| `Maleah O’Niel` or `Maleah O'Niel` | Either apostrophe finds her. Punctuation is stripped before matching, so curly, straight, hyphens and initials (`Daniel T.`) all work. |

Name matches **ignore the sidebar filters** and say so ("Shown regardless of your filters"). Someone
who searches a name wants that person, even when a stale gender filter excludes them.

They carry no match percentage either, only `exact`, `partial` or `closest match`: a name hit is not
a degree of relevance, and putting a number on it would be dishonest.

Why this matters beyond convenience: before this path existed, searching `Karim Azzoug` returned
Mohamad B. at **100%** and never returned Karim at all. The semantic half was embedding the name
string and ranking profiles near it, so results keyed on name-inferred ethnicity. A name never
reaches the embedding now.

## Architecture

```
GET /?q=...&gender=&age=&country=&hair=&scope=   ->  Inertia page `Talents/Search`
   |
   +- find_talent_by_name_action   name or id -> matches, before any model call
   |
   +- language_model_query_parser  phrase -> hard constraints + ranking terms
   |
   +- hard constraints  -> SQL filters                         these exclude
   |
   +- ranking terms     -> vector top-240 UNION full-text top-120
                           fused: text + meaning + completeness
```

Embeddings come from Voyage `voyage-3.5` (1024 dimensions), registered as the
framework's embedder in `src/app.rs`, so `search:import` embeds the whole table and
every write re-embeds automatically.

### Layout

Follows the `leavedates-api` convention: every bounded context lives under `src/modules/`,
split into three layers, with dependencies pointing inward only. `src/` itself keeps only the
application's wiring — `app.rs`, `config.rs`, `middleware.rs`.

```
io  ──▶  use_cases  ──▶  entities
```

| Path | Role |
| --- | --- |
| `src/modules/discovery/entities/` | The domain core: `Intent`, `Facets`, `Talent`, `NameKind`, plus the pure functions `fuse()` and `reads_like_name()`. Depends on nothing — no database, no HTTP, no framework. |
| `src/modules/discovery/use_cases/` | One action per thing a caster does: `SearchTalentsAction`, `FindTalentByNameAction`, `GetFilterOptionsAction`. Dependencies arrive as contracts. |
| `src/modules/discovery/use_cases/contracts.rs` | `TalentRepository`, `Embedder`, `QueryParser`. |
| `src/modules/discovery/io/database/` | `PostgresTalentRepository` — every SQL statement lives here. |
| `src/modules/discovery/io/ai/` | `VoyageEmbedder`, `LanguageModelQueryParser`. |
| `src/modules/discovery/io/http/` | `search_controller` — request parsing, the page's props, empty-state copy. |
| `src/modules/discovery/io/database/talent_model.rs` | The framework model, for the embedding sync on write. The `#[model]` macro registers it by struct name, so it needs no `src/models/` of its own — but `laravel make:model` would still scaffold one there. |
| `src/modules/discovery/testing/` | `FakeTalentRepository`, `FakeEmbedder`, `FakeQueryParser`. |
| `src/middleware.rs` | `HandleInertiaRequests`, registered on the `web` group in `src/app.rs`. |
| `database/migrations/` | `talents` with a `vector(1024)` column, HNSW and full-text indexes; `pg_trgm` for name lookup. |
| `tools/` | `export.sql` + `to_csv.py` + `import.sh`: MySQL dump → Postgres. |
| `resources/views/app.html` | The Inertia root view: Vite's tags and the mount point. |
| `resources/css/app.css` | The design's stylesheet, as handed over — no utility framework. |

The frontend is laid out the same way, as the `leave-dates` mobile app's `src/app/auth` is:
contexts under `resources/js/modules/`, `io → use-cases → entities`, inward only.

| Path | Role |
| --- | --- |
| `resources/js/modules/discovery/entities/` | The domain core: `SearchQuery`, `Talent`, `SearchResults`, `Shortlist`, `AgeBand`, plus the pure functions `activeFilterCount`, `clearedFilters`, `relaxedBy`, `explain`, `toggledShortlist`. No React, no Inertia, no browser. |
| `resources/js/modules/discovery/use-cases/` | One hook per thing a caster does: `useTalentSearch`, `useShortlist`. Dependencies arrive as contracts. |
| `resources/js/modules/discovery/use-cases/contracts/` | `TalentSearchContract`, `ShortlistStoreContract`, `ActiveRolesContract`. |
| `resources/js/modules/discovery/io/data-access/` | The adapters: `TalentSearchInertia` (an Inertia visit), `ShortlistStoreBrowser` (`localStorage`), `searchParams`, and a `create*` factory per contract. |
| `resources/js/modules/discovery/io/ui/` | `SearchView` composes the factories and the hooks; `components/` holds the sidebar, result cards, Wise dock and roles rail; `view-models/` turns domain values into the words on screen. |
| `resources/js/modules/discovery/testing/` | `FakeTalentSearch`, `FakeShortlistStore`, `FakeActiveRoles`, talent fixtures. |
| `resources/js/modules/discovery/specs/` | Acceptance features in Gherkin, unit specs per layer, and the layer law. |

### Tests

```shell
cargo test            # 26 tests, no database or API key needed
npm test              # 85 tests over resources/js, no browser needed
npm run types:check   # TypeScript over resources/js
```

| Suite | Covers |
| --- | --- |
| `tests/unit_scoring.rs` | The fusion maths: normalisation, weighting, the match percentage |
| `tests/unit_name_phrase.rs` | Whether a phrase is a name — both apostrophes, accents, initials, descriptions |
| `tests/use_case_search_talents.rs` | The search use case against fakes |
| `tests/architecture.rs` | The layer law, the way phparkitect enforces it. Fails the build naming file and line when an import points outward. |
| `resources/js/modules/discovery/specs/acceptance/search/` | `search.feature` + its bindings: what the caster searches, filters, widens and relaxes, driven through `FakeTalentSearch`. |
| `resources/js/modules/discovery/specs/acceptance/shortlist/` | `shortlist.feature` + its bindings: shortlisting per role, restored and saved through `FakeShortlistStore`. |
| `resources/js/modules/discovery/specs/units/` | Entities, the Inertia and `localStorage` adapters, the components and the view-models. |
| `resources/js/modules/discovery/specs/architecture.test.ts` | The same layer law over `resources/js`: entities free of React and Inertia, use cases driven by contracts alone. |

## Running it

Prerequisites: Rust (the project pins stable via `rust-toolchain.toml`; the framework
needs ≥ 1.99), Node, Docker, and the production dump restored into local MySQL as `models`.

```shell
# 1. Postgres with pgvector
docker run -d --name modelwise-pgvector \
  -e POSTGRES_PASSWORD=modelwise -e POSTGRES_DB=modelwise_search \
  -p 55432:5432 pgvector/pgvector:pg17

# 2. Schema
cargo run -- migrate

# 3. Load the roster from the restored MySQL dump and build profile sentences
./tools/import.sh /tmp/talents.csv

# 4. Embed every talent with Voyage (~45s for 2,817 rows)
cargo run -- search:import Talent

# 5. Build the frontend
npm install
npm run build

# 6. Serve
cargo run
# then open http://127.0.0.1:8000
```

While working on the page, run `npm run dev` beside `cargo run`: Vite serves the assets with
React Fast Refresh, and the root view points at it until you stop it.

Keys live in `.env`, copied from the workspace `.env`. `.env` is gitignored.

## Measured on this data

- **2,817** talents, all embedded. Embedding the full table: **~44s**.
- Search latency **1.4–1.8s**, almost entirely the LLM parse. Retrieval itself is
  single-digit milliseconds, and the parse is the obvious thing to cache by query hash.
- `INTENT_PROVIDER=openai` is the default here because the `ANTHROPIC_API_KEY` in the
  workspace `.env` returns **401 invalid x-api-key**. Set `INTENT_PROVIDER=anthropic`
  once that key is replaced; the parser needs no code change.

## Data quality found in the real roster

Worth raising with the client — these distort any search, before ranking enters into it:

| Issue | Rows |
| --- | --- |
| Implausible height (< 120cm, e.g. `1.3`) | 160 |
| Age under 16 (child models — legitimate, but they rank into adult briefs) | 342 |
| No casting tags at all | 192 |
| No eye colour recorded | 678 |

## What this POC deliberately does not do

- No photo/vision tagging: it ranks on self-reported attributes and casting tags only.
  The production design adds vision tags as additional soft, confidence-weighted signals.
- No confidence weighting, because imported attributes carry no confidence. The
  proposal's `Σ(facet_weight × tag_confidence)` needs the vision pipeline's output.
- No golden set, so the hybrid weights (`1.0` text, `1.5` semantic) and
  `min_similarity` (`0.35`) are starting guesses, not tuned values.

## Known limits

**The keyword half does not reorder results.** `tools/import.sql` builds each profile from a
template, so every matching profile scores an almost identical `ts_rank` (0.09910 across 799 rows
for "blond hair"). After normalisation the text half adds a constant and cannot change the order.
The union retrieval added in the accuracy pass means keyword-only matches now reach the candidate
pool, which improves recall, but ranking is still effectively vector-plus-completeness. Fixing it
properly means giving profiles real variation -- LLM-synthesised prose, as the production
`embedding_text` already is -- not another change to the query.

**Adult searches default to 16 and over.** 342 of 2,817 talents are minors, and before this default
an attribute query such as "blond hair blue eyes" returned 18 minors in its top 24. State an age
to override it; the constraint is always shown.

**The weights are untuned.** 1.0 text, 1.5 meaning, 0.4 completeness. They need a golden set.
