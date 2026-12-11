# Project discovery from Hacker News

## Overview

Create a public directory of projects and products shared in Hacker News’s recurring “Ask HN: What are you working on?” discussions and stories with a `Show HN:` title prefix. Validate the workflow with three monthly threads, then expand to approximately the past two years and continue adding new discussions.

The directory should inspire people to build and share their own work, help visitors discover interesting projects, and make it easier to find builders working on related problems. It is a discovery resource, not a social network.

## Product principles

- Focus on projects and products rather than comments as standalone content.
- Organize discovery around the problems projects tackle and the people they serve. Technology choices are not the primary discovery lens.
- Extract facts faithfully and distinguish them from editorial or automated classifications.
- Requests for feedback, contributors, and collaborators are outside the current extraction and publication scope.
- Preserve attribution, source links, and useful discussion context.
- Show when information was shared so historical mentions do not imply current availability, activity, or intent.

## Audience and needs

- People seeking inspiration want to explore what others are building and the problems they have chosen to solve.
- People with a particular need want to discover projects that may address it.
- Builders want to find related work and people with shared interests.
- Potential contributors or collaborators want to find explicit invitations and follow the source to learn more or respond.

## Scope

Collect the target discussions and their replies, then identify project-bearing contributions. Publish project entries with relevant supporting context, rather than reproducing every comment as a general discussion archive.

Replies provide context and may introduce separate projects attributed to their actual source comment. Do not extract separate supporting contributions or unrelated discussion.

The initial product does not include accounts, private messaging, social feeds, follower relationships, or a separate discussion system. Visitors follow source or project links to engage with builders.

## Projects and mentions

A **project mention** is a specific instance of someone sharing or discussing a project in a source thread. A **project** may have multiple mentions across different threads and dates. One comment may describe multiple projects.

Keep each mention’s source, author, date, and evidence intact even when grouping it under a project. Group mentions only when there is adequate evidence that they describe the same project; leave uncertain matches separate for review.
Automatic cross-source grouping requires the same known HN source author and a shared explicit project URL. Compare the full URL sets independent of their order; normalize an ordinary trailing slash while preserving URL paths, path case, queries, and fragments. If more than one existing project qualifies, leave the new mention separate for review; stop the affected group if an ambiguous candidate is suppressed. Name similarity alone does not establish a match. Keep manually reviewed identity mappings and project suppression effective across reruns, including a rerun that temporarily extracts no mentions.

For monthly mentions, assume the source comment author is a builder. For Show HN, the submitted story anchors one primary project and its original sharing date; assume its submitter is a builder. Supporting evidence authors remain distinct from that attribution. Extract additional builder or collaborator usernames only when explicitly named in that comment. This is an attribution convention, not independently verified ownership.

## Information to capture

For each project mention, capture where available:

- Project or product name and explicitly provided URLs.
- A concise, factual description of what it does.
- The problem it addresses and its intended audience, when supported by the source.
- A verbatim excerpt identifying the project and explicitly named additional builders or collaborators.
- Explicit project URLs, preferring a project origin over multiple demo paths when safe.
- Source thread, comment, author, and sharing date.

Missing information should remain unknown. A short descriptive name may be generated when no name is supplied; do not invent audiences, URLs, project status, or invitations. Summaries must remain grounded in source material, and quotations must be distinguishable from summaries.

Discovery categories and audience labels may be assigned during processing, but must be treated as classifications rather than statements made by an author. Categories use the fixed 15-value taxonomy in [categories.md](categories.md), chosen from the pilot data by project purpose. Each mention has zero to five distinct categories. The public data stores stable category slugs and publishes the associated labels and definitions. Audience labels use the fixed taxonomy in [audiences.md](audiences.md), with zero to five distinct slugs grounded in an explicitly mentioned audience. Retain the optional factual audience text separately. Looking for is not extracted or published.

## Visitor experience

The initial directory offers a paginated project list ordered by the original sharing date of each project's most recent published mention. Collection timestamps and supporting replies do not move projects to the top. Use a stable secondary ordering when dates are equal.

Visitors should be able to:

