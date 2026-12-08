# Talent search POC — Laravel Rust + pgvector + Voyage

A working proof of the ranking model proposed in `../docs/search-revamp-proposal.md`,
built on [Laravel for Rust](https://laravel.com/rust) 0.1.5 over **2,817 real talents**
imported from the 2026-12-03 production dump.

The point it demonstrates, in one line: **facts filter, interpretation ranks.**

## Interface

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
GET /search?q=...&gender=&age=&country=&hair=&scope=
   |
   +- find_talent_by_name_action   name or id -> matches, before any model call
   |
   +- language_model_query_parser  phrase + recorded values -> a search plan
   |
   +- hard constraints  -> SQL filters                         these exclude
   |
   +- keywords  -> full-text top-120      \
   +- meaning   -> vector top-240          |  one candidate pool
   +- photo     -> photo top-120           |
   +- prefer    -> preferred-record top-120/
                   fused: text + meaning + photo + preferred traits + completeness
```

## How a phrase is read

The language model already understands phrasing like "no hair". What used to go wrong came after
it: one string of ranking terms was sent to every engine, and each engine needs something different.
So the parser now returns a search plan, with one input per engine:

| Field | Goes to | Why it is separate |
| --- | --- | --- |
| `keywords` | full-text search | Only words a profile or tag really contains. "some guy with no hair" used to match every man on "male" and "hair"; now it is `["bald"]`, or `[]` when no word qualifies, which skips keyword search. |
| `meaning` | text embedding | Affirmative, with no negations. Embeddings ignore "no", so "no hair" read as close to "black hair". It is now "bald male talent with a clean-shaven head". |
| `photo` | photo embedding | What the picture shows: "portrait of a bald man with a clean-shaven head". |
| `prefer` | ranking boost | A recorded value the caster implied rather than stated: "bald" is hair colour `none`, "ginger" is `red`. It lifts matching talents and never excludes, because records are filled inconsistently (some bald men are recorded `other`). A plainly stated colour ("blond hair") stays a hard filter. |
| `look` | photo weight | `high` for requests about appearance doubles the photo weight, `low` (facts and skills) halves it. |

**No synonym lists.** On each search the parser is given the hair, eye and ethnicity values the
roster actually stores (`TalentRepository::vocabulary`), and told to map meaning onto them. The
prompt's examples deliberately never mention baldness: "no hair" → `none` is the model reading the
vocabulary, the same way "ginger" → `red` and "salt and pepper" → `gray` are. A new stored value is
picked up without a code change.

**Profiles say what they mean.** `tools/profile.sql` writes each profile sentence from the record,
translating stored codes instead of printing them: hair colour `none` became "none hair", which
matches neither "bald" nor "no hair". It now reads "bald, shaved head, no hair", and `other` values
are left out. After changing it, rebuild profiles and re-embed:

```shell
psql ... -f tools/profile.sql
cargo run -- search:import Talent
```

| "some guy with no hair" | Before | After |
| --- | --- | --- |
| Talents recorded as bald in the top 24 | 6, mixed in with men with full hair at 94–100% | All 15, ranked 1–15 |
| Next | — | Men the photo search sees as bald but recorded otherwise (George Baker, Mher Brutyan: `other`), at ~53% |
| Ahmed Hamidi (black hair) | 95% | Not in the top 24 |

Embeddings come from Voyage `voyage-3.5` (1024 dimensions), registered as the
framework's embedder in `src/app.rs`, so `search:import` embeds the whole table and
every write re-embeds automatically.

## Photos

Each adult talent's profile photo has its own embedding, `photo_embedding`, from Voyage
`voyage-multimodal-3.5`. That model puts images and text in **one** vector space, so the query
text, embedded with the same model, compares with the photos directly. This is the CLIP idea
behind image search engines: nobody tags a photo "surfer look", but a photo that looks like one
lands near those words.

- **A separate signal, not a replacement.** The text embedding stays as it was. The query is
  embedded twice, in parallel: once for profiles (`voyage-3.5`) and once for photos (multimodal).
  The two spaces are not comparable, so they are never mixed.
- **Its own retrieval branch.** The nearest 120 photos join the candidate pool, so a talent whose
  photo fits the brief is considered even when their profile text doesn't.
- **Rescaled before it's weighted.** Text-to-image similarities sit in a narrow band, so `fuse()`
  rescales them to 0..1 across the candidate set, then applies the `photo` weight (0.75).
- **No photo means neutral, not zero.** A talent without an embedded photo scores the set's mean
  photo score, so the photo signal never sinks them.
- **Fails soft.** If the photo query can't be embedded, the search ranks on text alone rather than
  failing. `photo_weight=0` on `/search` turns photos off for a side-by-side comparison.
- **Adults only.** `photos:embed` sends only photos of talents aged 18 or over to Voyage. Minors
  and talents with no recorded age stay searchable on text and score neutral on photos.
- **Photos never set facts.** Ethnicity, age, hair colour and the other hard filters come only from
  self-reported fields. The photo signal ranks; it never filters, and nothing it implies about a
  person is stored as a label or shown.

Photos are fetched from the TwicPics CDN (`PHOTO_CDN_URL`) as 600×750 JPEGs and sent as base64.

### Layout

Follows the `leavedates-api` convention: a bounded context split into three layers, with
dependencies pointing inward only.

```
io  ──▶  use_cases  ──▶  entities
```

| Path | Role |
| --- | --- |
| `src/discovery/entities/` | The domain core: `Intent`, `Facets`, `Talent`, `NameKind`, plus the pure functions `fuse()` and `reads_like_name()`. Depends on nothing — no database, no HTTP, no framework. |
| `src/discovery/use_cases/` | One action per thing a caster does: `SearchTalentsAction`, `FindTalentByNameAction`, `GetFilterOptionsAction`. Dependencies arrive as contracts. |
| `src/discovery/use_cases/contracts.rs` | `TalentRepository`, `Embedder`, `QueryParser`. |
| `src/discovery/io/database/` | `PostgresTalentRepository` — every SQL statement lives here. |
| `src/discovery/io/ai/` | `VoyageEmbedder`, `LanguageModelQueryParser`. |
| `src/discovery/io/http/` | `search_controller` — request parsing, view models, empty-state copy. |
| `src/discovery/testing/` | `FakeTalentRepository`, `FakeEmbedder`, `FakeQueryParser`. |
| `src/models/talent.rs` | The framework model, for the embedding sync on write. |
| `database/migrations/` | `talents` with a `vector(1024)` column, HNSW and full-text indexes; `pg_trgm` for name lookup. |
| `tools/` | `export.sql` + `to_csv.py` + `import.sh`: MySQL dump → Postgres. |

### Tests

```shell
cargo test            # 52 tests, no database or API key needed
```

| Suite | Covers |
| --- | --- |
| `tests/unit_scoring.rs` | The fusion maths: normalisation, weighting, photo rescaling, neutral photo scores, preferred traits, the match percentage |
| `tests/unit_intent.rs` | The search plan: per-engine queries and their fallbacks, preferences, photo emphasis, reading the parser's reply |
| `tests/unit_name_phrase.rs` | Whether a phrase is a name — both apostrophes, accents, initials, descriptions |
| `tests/use_case_search_talents.rs` | The search use case against fakes, including photo search failing soft, preferences and photo emphasis |
| `tests/use_case_get_talent_profile.rs` | Opening a talent's profile |
| `tests/architecture.rs` | The layer law, the way phparkitect enforces it. Fails the build naming file and line when an import points outward. |

## Running it

Prerequisites: Rust (the project pins stable via `rust-toolchain.toml`; the framework
needs ≥ 1.99), Docker, and the production dump restored into local MySQL as `models`.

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

# 5. Embed adult talents' profile photos (~6 min for ~2,000 photos)
cargo run -- photos:embed

# 6. Serve
cargo run
# then open http://127.0.0.1:8000
```

Keys live in `.env`, copied from the workspace `.env`. `.env` is gitignored.

## Traits (prototype, 2026-12-08)

Talents and searches are described in the same open set of **traits**, so a search compares like
with like instead of hoping a vector lands near the right people.

**Talent side.** Each onboarding step is read on its own (`AnalyzeTalentTraitsAction`):

| Step | Read by | Example traits |
| --- | --- | --- |
| Personal details | code | `gender: male`, `age.band: 25-34`, `location.city: utrecht` (never names or contact details) |
| Skills, socials, exclusive countries | code | `skill: surfing`, `has: showreel`, `exclusive.country: nl` |
| Characteristics | language model, field by field | "Other" + "strawberry blonde" → `hair.color: strawberry blonde` and `hair.color: blonde` (0.8) |
| Professional background | language model, free text read for meaning | "Presenting, (voice)acting" → `experience: presenting`, `experience: voice acting`, `profession: presenter` (0.6) |
| Profile, portfolio, activity, tattoo photos (adults only) | vision model, up to 8 photos together | `hair.texture: wavy`, `face.features: freckles`, `facial.hair: full beard`, `look.style: streetwear` |

Every trait carries a confidence, the section it came from and its evidence. Photos never set
gender, age, ethnicity or similar facts: the prompt forbids it, and `allowed_from_photos` drops
them in code whatever the model writes.

**The registry** (`trait_facets`, `trait_registry`) is open: analyzers may add facets and values,
and are shown the registry so they reuse it. `traits:consolidate` merges true synonyms
("grey" into "gray", "surf" into "surfing"). A language model proposes each group and a second call
must confirm every member. Embeddings are deliberately **not** used for merging or matching:
Voyage scores "hair length: short" vs "long" at 0.97, the same as "blonde" vs "blond".

**Search side.** The parser reads the whole sentence into trait requirements (`must`, `prefer`,
`avoid`): "a man with a small nose and not having hair" becomes `gender male`,
`hair.length shaved`, `hair.style bald`, `face.nose.size small`. Requirements match the registry
by value or alias. Talents holding them join the candidate pool. Each candidate's trait score
(weight × confidence; a missing trait is neutral, an avoided one subtracts) is scaled to the best in
the pool and weighted 3.0. Requirements every candidate meets are left out, since they tell no one
apart. Results list the traits each talent matched.

```shell
./tools/import_sources.sh                     # onboarding sections from the restored MySQL dump
cargo run -- traits:analyze --limit 50        # or --id <talent> ..., --fresh to redo
cargo run -- traits:consolidate               # merge synonyms in the registry
open "http://127.0.0.1:8000/?analyzed=1"      # search only analyzed talents; &trait_weight=0 to compare
```

Known limits from the 50-talent trial: the vision model calls almost every nose "medium", so
"small nose" matches nobody yet. Photo readings of a single styled shot can conflict (tattoos
"none visible" in one call, "always visible" at 0.2 in another). The trait weight (3.0) is tuned
on six queries, not a golden set.


**Noses are read on their own.** Asked among thirty other traits, the photo model wrote
"medium" for all 197 noses. A separate call (the profile picture and the next two photos) compares
proportions on a 1–5 scale; 1 and 5 store at 0.9 confidence, 2 and 4 at 0.6. On the 250-talent
roster: 59 small, 127 medium, 12 large; widths 21 narrow, 174 average, 2 wide.

**What talents wear.** A third photo call records outfits photo by photo under `wearing.top`,
`wearing.bottom`, `wearing.outfit`, `wearing.footwear` and `wearing.accessory`, with colours
("navy shorts", "white suit") and the photos as evidence. A talent can hold several values per
facet. "A man wearing shorts" requires `wearing.bottom: shorts`, which any kind of shorts meets.
`clothing.top` is the clothing size from onboarding, not a garment. Outfits in a reference photo
are never asked for. `traits:analyze` without `--fresh` also re-reads talents analyzed with an
older `ANALYSIS_VERSION` (now `traits-v4`).

**Checking a match.** Each matched trait carries its evidence ("photo 5 shows …"), and the
profile's "Seen in these photos" section shows those photos large, numbered as the AI saw them
(`GET /talents/{id}/photos`). Analyzers reuse registry values for spelling only; the outfit
reading sees no registry at all, since listed coloured garments anchored it ("gray tie" for a red
one). A searched garment keeps only the colours the caster typed, and several required values of
one facet are alternatives.

**Unknown is not no.** A required look leaves out only talents whose record says otherwise: a
different value in a one-value facet (hair length, body size, country, ethnicity/looks), or read
photos that don't show a garment or tattoo. A talent with nothing on record is shown with
"? confirm …" (`unconfirmed_traits`): a driver's licence, language or work permit nobody has
recorded never empties a search. A ruled-out look hides whoever has it unless another source says
they don't; those stay with "⚠ check …" (`conflicting_traits`). Ethnicity filters on the
ethnicity field and the looks tags together, since few talents fill the field. Brief rules: looks
and origins are never locations, regions (EU, Schengen, Benelux…) expand to countries,
personality never filters, playing age widens the real age by 5 years, and the parser's lists and
numbers are accepted as values.

**Paste a whole brief.** The Brief tab takes a casting email as it arrives. One model call
(`SplitBriefAction`, `LanguageModelBriefReader`) splits it into roles. Each role becomes one search
written as a caster would type it, and wishes the brief states for everyone ("all talents in the
Benelux, Dutch-speaking") are repeated in every role. Dates, fees, buyout and "no competing
campaigns" are listed under the role as not checked by the search. `POST /search/brief` then runs
every role's search at once (about 10-20 seconds for three roles). The sidebar's gender, age,
country and hair filters are not applied, because each role states its own. Each role can be
opened as its own search, or searched with a mood photo: the Photo tab opens with the role's wishes
already in "Add details". The brief is never put in the page URL.

**Search by photo.** The Photo tab takes a reference photo (shrunk to 1024px in the browser) and
posts it to `POST /search/photo` with the usual filters in the query string. The photo is read
with the same prompts as talents' own photos, and its traits at 0.5 confidence or more become
preferences: they rank, never filter. The photo is also embedded with Voyage multimodal and
compared with talents' profile-photo vectors, at double the usual photo weight. Words typed beside
the photo are parsed as usual and win over the photo on the same facet ("must have long hair"
filters). Gender and age are never read from the photo; set them as filters. About 11 seconds a
search. With a talent's own portfolio shot as the reference, that talent ranked 1st to 11th of 24:
photo vectors exist for profile pictures only.

**Named looks filter.** A look the search names plainly ("long hair", "black eyes", "white skin")
is a `must`: only talents who have it are shown, and when nobody does there are no results,
never the nearest misses. A ruled-out look ("no tattoos") removes everyone who has it. Vague
wishes ("edgy", "natural look") only rank. Several ways of storing one wish share a `group` and
any one of them counts (a bald head is `hair.length: shaved` or `hair.style: bald`); a value in
the same facet that contains the asked one counts too ("very long" for "long"). Traits held below
0.5 confidence neither include nor exclude. Where a column already decides a wish (gender, a
recorded hair or eye colour, ethnicity, tattoos), the column filters, so talents not analyzed yet
are still found; every other named look can only be found among analyzed talents.

## Measured on this data

- **2,817** talents, all embedded. Embedding the full table: **~44s**.
- Search latency **2.4–4.4s** with the search plan (measured 2026-12-08 on six phrases), almost
  entirely the LLM parse, which now writes more output. It was 1.4–1.8s with a single string of terms. Retrieval itself is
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
| Hair colour recorded as `none` (bald): only 16, while several clearly bald men are `other` | 16 / 19 |

## What this POC deliberately does not do

- Photos rank by similarity only: there are no structured vision tags (hair texture, visible
  tattoos, styling) yet. The production design adds those as soft, confidence-weighted signals.
- No confidence weighting, because imported attributes carry no confidence. The
  proposal's `Σ(facet_weight × tag_confidence)` needs vision tags with confidences.
- Only the profile photo is embedded, not the portfolio in `photos`. A photo is not re-embedded
  when it changes; rerun `photos:embed --fresh`.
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

**The weights are untuned.** 1.0 text, 1.5 meaning, 0.75 photo, 0.4 completeness. They need a
golden set.

**HNSW returns 40 rows by default.** At 2,817 rows Postgres scans exactly and ignores the vector
indexes, so the 240- and 120-row branches fill. At production scale the planner will use HNSW,
which stops at `hnsw.ef_search` (40) rows; set `hnsw.iterative_scan = relaxed_order` so the
branches still fill under filters.
