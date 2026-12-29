# CAP 0.3.4 · Local library

[Français](BIBLIOTHEQUE.md) · [Project guide](README.en.md)

## Conversations in an isolated reader

Build the Mac trial using `CAP_ECHANGES=1` and `mac/build.sh`. The launcher verifies the package and local signature. The program requires `--echanges CHEMIN_ABSOLU SHA256_BASE` or, for approved attachments, `--echanges CHEMIN_ABSOLU SHA256_BASE:SHA256_ANNEXES`. It checks the local file and opens a transaction before reading. This special build refuses ordinary startup. The reader offers no mission commands or persistent preferences, accepts no path from the page and uses no network or remote account.

A separate tool, `cap-echanges`, accepts an operator-approved, privately prepared JSON batch. It does not scan directories. Selection, source and permissions checks and attachment matching take place outside the window. Imported text remains data even if it looks like a command. Tests use no actual private or technical documents. Command names, fields, variables and sample queries below match the French examples exactly.

```sh
cargo build --offline --locked --release -p cap-bibliotheque --no-default-features --features sqlite-integree --bin cap-echanges
outil=target/release/cap-echanges
"$outil" "$BASE" admettre "$LOT" "$SHA_LOT"
"$outil" "$SUIVANTE" prolonger "$BASE" "$SHA_BASE" "$AJOUT" "$SHA_AJOUT"
"$outil" "$BASE" "$SHA_BASE" echanges domaines
"$outil" "$BASE" "$SHA_BASE" echanges liste '' 'phare digue' 0
"$outil" "$BASE" "$SHA_BASE" echanges lire "$FIL" "$NOEUD" 'phare digue'
```

Use private, local, trusted parent directories and absolute database paths with no other writers. Check file hashes separately. Initial creation takes 1–30 threads. Each extension accepts 1–750 threads with limits of 32 MiB per batch, 10,000 threads and 512 MiB per database. Never combine batches with different scopes. The external preparer checks classification and exclusions before each call.

Each generation starts from a fresh copy of the previous file after verifying its hash and checking that no SQLite sidecars exist. A transaction adds threads, messages and full-text entries. SQLite checks and file synchronisation precede publication without overwriting. A `true` response indicates a new generation. Repeating an identical admitted batch returns `false`, keeps the starting database and creates no file. Conflicts and partial overlaps are rejected. Inspect the new file, compare lineage and texts, then compute its hash before using it as a new starting point. After interruption, check the on-disk result before deciding whether to resume. Resilience to total storage loss or a power outage remains unproven.

The reader checks the hash at startup and keeps a read-only transaction open. The technical channel `"$outil" "$BASE" "$SHA_BASE" serie` reads one JSON array of strings per standard-input line with an 8,192-byte limit including the line ending. It accepts the same read commands as the window, such as `["echanges","domaines"]`. Keep replies private.

See `bibliotheque/tests/echanges.rs` for a complete fictional example. Each source thread has a canonical UUID. Node names are local to the thread. Part arrays preserve texts. Nodes without visible text retain their relationships. A thread requires one root and a current pointer. Internal IDs are UUID v4. Replaying a batch on the same database preserves IDs. Rebuilding from scratch creates new IDs. If interrupted or inconsistent, keep the copy and use a different fresh path after checking. A local hash cannot guarantee provenance or freshness. Do not merge or migrate the live database.

Search groups whole words from titles and messages by thread. Every term is required. Matches within one title or message come before those spread across messages, including alternatives. The former sort by rank then date, the latter by date. The directory sorts by most recent modification. Pages contain ten threads and views eight messages. Each matching message is a passage with its first matching word highlighted. Queries are limited to 256 bytes. Search includes names and text of documents admitted to the copy. The generic “Referenced attachments only” notice describes a view without direct binary access. Source links can be copied without opening them automatically. The most recent topic goes first during the session.

Revision and engine benchmarks are local experiments. `chrono` uses a temporary copy. The `comparaison` example defaults to synthetic data. The additional `lot` argument reads a JSON pair of documents and expected ID sets from standard input without echoing them. Keep real data and selection evidence outside the repository.

## Adding documents to a copy

```sh
"$outil" "$SUIVANTE" documenter "$BASE" "$SHA_BASE" "$DOCUMENTS" "$SHA_DOCUMENTS"
```