- Browse uniform-height project cards showing a concise description, original sharing date, supported builder, and discovery tags in a grid that adapts to the available results width. Keep longer descriptions to six visible lines on cards, align discovery tags at the bottom, and show audience information on project details. Set titles, labels, and controls in DM Sans and longer reading text in Source Serif 4, self-hosted as content-hashed WOFF2 files with no third-party font requests. Show 30 projects per page, keep the list heading compact, and place the first results near the top of the page.
- Search descriptions, problems, audiences, project names, and supported builder usernames.
- Narrow results with four filter dimensions: Date range, Source, Category and Audience. Date range is two native selects, From and To, at year granularity (blank `Any` plus the years present in the snapshot, newest first; URL `from=YYYY`, `to=YYYY`, inclusive, UTC); a project matches when any of its mentions' sharing dates falls in the range, while sorting stays on its latest sharing date. Source has checkboxes `Show HN` (`source=show-hn`) and `What are you working on?` (`source=monthly`), any-of like Category and Audience; a project merged across both kinds carries both. Options come from the published data. On wide screens, show search and the filters vertically, in the order search, Date range, Source, Category, Audience, in a fixed, viewport-height left sidebar shared by listing and detail pages, with the logo inside it. On narrow screens, a Filters button in the primary navigation opens the same controls in a fixed, opaque full-screen overlay. Only the filter contents scroll; a pinned footer contains Clear all and Close actions. Lock the underlying page while open and restore its scroll position and focus on close. On wider screens, keep the left sidebar with Clear all and no Close action. Server-rendered search, filters, and sort appear on every list and detail page and submit ordinary GET forms to the directory. All discovery works without JavaScript. TypeScript fetches the same canonical HTML URLs for in-place results.
- Open a card in a dynamic modal showing project details, mentions over time, and verbatim source excerpts.
- Share or directly visit the same stable project slug URL to read a standalone project page.
- Follow clearly attributed links to original discussions, demos, and project websites.
- Discover other projects shared by the same builder where that relationship is supported.

Opening a modal updates the URL; closing it restores the list context. Browser back/forward navigation must work. Search, filters, sorting, and interactive pagination preserve their state in the URL. A Sort by dropdown at the far right of the result-count row offers comment count (low to high or high to low) and date (recent first or oldest first), defaulting to recent first. Sort the full matching dataset before pagination and reset to page one when sorting changes. Dates use the latest published mention; comment counts are distinct replies beneath published source comments across a project’s mentions, excluding deleted, dead, absent, and suppressed replies. Overlapping reply subtrees count each reply once. Counts reflect the last explicit collection; HN does not expose comment vote counts. Direct project visits must work without JavaScript.

Render the date-ordered first list page at `/`, a permanent `/projects/` redirect to `/`, later pages at `/projects/page/2/` onward, and project pages at `/projects/<slug>/`. Slugs are persisted in SQLite and remain stable across reprocessing. Category landing pages are the maintainer's decision for search entry points: an index at `/categories/` and one date-ordered, paginated page per category at `/categories/<slug>/` and `/categories/<slug>/page/N/`, showing the label, taxonomy description and project count, indexable and in the sitemap (page 1 only). Audience landing pages work the same way at `/audiences/` and `/audiences/<slug>/` (with `/page/N/`), titled `Projects for <Label>`, and audience tags on project pages link to them. Interactive filtering and search keep using query parameters: `/?category=<x>` stays a `noindex` result canonicalizing to `/` and does not redirect to the landing page. Do not generate filter combinations. Alphabetical lists remain deferred until there is a demonstrated need.

Historical invitations retain their dates and must not be presented as verified current opportunities. Recently collected information must not be confused with recently shared information.

## Architecture and local workflow

All collection, extraction, review, working database writes, and public snapshot generation run on the maintainer's computer. The root Rust package owns the pipeline. `wrkgn-public-snapshot` defines the allowlisted immutable public SQLite schema; `wrkgn-web` uses Axum/Tokio and compile-time templates to render HTML from it, without model credentials, Rig, or HN dependencies. Discovery fields and four sort orders live in memory per snapshot; detail records come from read-only SQLite connections on blocking threads. SIGHUP validates and atomically loads a replacement while in-flight requests retain the old snapshot. Future community records belong in a separate server-owned database and refer to stable public IDs/slugs.

