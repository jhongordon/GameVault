# GameVault Application Architecture

**Status:** Proposed foundation for implementation
**Scope:** Architecture and implementation guidance; application features are not implemented by this document.

## 1. Project overview

GameVault is a Windows desktop application for managing a personal game library, backlog, play progress, collections, statistics, and recommendations. Version 1 is a single-user local desktop application: one local user owns the library and its related data. Multi-profile support is outside the initial scope. It uses React, TypeScript, Vite, Tauri 2, Rust, and SQLite. The existing Tauri 2, React, TypeScript, and Vite configuration is retained as the foundation.

The frontend owns presentation and temporary interaction state. Rust owns application workflows, validation, persistence, and external service access. SQLite is local persistence accessed only through Rust. External providers are isolated behind Rust adapters so provider-specific formats and failures do not become part of the core domain.

### Architectural principles

- Organize frontend code around product features and backend code around clear layers.
- Keep UI components focused on rendering and user input.
- Keep database and external API details out of React components and domain rules.
- Treat general game metadata and a user's library entry as distinct concepts.
- Track playtime using individual play sessions.
- Store a nullable personal rating on the user's library entry, constrained to whole numbers from 1 through 10.
- Validate all frontend input again in Rust and enforce durable invariants in SQLite where practical.
- Prefer small, explicit abstractions that solve current needs; add complexity when features require it.
- Preserve the existing framework/toolchain configuration unless a separately reviewed decision changes it.

## 2. Frontend architecture

The frontend uses React functional components and TypeScript. Code is grouped by feature, with shared UI and utilities kept separate from feature workflows.

- **App shell:** Top-level layout, navigation, and application-wide providers.
- **Pages:** Compose a screen from feature components and hooks.
- **Components:** Present data and collect input. They do not invoke Tauri or contain persistence rules.
- **Hooks:** Coordinate UI state and feature operations, including loading, errors, filters, and selection.
- **Feature services:** Expose user-oriented operations such as listing library entries or updating a play status.
- **Generated Tauri bindings:** The generated command functions are the only frontend layer that calls `invoke`; their command names and IPC input/output types come from Rust definitions.
- **Shared code:** Reusable components, common presentation types, formatting helpers, and styles. Feature-specific concepts stay in their feature directory.

SQLite is never opened by the frontend. All durable data is read or changed through Tauri commands whose TypeScript command functions and IPC DTO types are generated from Rust definitions. React state is used for transient concerns such as an open dialog or selected filter; persisted library, collection, and session data belongs in Rust and SQLite.

Start with React state and hooks for UI state. Add routing or a dedicated state/cache library only when the navigation or data-flow needs justify another dependency. Keep UI-only view models and component props in TypeScript; generate the types crossing the Rust IPC boundary from Rust.

### Rust-to-TypeScript type generation

Use Specta with Tauri Specta to generate TypeScript command functions and shared IPC DTO types from Rust command and type definitions. The generated binding file belongs under `src/integrations/tauri/` and is imported by feature services. Rust remains the source of truth for command names, input/output wire types, and Serde serialization shape. Feature services may provide higher-level frontend operations, but components should not call raw `invoke` or recreate IPC DTO definitions.

Tauri Specta integrates with Tauri 2 command registration and generates callable command bindings as well as types. Its tradeoffs are additional Rust dependencies, derive/registration requirements, and a generation step that must stay in sync with Rust changes. The Tauri Specta builder participates in runtime command registration; binding export can be restricted to a development or CI generation step. Some Rust or Serde type shapes may need explicit support or a simpler DTO shape; generated types describe the wire contract but do not perform runtime validation. Keep generated output reproducible, do not hand-edit it, and have CI regenerate/check it for drift. Pin mutually compatible Tauri Specta/Specta versions and verify their compatibility with the project's Tauri 2 version when dependencies are introduced; current v2 documentation describes release-candidate versions. Preserve existing Tauri plugins and route command registration through the Tauri Specta builder for commands it owns. Tauri capabilities remain an independent permission boundary.