A batch is a JSON array of 1–2,000 additions up to 32 MiB. Each targets one eligible user message through the internal UUIDs `fil` and `noeud`. The `parent` field is the SHA-256 hash of the exact UTF-8 bytes of the `donnees` column before addition. The `documents` array contains 1–256 entries in strict order of the attachment positions starting at zero. Each entry supplies `position`, `nom`, `copie`, `mode` and `texte`. Only one document admission per message is allowed. To repeat extraction, start from the generation without documents with a full batch and a fresh destination.

Mode `reference` requires a null copy and empty text. Mode `copie` requires the lowercase hexadecimal SHA-256 of the file and empty text. Modes `texte`, `pdf`, `ocr` and `mixte` require a hash and nonempty text up to 1 MiB. A serialised node is limited to 4 MiB. The local preparer checks external references, bytes, visibility, rights and correspondence with the source message. Keep files in a separate private location. Matching names and sizes alone cannot authenticate an attachment.

The database separates original parts from derived text. Excerpts, indexing and reading use the same newline assembly. Private-use Unicode markers become search separators, including when rebuilding earlier indexes on a copy. Source text stays intact. The revision benchmark rejects messages with documents. Fictional tests cover lineage conflicts, attachment to an alternative, UTF-16 positions, replay and rejection without publication.

## Viewing attachments

A closed snapshot contains a database, a matching `.annexes` manifest and an adjacent `objets` directory. The private launcher supplies both expected hashes. Trust relies on the preparer, launcher and a private directory with no concurrent writer. Neither an isolated hash nor a label proves file origin. Older databases remain readable with one hash and no attachment access.

The version 1 JSON manifest links `base` (database SHA-256) with `acces` (up to 10,000 entries, with a 4 MiB manifest limit). Each entry specifies internal `fil` and `noeud`, zero-based `position`, `genre`, `copie` and `pages`. Use `echanges ouvrir FIL NOEUD POSITION PAGE`. Page zero means the first page or an unpaginated document. Each object is named only by its lowercase SHA-256. No path is accepted from the window. Each opening rereads and verifies the requested bytes up to 16 MiB per object.

- `jpeg`, `png`, `webp` and `texte` use the copy admitted at the document position. UTF-8 text is shown literally.
- For `pdf`, verify the original and the PNG of the requested page. The preparer produces 1–500 static pages in order. The reader receives no PDF actions or interactive links.
- For `audio`, the preparer checks the source file ID, size, hash, duration, message and transcript. Only multimodal user messages with one sound and one nonempty transcript qualify. The database omits audio bytes. The sealed manifest preserves the prepared association, which the reader cannot reconstruct alone. The sole format is mono 16-bit PCM WAV at 24 kHz with a 44-byte header. Audio never autoplays. Closing stops playback.

Only one panel stays open. Closing it revokes the temporary URL. Search works independently of attachments. Unapproved documents and sounds remain outside this mechanism.

## Verifying a standalone conversation backup

```sh
"$outil" "$BIBLIOTHEQUE" "$SHA_PROVENANCE" verifier
```

Supply the absolute path to the restored private `Bibliotheque` folder and the expected SHA-256 of `provenance.json` from the separately stored preparation record. The verifier only opens closed copies, follows no links and opens no window. Keep parent directories private with no other writers during the operation.

The version 1 manifest links `courant` and `archives` to hashes for `.sqlite` and `.annexes` files, each thread’s links and the hash of `origines.json`. Checks cover both databases, foreign keys, distinct local IDs, source links, declared attachment positions and their approved access records. The verifier rereads objects and pages. The `objets` directory must match the expected inventory except for an ordinary `.DS_Store` file. JSON counters distinguish references, access entries, pages per occurrence and distinct objects.

Restore into a new directory on a private encrypted volume. First verify the archive and launcher against trusted hashes. On Apple silicon Macs the recovery launcher checks files, app package and library. Each launch extracts the package into a private temporary directory. Data stays in the restored folder. If anything differs, keep diagnostics and return to the previous copy. Leave the live database unchanged.

Success establishes consistency with supplied references. Separately check account completeness, remote rights, source authenticity and the existence of an independent backup. CAP does not encrypt local data.

## Record catalogue

The catalogue is separate from the operational folder. In the main window, Contents combines missions with records from the private `Cap-Demo-Bibliotheque` library under local user data. The `--lecture` backup reader ignores it. For a test without a controller, run the binary with only `--bibliotheque /absolute/path/to/Fiches`. This window saves and restores nothing and sends no commands. If opening fails, check the database and its markers.

## Navigation