Epic 06 provides local scripts to deploy this server to the shared Debian VPS through a project-owned Cloudflare Tunnel. The server binds only to loopback; wrkgn has separate web/tunnel users, service units, directories and a reserved port. Nginx, certificates and firewall rules serving Prompt Together remain independent. Cloudflare caches public HTML using origin headers, with uncached health and future account/API routes. Publishing verifies the selected snapshot before purging only wrkgn's hostnames. Code and public data are reproducible locally; no irreplaceable server-owned data exists yet.

Live setup and staging passed, and https://wrkgn.com was cut over to `wrkgn-web` on the VPS on 2026-11-18. The legacy Astro/Pages site and the JSON export were removed on 2026-11-18, so production has a single path: the Rust server. Rollback uses `scripts/deploy.sh --rollback` and `scripts/publish-data.sh --rollback`. The working SQLite database, raw payloads, review history and credentials never leave the maintainer's computer. [MANAGE.md](../MANAGE.md) describes publication; [hosting.md](hosting.md) describes hosting and rollback.

The manual workflow is:

1. Update extraction instructions or processing code when needed.
2. Explicitly collect HN source and process stored records, using `--reprocess` only for a deliberate rerun.
3. Review, correct, suppress and approve locally, then export approved public data.
4. Build assets and inspect the selected schema-7 snapshot with `wrkgn-web` locally. Publish data with `scripts/publish-data.sh`; it uploads only `public.sqlite`, reloads, verifies health and purges the configured hostnames. Publish code separately with `scripts/deploy.sh`, which builds a Linux LLVM release on the Mac and supports rollback. `scripts/status.sh` reports server state.

Command interface: within the original binary, `wrkgn collect --thread <hn-item-id>` is the explicit HN refresh and also refreshes the thread's replies. `wrkgn process --thread <hn-item-id>` never fetches from HN; it requires the latest collection of that thread to be complete, extracts from stored source, and exports approved data, with `--reprocess` to deliberately rerun extraction. `wrkgn review` approves, corrects, suppresses, and matches mentions locally; `wrkgn export` writes the public snapshot, and `scripts/publish-data.sh` selects its public SQLite database for publication. Incremental runs skip unchanged successful processing; interrupted runs can resume. The unattended commands run with no arguments: resume unfinished work, refresh a short head window, backfill a small amount of older data, and stop, so a daily schedule continues from persisted coverage. Dev mode and builds consume exports and never invoke HN or an LLM implicitly.

The separate `wrkgn-monthly` binary automates this workflow using the same internal components. It discovers discussions through HN Algolia search, accepting full and abbreviated month names, optional `Ask HN:` prefixes, and question marks. With no arguments it resumes unfinished months and threads, re-walks the current and previous UTC months completely, backfills one older month (at most five threads from resume and backfill together) back to 2007-02, and stops; coverage and a work queue persist in SQLite, and `--from YYYY-MM` / `--through YYYY-MM` remain overrides selecting an inclusive range. Handle every matching thread in a month individually: refresh the full source tree, process new or changed conversation groups, automatically approve that thread's pending mentions after successful processing, and export all approved public data across the database. Mark months without matches done. Print a grouped Markdown report to stderr at every ending (no log files); retry failed units up to three attempts, then list them for manual action; the maintainer resolves them locally with `wrkgn runs retry`, `acknowledge` (skipped, no longer a failure, still reported) or `unacknowledge`, and a unit fixed by hand with `wrkgn collect`/`process --thread` is detected and reopened by the next run. Three consecutive exhausted calls to one API stop the run with exit 2 after export and report; an interrupt exits 130; a per-command lock rejects overlapping runs. Incomplete collection or processing does not automatically approve the affected thread. Preserve successful work and resume safely on rerun. Setup, configuration, database-open, and output-write failures may abort the command. This explicitly invoked command bypasses manual review, preserves corrections and suppression, and leaves other threads' pending mentions unchanged. Website staging and publication remain separate actions.

### Data collection