References: [Tauri Specta documentation](https://specta.dev/docs/tauri-specta), [Specta type export documentation](https://specta.dev/docs/specta).

## 3. Rust backend architecture

Rust is organized into command, domain, service, repository, database, and integration layers.

- **Commands:** Tauri IPC entry points. Parse typed DTOs, validate boundary inputs, call services, and return serializable results.
- **Domain:** Core entities, value rules, and invariants independent of Tauri, SQLite, and provider APIs.
- **Services:** Application workflows and business rules, such as adding a game to a library or recording a play session.
- **Repositories:** SQLx queries and persistence mapping. Repositories expose domain-oriented operations rather than raw SQL to commands.
- **Database:** SQLite connection pool setup, startup initialization, and migration execution.
- **Integrations:** Provider adapters that translate external requests and responses to internal domain types.
- **Errors:** Typed internal errors and conversion into a stable, user-safe IPC error format.

`lib.rs` composes shared state, plugins, and command registration. `main.rs` remains the small executable entry point. Commands should be thin: workflows involving validation, transactions, or more than one repository belong in services.

## 4. Proposed folder structure

```text
GameVault/
├─ docs/
│  └─ architecture.md
├─ public/
├─ src/
│  ├─ app/
│  │  ├─ navigation/
│  │  └─ providers/
│  ├─ features/
│  │  ├─ library/
│  │  │  ├─ components/
│  │  │  ├─ hooks/
│  │  │  ├─ pages/
│  │  │  ├─ services/
│  │  │  └─ types.ts
│  │  ├─ backlog/
│  │  ├─ collections/
│  │  ├─ statistics/
│  │  └─ recommendations/
│  ├─ integrations/
│  │  └─ tauri/
│  │     └─ bindings.ts  # generated from Rust; do not edit by hand
│  ├─ shared/
│  │  ├─ components/
│  │  ├─ hooks/
│  │  ├─ styles/
│  │  ├─ types/
│  │  └─ utils/
│  ├─ App.tsx
│  ├─ main.tsx
│  └─ vite-env.d.ts
├─ src-tauri/
│  ├─ capabilities/
│  ├─ icons/
│  ├─ migrations/
│  ├─ src/
│  │  ├─ commands/
│  │  ├─ database/
│  │  ├─ domain/
│  │  ├─ integrations/
│  │  ├─ repositories/
│  │  ├─ services/
│  │  ├─ errors.rs
│  │  ├─ lib.rs
│  │  └─ main.rs
│  ├─ Cargo.toml
│  └─ tauri.conf.json
├─ package.json
├─ package-lock.json
├─ tsconfig.json
└─ vite.config.ts
```

This is a destination structure, not a requirement to create empty modules upfront. Feature folders keep related screens and workflows close together. The Tauri frontend integration folder centralizes generated IPC bindings. Rust folders make it clear which code is an IPC boundary, domain rule, workflow, persistence operation, or provider adapter. Existing configuration and icon directories remain in place.

## 5. Database architecture and migration strategy

SQLx with SQLite is the selected persistence approach. Rust initializes a SQLite database in the operating system's per-user application data directory, creates a connection pool, configures foreign-key enforcement and a practical busy timeout, and runs pending migrations before exposing database-backed commands. The v1 database is scoped to the one local user, so initial library and collection rows do not need a profile/user foreign key. Multi-profile support would add an ownership/profile model and associated constraints through future migrations; it is not part of the initial schema.

Database-backed Tauri commands, application services, and repository operations use Rust `async`/`await`. Commands await service calls, services await repository operations, and repositories await SQLx pool/query/transaction operations. Use SQLx's asynchronous pool and a runtime feature compatible with the Tauri application's async runtime. Do not perform synchronous database calls on the UI thread, hold blocking mutex guards across `.await`, or wrap ordinary SQLx operations in `spawn_blocking`. Keep SQLite transactions short because SQLite serializes writers. Reserve Tauri's blocking task facility for genuinely blocking synchronous work or CPU-heavy processing, not normal async SQLx queries. Initialize the pool and apply migrations during startup before database-backed commands are available.

Repositories use parameterized SQLx queries. Services use transactions for workflows that must update related rows atomically. A database error is logged with technical context in Rust and translated to an appropriate safe IPC error; raw SQL details are not shown to users.

Title search and case-insensitive title ordering use SQLite's built-in `NOCASE` collation. SQLite's default `NOCASE` behavior is ASCII-oriented and does not provide full Unicode case folding, so international titles may not match or order case-insensitively as users expect. Revisit Unicode-aware search only when its behavior and implementation approach are approved; do not add custom collations or search dependencies implicitly.

Migrations are versioned SQL files under `src-tauri/migrations/`, applied in order by SQLx. Applied migrations are treated as immutable: later schema changes add a new migration rather than editing an old one. Startup should fail clearly if a migration cannot be applied, rather than silently running with an unknown schema. Migration tests should verify both a fresh database and upgrades from prior schema versions.

Use database constraints for durable invariants: primary and foreign keys, uniqueness, non-null requirements, and checks such as ratings from 1 through 10. Index foreign keys and frequently filtered or sorted columns when query patterns are established. Enable foreign-key enforcement for each SQLite connection.

The database enforces the canonical UTC ISO 8601 timestamp form `YYYY-MM-DDTHH:MM:SSZ` at whole-second precision through SQLite `strftime` checks. When timestamp-writing functionality is implemented, Rust must strictly parse timestamp input, validate UTC, and serialize it in this canonical form. No Rust timestamp-writing implementation is currently part of the schema work. The initial schema uses SQLx migration `0001_initial_schema.sql` and creates the six approved domain tables.

## 6. Core domain entities and relationships

The initial model distinguishes catalog facts from the local user's personal relationship to a game.

### `games`

General metadata for one trackable product: required title and optional platform, edition, developer, publisher, release date, description, and cover image URL. Platform and edition variants are separate game records. Titles are not unique. This table does not hold personal status, wishlist membership, rating, or playtime. Metadata can be incomplete or updated from providers.

### `library_entries`

A single local user's relationship to a game: `game_id`, independent `is_wishlisted` Boolean, ownership status (`unknown`, `owned`, or `not_owned`), progress status (`backlog`, `playing`, `on_hold`, `completed`, or `dropped`), optional personal rating (integer 1-10), notes, and timestamps. A unique constraint on `game_id` ensures at most one library entry per game. There is no profile table or user ID in v1. Deleting a library entry also deletes its play-session history; future application functionality must request user confirmation before performing that deletion.

### `play_sessions`

Individual play records linked to a `library_entry`, with start timestamp, optional end timestamp, integer duration seconds, and `tracked` or `manual` duration source. Unfinished sessions have no end or duration and use the tracked source; finished sessions require both end and duration. End time cannot precede start time, durations cannot be negative, and a unique partial index permits at most one unfinished session across the application. Session durations are the source for playtime totals.

### `collections` and `collection_games`

Named user collections and a join table linking collections directly to games. Collections can include games regardless of ownership or library membership, and a game can appear in multiple collections. Collection names use SQLite `NOCASE` uniqueness.

### `external_ids`

Provider name and text external identifier linked to a GameVault `games` record. A primary key on `(provider, external_id)` prevents duplicate mappings. Provider-specific payloads do not define the core game model.

Relationship overview:

```text
games 1 --- 0..1 library_entries 1 --- * play_sessions
  |
  +--- * collection_games * --- 1 collections
  +--- * external_ids
```

Statistics such as total playtime are derived from valid play sessions rather than stored as a second independent total that could drift. If performance later requires cached aggregates, they should be treated as rebuildable projections.

## 7. Tauri IPC communication conventions

React communicates with Rust using Tauri commands only. Each command has an explicit, typed request and response DTO and a stable command name. Use consistent camelCase field names at the TypeScript boundary (with Serde rename configuration where needed).

Conventions:

- Prefer task-oriented commands such as `library_list`, `library_add`, or `play_session_finish` over generic commands that expose arbitrary SQL or database operations.
- Keep input DTOs narrow and validate IDs, strings, numeric ranges, and enum-like values in Rust.
- Return domain-oriented DTOs, not database rows or SQL implementation details.
- Define a stable error envelope with a machine-readable category/code and a safe human-readable message. Do not expose credentials, SQL text, file paths, or provider response bodies to the UI.
- Keep command handlers thin and delegate workflows to services.
- Do not return large unbounded result sets; use filters and pagination where expected library sizes require it.
- Import generated command functions from the central binding module so command names and IPC payload types are not duplicated across components.

This boundary means the UI can change its presentation without taking ownership of persistence, while Rust can change query details without changing every component.

## 8. External integration architecture

Each gaming platform or metadata source is implemented as an adapter under Rust `integrations/`. An adapter handles provider-specific HTTP, authentication, request/response formats, rate limits, and errors, then returns normalized internal types. Services coordinate those adapters with repositories; repositories persist normalized results and provider ID mappings. Backend HTTP work should use an async client compatible with the Rust/Tauri runtime and be awaited by async services; it does not use the WebView's `fetch` path.

Provider data must not silently overwrite personal fields such as library status, rating, or play sessions. Imports and refreshes should be safe to retry and should track enough provider identity/provenance to avoid creating duplicates. External calls need timeouts and user-visible failure states. Credentials and tokens must remain out of frontend code, logs, and ordinary game records.

Steam account linking/import and metadata lookup should be treated as separate workflows because they have different authentication and privacy needs. The provider list, authentication flow, sync direction, conflict policy, and attribution requirements are decisions for the relevant integration phase.

## 9. Security considerations

- Keep Tauri capabilities least-privileged; grant only the permissions required by implemented features.
- CSP governs WebView content and frontend resource/network access. Replace the current `csp: null` configuration with an intentional policy before enabling remote frontend resources, such as game cover images, or frontend network calls. Define image and connection sources explicitly and narrowly. Rust backend HTTP requests are outside the WebView CSP and need separate controls in the integration/client layer.
- Never trust frontend validation; validate command inputs and enforce data integrity in SQLite.
- Use parameterized SQL and avoid commands that accept arbitrary paths, SQL, shell text, or unrestricted URLs.
- Keep provider credentials in Rust-controlled secure storage appropriate to the chosen authentication model; do not commit secrets or write them to logs. Select the credential-storage approach before implementing authenticated integrations.
- For Rust HTTP integrations, use fixed/allowlisted provider hosts, HTTPS, request timeouts, bounded response sizes, safe redirect behavior, and input validation before constructing requests. Avoid accepting arbitrary URLs from the frontend, and handle credentials only in the adapter/service boundary with redaction in logs.
- Treat provider responses and game descriptions as untrusted data. Render text safely and validate/allowlist remote image sources.
- Store the database in the user's app-data directory and apply appropriate filesystem access boundaries.
- Avoid logging personal library content or tokens unless needed for a specific diagnostic, and redact sensitive values.

## 10. Testing strategy

Testing should follow the same boundaries as the architecture.

- **Rust domain unit tests:** Status transitions, rating bounds, session duration validation, and other rules without a database.
- **Repository/database tests:** Use temporary SQLite databases, apply real migrations, and test constraints, transactions, queries, and upgrades.
- **Service tests:** Verify workflows such as adding a game and recording a session, using repository fakes or a temporary database where useful.
- **Integration adapter tests:** Test provider-to-domain mapping, pagination, error handling, and retry-safe identity behavior with controlled responses; do not require live credentials for normal tests.
- **IPC binding checks:** Regenerate Specta/Tauri Specta bindings from Rust command definitions and fail CI if committed generated output is stale. Do not edit generated bindings by hand.
- **Frontend tests:** Test component rendering, form validation, loading/error states, and feature hooks with mocked typed command wrappers.
- **Quality checks:** Run the existing TypeScript/Vite build and Rust formatting/check commands as implementation proceeds. Add test tooling only when selected and justified; this proposal does not add dependencies.

## 11. Implementation roadmap

1. **Completed — SQLite foundation and initial schema:** Configure the SQLx pool and embedded migration startup, then create and verify the six-table schema in `0001_initial_schema.sql`.
2. **Establish module and IPC conventions:** Create the app shell/feature boundaries and Rust command/service/domain boundaries while preserving the existing Tauri, React, TypeScript, and Vite setup. Add compatible Specta/Tauri Specta dependencies, configure the runtime command builder, and establish a reproducible binding-generation/check step; keep Rust as the IPC contract source.
3. **Implement the first vertical slice:** Add and list a game through generated React binding to Tauri command to async service to async repository to SQLite.
4. **Implement library and backlog workflows:** Add status changes and a 1-10 personal rating with UI and database validation.
5. **Implement collections:** Add collections and membership operations with transaction and constraint coverage.
6. **Implement play sessions and statistics:** Record individual sessions, implement the approved session rules, and derive playtime and completion statistics.
7. **Add one external adapter:** Select a provider and define credential, sync, attribution, and conflict policies before implementation.
8. **Add recommendations:** Begin with understandable rules over local user data and consider more complex approaches only when data and product needs justify them.
## Decisions still requiring approval

The following are not fixed by the confirmed architectural choices and should be agreed before the affected feature is implemented:

- External providers, Steam authentication method, credential storage, sync direction/frequency, conflict handling, and metadata attribution.
- Backup/export and database recovery expectations.

GameVault v1's single-user local assumption is fixed. Multi-profile support is outside initial scope and may be introduced later through migrations.