Read Contents from top to bottom, then left to right. Narrow windows use one column. The latest record appears once, first and in italics. In the isolated trial this marker disappears when you close the window. **Library** shows the local check time and coverage limits.

A private launcher may provide reading labels. The fourth argument to `essai.py` is then the SHA-256 of the private `libelles.json` next to the records directory. Each JSON array entry contains the identifier, original title and label. Only `--bibliotheque` uses these mappings. They stay outside the package and reach the window through the process environment. If the source title changes, the new title is displayed. The list searches both names. Opening always checks the source title.

Open CAP and then Contents. Titles filter as you type. Full-text search requires all words, treats operators as ordinary words and equates œ with oe and æ with ae. Recent local admissions are checked at launch, on returning to the foreground and on **Refresh**. An open record may remain visible until the next check. Offline changes are unknown until delivered.

The initial list contains at most 1,000 records. Full-text search adds up to 20 results to local list matches and can find records outside the initial list. The query limit is 96 UTF-8 bytes. **Coverage unverified** indicates that the reader lacks an independent inventory of remote workspaces.

## Administering copies

Build the receiving program separately. Use a fresh folder under a private, local, trusted, unsynced parent.

```sh
cargo build --release --offline --locked -p cap-bibliotheque --no-default-features --features sqlite-integree --bin cap-catalogue
outil=target/release/cap-catalogue
"$outil" "$DOSSIER" init
"$outil" "$DOSSIER" admettre "$LOT"
"$outil" "$DOSSIER" verifier "$INVENTAIRE"
"$outil" "$DOSSIER" liste
"$outil" "$DOSSIER" chercher 'océan courant'
"$outil" "$DOSSIER" fiche "$UUID"
```

The producer declares a UUID v4, retains its source link and checks transmission rights. The operator checks origin and restrictions before explicitly admitting a copy. The reader accesses no account. Discovery by `ignore` or a signal from `notify` grants no permission. No permanent watcher runs with the window. Both a UTF-8 JSON batch and a separate inventory are limited to 1,000,000 bytes each. The following example illustrates initial admission.

```json
{"format":1,"fiches":[{"id":"11111111-2222-4333-8444-555555555555","revision":1,"titre":"Phare","texte":"Courant marin"}],"retraits":[]}
```

```json
{"format":1,"attendus":[{"id":"11111111-2222-4333-8444-555555555555","revision":1}]}
```

For the next revision, keep the same UUID, increment the revision by one and include a `parent` field containing the verified common-version hash obtained with `fiche`. Never substitute the current local hash for an unknown parent. Keep divergent proposals in their original repositories. A matching number with different content or a conflicting parent leaves the admitted version intact. Titles require 1–240 bytes without control characters. Text is limited to 65,536 bytes. A structurally invalid batch is rejected in full, including withdrawals. Send urgent withdrawals separately with an empty `fiches` array and the relevant UUIDs under `retraits`. Withdrawals persist across newer revisions. There is no automatic readmission.

A transaction records eligible changes, withdrawals, the FTS5 index and a receipt with batch hash, generation and counts. Keep the JSON report. Exit code 2 indicates conflicts, exclusions, old versions or inventory differences. Other eligible changes may already have taken effect. Code 1 requires checking the state. Inventory checks compare all UUIDs and revisions in local scope. They do not prove origin, producer completeness or text identity.

## Interruption and recovery

The sibling directory ending in `.reperes` accompanies the active database and remains independent of copies. Each generation links the previous marker to the hash of the batch bytes. If publication stops between marker creation and the transaction, compare sources and reapply only a byte-identical batch. Replaying a validated batch leaves the generation unchanged. If a check fails, keep files and verify restrictions with the producer. Never erase markers or recreate them from the database. After an interrupted first empty initialisation, preserve the diagnostic and restart in a fresh directory.

After device loss, restoring both a database and an old marker directory cannot detect rollback. Require independent withdrawal checks before opening. This procedure assumes a trusted local account and private paths. That account can read local data. Removing results does not guarantee deletion of physical copies. Demo recovery kits exclude the library.

## Comparative verification

Build with `cargo build --release --offline --locked -p cap-bibliotheque --example comparaison`. Run `target/release/examples/comparaison sqlite` and the same command with `tantivy` in separate processes. Alternate the first engine for each pair. On macOS, prefix each command with `/usr/bin/time -l` to measure peak resident memory. This in-memory benchmark differs from the full disk path. The reader package does not link Tantivy.