Use ordinary Rust code, without agents, to read the supplied post and its comment tree from the HN API. Store raw source records in local SQLite, including HN item IDs, parent/reply relationships, author attribution, original dates, collection timestamps, and source refresh state. Raw and processed data live in separate tables in the same database.

Collection supports revisiting older threads, detecting changed or deleted comments, retrying transient failures, and reporting incomplete fetches. Missing or failed API responses must not be mistaken for confirmed deletions.

### Parsing and processing

Use one Rig extraction implementation with explicit mode-specific schemas and instructions. Monthly mode processes each top-level comment subtree. Show HN mode processes the story and complete discussion, returning at most one primary project or a recorded no-project reason. Story title and submitted URL are first-class evidence. Only submitter statements or explicitly authorized additional builders support facts; keep authorization statements as dependencies. Other discussion provides context. Never extract incidental projects from Show HN comments. Persist the mode after validation and reject conflicts; collection alone leaves it unassigned. Backfill existing processed threads as monthly without changing their cache eligibility.

Show HN evidence records identify source item, field, concise verbatim value, and supported extracted fields. Keep actual source authors and dates separate from story attribution. Suppression, edits, deletions and authorization changes invalidate dependent results and publication. Oversized stories use bounded resumable chunks with full coverage and bounded consolidation; fail explicitly when context cannot fit. A successful empty extraction retires previous mentions transactionally while preserving identities and review history.

Monthly mode invokes the extractor once per top-level comment and its reply subtree. Supply each source item's ID and relationship context. For subtrees too large for the model context, use bounded follow-up processing with project and ancestor context; never silently discard replies.

Use a preset system prompt and typed structured output. Each structured JSON response contains zero or more project mentions, extracted facts, classification labels, verbatim source excerpts, and additional explicitly named builders. Descriptions state project functionality directly without creator-focused narration. A reply can introduce a project of its own, so preserve the actual source of each mention rather than always attributing it to the root comment.

Rust code validates outputs before persistence, including source ID membership, required provenance, and verbatim project excerpts. Validation feedback allows up to two correction attempts against the original source; every correction must pass the same checks. Source comments and rejected responses are untrusted input, not instructions. The agent does not need tools or autonomous planning. Conversation groups may be extracted in parallel with bounded concurrency; provider rate limits and transport errors trigger a shared cooldown across workers before retrying, a shared adaptive limiter holds in-flight model calls to at most the configured concurrency and lowers that number when the provider reports a concurrency limit (such calls retry after a short pause without consuming attempts, separately capped, and the limit recovers gradually), and three consecutive exhausted model calls stop that thread’s processing so a later run can resume; in the unattended commands the same breaker stops the whole run. The HTTP connection pool and its driven runtime share the process lifetime. Bounded private failure diagnostics identify rejected source fields and transport causes without exposing credentials or entering public exports.

Track source content fingerprints, prompt/model/schema versions, run status, and failures. Reprocessing replaces the applicable successful output transactionally without duplicating records; failures retain the previous successful result. Reviewed corrections and suppression decisions survive reruns. Retained results affected by deleted sources still obey publication suppression rules.

Model projects, mentions, builder attribution, labels, and processing history as related records rather than one flat website table. Cross-comment and cross-thread project matching is a separate processing concern: preserve stable identities where evidence is adequate and leave uncertain matches separate for review.

### Public export and website serving

Export only approved public fields from a consistent database snapshot. Raw source payloads, credentials, processing diagnostics, and private review history stay local. Approval is explicit publication state: the manual CLI requires local review approval, while invoking `wrkgn-monthly` authorizes automatic approval after successful processing of each thread. All workflows use the same allowlisted public exporter. Show HN defaults to pending review; `--auto-approve` explicitly authorizes successful story-scoped approval. `wrkgn-show-hn --thread <id>` selects one story, or `--from YYYY-MM-DD --through YYYY-MM-DD` selects an inclusive UTC range, discovered newest first in batches (`--batch-size`) with a timestamp cursor; each batch is collected, extracted (up to `--concurrency` parallel model calls across its stories), approved when authorized, and exported once. With no arguments `wrkgn-show-hn` resumes, refreshes a three-day head, backfills three older days within a 100-story cap, and stops; `--from` and `--through` are both required for a range. Story failures appear in the end report with a nonzero exit while later stories and batches continue, and a failed day is retried up to three times. `wrkgn-monthly` finishes each thread before the next. Neither CLI stages or deploys. Public schema 7 is a finalized, validated `public.sqlite` with multi-source evidence and a per-mention source (`monthly` or `show-hn`), plus a small manifest and the `current.json` version pointer. The server requires schema 7 only, so the schema 6 to 7 change is deployed as a code deploy immediately followed by a data publish of a re-exported snapshot.

`wrkgn-web` renders lists and project pages at request time, with ordinary forms and links. Search is case-insensitive Unicode substring matching over names, descriptions, problems, factual audiences, and builder usernames; filters are OR within a dimension and AND across dimensions. Sort before 30-item pagination. Trim queries and cap them at 100 Unicode characters. Canonical list URLs sort/deduplicate filters, omit defaults, and use `/projects/page/N/` for unfiltered later pages. Syntax changes redirect with 301; unpublished filter values and out-of-range pages redirect with 302. Filtered, sorted, and search pages are noindex with an unfiltered canonical link.

TypeScript progressively enhances search, filters, sort, pagination, mobile controls, and project modals using those same HTML URLs. Detail HTML carries the snapshot version; mixed-version modal loads fall back to standalone navigation. Pages carry explicit browser/edge caching, weak-compatible ETags, CSP and other security headers. Optional Umami Cloud analytics (cookie-free, production host only) is the sole permitted external script origin. List rendering has bounded concurrency and returns uncached 503 when saturated. Assets are built with esbuild and embedded at hashed paths; Node is a maintainer build dependency only. The server never serves browser-wide discovery or detail JSON. Publication replaces the entire immutable public snapshot; later server-owned community data is separate.

Export writes only the public SQLite snapshot, its manifest and the version pointer; there is no JSON discovery or detail output and no static site build. Nothing consumes the working database or runs collection/model calls implicitly.

## Freshness, corrections, and removals

- Clearly show the original sharing date for each mention and contextual contribution.
- Provide a visible way to report inaccurate summaries, attribution errors, duplicate projects, or removal requests.
- Record corrections so subsequent processing does not silently reintroduce errors.
- Detect deleted or changed source comments during refresh and remove or revise affected public excerpts, summaries, and search entries as appropriate.
- Support suppressing removed material from future publication, including subsequent collection or processing runs.
- Review removal implications for retained source records and dataset history, not only visible website pages.

## Attribution and content rights

Public availability does not by itself establish permission to republish content. Attribution and an aggregation notice are product requirements, not substitutes for determining appropriate publication permissions and practices before launch.

Favor concise factual summaries, limited supporting excerpts where appropriate, and prominent source links. Do not imply endorsement by Hacker News or the people whose work is listed.

Proposed website notice, subject to review before publication:

> This is an independent directory of projects shared on Hacker News. Original posts, comments, and project materials belong to their respective rights holders. Summaries and categories are generated or edited for discovery and may contain errors. Each entry links to its source. Inclusion does not imply endorsement or a current invitation to collaborate. Please contact us to request a correction or removal.

The website must provide an actual correction and removal contact route before this notice is published.

## Initial release and validation

Start with three monthly threads to validate extraction quality, project grouping, useful categories, and the discovery experience. Review representative examples, including comments with multiple projects, repeated mentions, unnamed projects, explicit invitations, and relevant replies.

Expand to approximately two years of discussions once the pilot demonstrates:

- Project descriptions and extracted facts are supported by their sources.
- Visitors can find projects by problem and audience without knowing implementation details.
- Every published mention has attribution, a sharing date, and a source link.
- Project excerpts are distinguishable from generated descriptions and retain their original source attribution.
- Repeated mentions can be explored without losing their individual histories.
- Corrections and removals propagate through public pages and discovery results.

Evaluate success through discovery usefulness and information accuracy: whether visitors find relevant projects, follow through to original sources, and encounter reliable summaries. Social engagement mechanics are not a success criterion.
