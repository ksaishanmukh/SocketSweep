# Code tour

A reading guide to the code. [architecture.md](architecture.md) is the design
spec (why); this page is the map (where). Paths are relative to the repo root
unless a link says otherwise.

## 1. Map

| Path                                              | What it does                                                                            | Start here                                                                                                                                                                                                                                                     |
| ------------------------------------------------- | --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`crates/wire`](../crates/wire)                   | Host-to-phone protocol: message types, framing, handshake, token.                       | [`messages/`](../crates/wire/src/messages) (`client.rs`, `server.rs`, `options.rs`), [`framing.rs`](../crates/wire/src/framing.rs), [`handshake.rs`](../crates/wire/src/handshake.rs)                                                                          |
| [`crates/gui-contract`](../crates/gui-contract)   | The GUI-to-host types: nodes, rows, requests, event payloads.                           | [`nodes.rs`](../crates/gui-contract/src/nodes.rs), [`queries.rs`](../crates/gui-contract/src/queries.rs), [`event_payloads.rs`](../crates/gui-contract/src/event_payloads.rs)                                                                                  |
| [`crates/transport`](../crates/transport)         | The `Transport` trait (a byte tunnel to the daemon) plus an in-memory fake.             | [`lib.rs`](../crates/transport/src/lib.rs), [`fake/`](../crates/transport/src/fake)                                                                                                                                                                            |
| [`crates/transport-adb`](../crates/transport-adb) | The real transport: talks to the adb server (smart sockets, shell, sync).               | [`transport.rs`](../crates/transport-adb/src/transport.rs), [`wire/`](../crates/transport-adb/src/wire), [`devices.rs`](../crates/transport-adb/src/devices.rs)                                                                                                |
| [`crates/engine`](../crates/engine)               | The scan brain on the phone: scheduler, aggregation, worker pool, `Fs`.                 | [`pool/`](../crates/engine/src/pool), [`sched/`](../crates/engine/src/sched), [`aggregate/`](../crates/engine/src/aggregate), [`fs.rs`](../crates/engine/src/fs.rs), [`sink.rs`](../crates/engine/src/sink.rs)                                                 |
| [`crates/daemon`](../crates/daemon)               | The phone binary: listener, session, outbox, delete/metadata actions.                   | [`listener.rs`](../crates/daemon/src/listener.rs), [`session/`](../crates/daemon/src/session), [`outbox/`](../crates/daemon/src/outbox), [`actions/`](../crates/daemon/src/actions)                                                                            |
| [`crates/host-core`](../crates/host-core)         | Everything the desktop does, with no Tauri: tree index, client, actions.                | [`app/`](../crates/host-core/src/app), [`apps/`](../crates/host-core/src/apps), [`client/`](../crates/host-core/src/client), [`tree/`](../crates/host-core/src/tree), [`focus/`](../crates/host-core/src/focus), [`volumes/`](../crates/host-core/src/volumes) |
| [`crates/sim`](../crates/sim)                     | Dev only: simulated filesystem, G1–G3 checker, `FakeDaemon`.                            | [`simfs/`](../crates/sim/src/simfs), [`fake_daemon.rs`](../crates/sim/src/fake_daemon.rs), [`checker/`](../crates/sim/src/checker), [`tests/properties.rs`](../crates/sim/tests/properties.rs)                                                                 |
| [`crates/bench`](../crates/bench)                 | Scan timing, fixture and end-to-end runner against a real device.                       | [`main.rs`](../crates/bench/src/main.rs) (usage), [`time/`](../crates/bench/src/time), [`e2e/`](../crates/bench/src/e2e), [`fixture/`](../crates/bench/src/fixture)                                                                                            |
| [`src-tauri`](../src-tauri)                       | Thin Tauri shell: each GUI command declared once, event forwarding, TS bindings export. | [`src/commands.rs`](../src-tauri/src/commands.rs), [`src/lib.rs`](../src-tauri/src/lib.rs) (`specta_builder`, `forward`), [`tauri.conf.json`](../src-tauri/tauri.conf.json)                                                                                    |
| [`src/`](../src)                                  | The React GUI.                                                                          | [`api/index.ts`](../src/api/index.ts), [`hooks/`](../src/hooks), [`components/`](../src/components), [`lib/`](../src/lib)                                                                                                                                      |
| [`scripts/`](../scripts)                          | Node helpers: fetch adb, cross-compile the daemon.                                      | [`setup-bins.mjs`](../scripts/setup-bins.mjs), [`build-daemon.mjs`](../scripts/build-daemon.mjs)                                                                                                                                                               |
| [`.github/workflows/`](../.github/workflows)      | CI by tag: checks, builds, releases, emulator end-to-end.                               | [`build.yml`](../.github/workflows/build.yml), [`e2e.yml`](../.github/workflows/e2e.yml)                                                                                                                                                                       |

Dependencies point one way: `wire` and `gui-contract` are the base. The phone
side (`engine`, `daemon`) and the desktop side (`host-core`) never see each
other; they meet only through `wire`. `src/bindings.ts` is generated by tauri-specta; do not
edit it.

## 2. Reading order

1. **Contracts first.** Everything else is an implementation of these.
   - [`wire/messages`](../crates/wire/src/messages): the whole phone protocol
     in a few small files. Read `ClientMsg`, `ServerMsg` and `ScanEvent`.
   - [`src-tauri/src/commands.rs`](../src-tauri/src/commands.rs): every GUI
     command, declared once with its doc comment. Then
     [`gui-contract`](../crates/gui-contract/src) (`nodes.rs`, `queries.rs`,
     `event_payloads.rs`) for the types they carry.
   - [`transport/lib.rs`](../crates/transport/src/lib.rs): the byte tunnel
     both sides use; `transport-adb` can wait.
2. **Phone side.** Start with the pure parts.
   - [`engine/fs/`](../crates/engine/src/fs) (`Fs`), then
     [`engine/sched/`](../crates/engine/src/sched): a pure state machine.
     Read `mod.rs`, `task.rs`, `focus.rs` (the rule), `pick.rs`, `table.rs`.
   - [`engine/aggregate/`](../crates/engine/src/aggregate) and
     [`pool/`](../crates/engine/src/pool): what workers emit and how
     threads drive the scheduler.
   - [`daemon/session/`](../crates/daemon/src/session) and
     [`daemon/outbox/`](../crates/daemon/src/outbox): wire in, events out.
3. **Host side.**
   - [`host-core/client/`](../crates/host-core/src/client): the connection and
     reader thread.
   - [`host-core/tree/`](../crates/host-core/src/tree): the in-memory index
     built from events (`ingest/`, `sizes.rs`, `category.rs`), and the
     queries over it (`queries.rs`, `rows.rs`, `order.rs` for sort and
     filter, `search.rs`, `apps.rs` for app folders and leftovers), and the
     pending-delete queue with its projected sizes (`staged.rs`).
   - [`host-core/app/`](../crates/host-core/src/app): connect, scan, commands,
     `overview.rs`, batch `delete.rs` and `copy.rs`, `staged.rs` (the
     staging commands and the delete that runs the queue), and `apps.rs`, the thread
     that runs the app helper; plus [`focus/`](../crates/host-core/src/focus),
     `copy/`, [`apps/`](../crates/host-core/src/apps) (the helper's
     commands, time limit and the app catalog) and
     [`volumes/`](../crates/host-core/src/volumes) (which storage the phone
     offers, asked of its shell before any daemon runs).
   - [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs): short; just wiring.
4. **GUI.** [`src/api`](../src/api) (the only import of bindings), then
   [`src/hooks`](../src/hooks): `useScanSession` composes the rest —
   `useSessionLifecycle` and `useScanProgress` (connect, scan, events),
   `useNavigation` (open folder, map, back/forward history),
   `useViewOptions` and `useViewControls` (sort, filters, search box; the
   host sorts and filters), `useOverview`, `useSearch` (search everywhere),
   `useSelection`, `useListKeys` (the list's roving focus and keys, over the
   pure `lib/listKeys.ts`), `useStaged` (the pending-delete queue), `useDelete` (runs
   it) and `useCopy` (batch actions), and
   `useAppsUpdated` (app names and icons arriving). Pure rules live in
   [`src/lib`](../src/lib): `viewOptions.ts`, `history.ts`, `mapGrip.ts`
   (the map's drag and collapse rule), `mapTiles.ts`, `selection.ts`,
   `staged.ts`, `iconStore.ts`. Then [`src/components`](../src/components): `shell/`
   (header, totals line), `overview/` (the Overview tab's cards),
   `explorer/` (map, list, toolbar, filters), `selection/` (action bar,
   pending-delete bar, delete dialog), `common/` and `screens/`. The theme is a set of CSS
   custom properties in [`App.css`](../src/App.css) that follow the OS's
   light or dark setting.
5. **Tests, sim and bench last.** They make sense once you know what they
   check: [`crates/sim/tests`](../crates/sim/tests),
   [`crates/daemon/tests/session.rs`](../crates/daemon/tests/session.rs),
   [`crates/bench`](../crates/bench).

## 3. Walkthrough: clicking a folder

What happens when you click a folder while a scan is still running, from the
click to the screen updating. Focus is the "scan what I am looking at first"
signal.

**On the desktop**

1. **GUI.** The navigation hooks ([`useNavigation.ts`](../src/hooks/useNavigation.ts))
   load the new view, then call `useFocus` in
   [`useFocusAndTreemap.ts`](../src/hooks/useFocusAndTreemap.ts), which calls
   `commands.focus({ node, limit, by, sort, filter })`.
2. **API.** `commands` is re-exported from the generated bindings by
   [`src/api/index.ts`](../src/api/index.ts); it invokes the Tauri command
   `focus`. Events are wrapped there too, so a handler gets the payload alone.
3. **Shell.** The `focus` command in
   [`src-tauri/src/commands.rs`](../src-tauri/src/commands.rs) runs
   `App::focus` on the blocking pool.
4. **Host.** `App::focus` in
   [`host-core/src/app/queries.rs`](../crates/host-core/src/app/queries.rs) resolves the `NodeRef` with `tree.focus_dir`
   ([`tree/identity.rs`](../crates/host-core/src/tree/identity.rs)) to a daemon
   `DirId`, records how the view is asked for (row cap, metric, sort,
   filter) in `scan.meta`, then calls `scan.focus.request(FocusTarget)`. The root maps to `FocusTarget::Clear`.
5. **Debounce.** [`focus/`](../crates/host-core/src/focus): the pure
   debouncer's `request` sends the first change at once and holds later ones
   for a window; a driver thread (`drive`) flushes the held one. It hands
   `(FocusTarget, seq)` to the sender.
6. **Client.** `focus` in
   [`client/requests.rs`](../crates/host-core/src/client/requests.rs) writes
   `ClientMsg::Focus { scan, dir, seq }` (or `ClearFocus`), defined in
   [`wire/messages/client.rs`](../crates/wire/src/messages/client.rs). Bytes
   go through the `Transport` tunnel (adb in real use).

**On the phone**

7. **Session.** [`daemon/session/dispatch.rs`](../crates/daemon/src/session/dispatch.rs)
   (`Shared::dispatch`) matches `ClientMsg::Focus`, finds the running scan by
   id and calls `focus(seq, dir)` on it.
8. **Engine entry.** [`engine/pool/`](../crates/engine/src/pool)
   (`Scan::focus` in `control.rs`) takes the scheduler lock and calls `set_focus` in
   [`sched/focus.rs`](../crates/engine/src/sched/focus.rs). A `seq` lower than
   one already seen is ignored.
9. **The rule.** Waiting work is either focused (the folder's subtree, plus
   its parent's deferred stats) or background. Free workers take focused
   work, except a floor of `max(1, W/4)` kept on the background; see
   `choose_lane` and `bg_floor` in
   [`sched/focus.rs`](../crates/engine/src/sched/focus.rs).
10. **Pick.** An idle worker (`Scan::worker` in `pool/mod.rs`) asks the scheduler
    to `pick` ([`sched/pick.rs`](../crates/engine/src/sched/pick.rs)), which
    chooses a side and then a task on it (`find_focused`,
    `find_background`, `start_task`).
11. **Read.** The worker runs the task against the `Fs` trait
    ([`engine/fs/`](../crates/engine/src/fs)): the real implementation is
    [`daemon/fs_rustix.rs`](../crates/daemon/src/fs_rustix.rs), tests use
    `SimFs`. It lists the folder and stats the entries (`stat_all`).
12. **Events.** The results go through [`engine/aggregate/`](../crates/engine/src/aggregate)
    (`listing.rs`, `stats.rs`, `complete.rs`), which emit `ScanEvent::Listing`,
    `Stats`, `SubtreeDone`, and `FocusState { seq, dir, settled }` once the
    focused folder is settled. They go into an `EventSink`
    ([`engine/sink.rs`](../crates/engine/src/sink.rs)).
13. **Outbox.** The daemon's `ScanSink`
    ([`daemon/outbox/mod.rs`](../crates/daemon/src/outbox/mod.rs)) queues them;
    [`outbox/writer.rs`](../crates/daemon/src/outbox/writer.rs) batches and
    writes them to the socket. `congested()` makes workers back off when the
    link is slow.

**Back on the desktop**

14. **Reader.** `reader_loop` in
    [`client/threads.rs`](../crates/host-core/src/client/threads.rs) decodes
    frames and routes the scan's `ServerMsg::Scan(events)` to the scan's channel.
15. **Ingest.** `ingest_loop` in
    [`app/scan/ingest.rs`](../crates/host-core/src/app/scan/ingest.rs) receives
    them and calls `apply`, which feeds each event to the tree's `ingest`
    ([`tree/ingest/mod.rs`](../crates/host-core/src/tree/ingest/mod.rs); see
    `listing.rs` and `completion.rs` beside it). Sizes roll up the ancestors in
    [`tree/sizes.rs`](../crates/host-core/src/tree/sizes.rs).
16. **Progress event.** On a timer (`progress_interval`) `ingest_loop` builds
    a `ScanProgress` and emits `HostEvent::ScanProgress`; `forward` in
    `src-tauri/src/lib.rs` sends it to the window as the `scan-progress` event.
17. **GUI update.** [`useHostEvents.ts`](../src/hooks/useHostEvents.ts)
    subscribes to the event; [`useScanProgress.ts`](../src/hooks/useScanProgress.ts)
    handles it and takes the live view; [`useLiveRefresh.ts`](../src/hooks/useLiveRefresh.ts)
    re-reads the map or the overview, whichever tab is showing, and React
    re-renders the list and map.

The same shape (hook, `commands.x`, `App::x`, a client call, a wire
message, a daemon handler) holds for delete and for starting a scan.

## 4. Where to change things

- **Add a GUI command.** Declare it once in
  [`src-tauri/src/commands.rs`](../src-tauri/src/commands.rs) as a
  `#[tauri::command] #[specta::specta]` function that forwards to an `App`
  method (its doc comment becomes the TypeScript doc) and list it in
  `collect_commands!` in [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs). Put
  any new types in [`gui-contract`](../crates/gui-contract/src); a command that
  needs more than a few arguments takes one request struct (`ViewRequest`).
  Implement the `App` method in
  [`host-core/app/commands.rs`](../crates/host-core/src/app/commands.rs) or
  `queries.rs`. Regenerate bindings (below), then use it from
  [`src/api`](../src/api) and a hook.
- **Add a GUI event.** Add the payload type in
  [`gui-contract/event_payloads.rs`](../crates/gui-contract/src/event_payloads.rs)
  with the `tauri_specta::Event` derive (the kebab-case type name is the event
  name), list it in `collect_events!`, add a `HostEvent` variant in host-core
  and its arm in `forward` in `src-tauri/src/lib.rs`, and wrap it in
  [`src/api/index.ts`](../src/api/index.ts).
- **Regenerate TS bindings.**
  `UPDATE_BINDINGS=1 cargo test -p socketsweep --test bindings` rewrites
  `src/bindings.ts`; the same test fails without the variable if the file is
  stale, which is what CI runs.
- **Add a protocol message.** Add the variant in
  [`wire/messages`](../crates/wire/src/messages); add it to the samples in
  [`wire/src/tests/support.rs`](../crates/wire/src/tests/support.rs) so the
  round-trip tests cover it; handle it in
  [`daemon/session/dispatch.rs`](../crates/daemon/src/session/dispatch.rs);
  send it from [`host-core/client/requests.rs`](../crates/host-core/src/client/requests.rs).
  Bump the protocol version whenever the wire format changes, and handle it in
  [`sim/fake_daemon.rs`](../crates/sim/src/fake_daemon.rs).
- **Change scheduling behaviour.** The constants (skeleton limits, depth
  limit, big-job size) are in [`engine/sched/mod.rs`](../crates/engine/src/sched/mod.rs);
  the focus rule and its floor in
  [`focus.rs`](../crates/engine/src/sched/focus.rs), the choice of task in
  [`pick.rs`](../crates/engine/src/sched/pick.rs), with unit tests in
  `tests.rs`. The host sends only `ScanOpts { workers }`
  ([`wire/messages/options.rs`](../crates/wire/src/messages/options.rs)).
  Check with the sim tests, then time it on a phone with `socketsweep-bench time`.
- **Change what a folder listing contains.**
  [`engine/aggregate/`](../crates/engine/src/aggregate), then `tree/ingest` on
  the host.
- **Change staged delete.** The queue and the projected sizes are in
  [`host-core/tree/staged.rs`](../crates/host-core/src/tree/staged.rs) (rows,
  views and treemap tiles read them through `Tree::project`); the commands and
  `staged-changed` in
  [`host-core/app/staged.rs`](../crates/host-core/src/app/staged.rs); on the GUI
  side [`useStaged`](../src/hooks/useStaged.ts) and
  [`PendingBar`](../src/components/selection/PendingBar.tsx).
- **Change delete safety.** [`daemon/actions/`](../crates/daemon/src/actions)
  (the `guard/` folder) and its tests. The daemon validates; the host is not
  trusted.
- **Change which storage can be scanned.**
  [`host-core/volumes/`](../crates/host-core/src/volumes) (`parse.rs` reads
  `sm list-volumes` and `df`; its tests hold the sample output), the roots
  `check_root` admits in [`host-core/daemon/command.rs`](../crates/host-core/src/daemon/command.rs),
  and on the GUI side [`VolumePicker`](../src/components/screens/setup/VolumePicker.tsx),
  the header's `VolumeSwitch` and [`lib/volumes.ts`](../src/lib/volumes.ts)
  (the per-phone choice kept in local storage).
- **Change how the phone is reached.** [`transport-adb`](../crates/transport-adb)
  (device discovery, tunnel) and [`host-core/daemon/`](../crates/host-core/src/daemon)
  (push and start the daemon).
- **Change connecting over Wi-Fi.** The server requests (`host:pair`,
  `host:connect`, `host:mdns:services`) and the wording of adb's replies are in
  [`transport-adb/wireless.rs`](../crates/transport-adb/src/wireless.rs); the
  input checks shared by both sides in
  [`transport/wireless.rs`](../crates/transport/src/wireless.rs); the three
  commands in [`host-core/app/wireless.rs`](../crates/host-core/src/app/wireless.rs);
  and the GUI in [`screens/setup/`](../src/components/screens/setup)
  (`WifiPanel`, `PairStep`, `ConnectStep`) with `useWireless`. `FakeTransport`
  scripts pairing, phones and discovery for tests.
- **Change app names, icons and storage figures.**
  [`host-core/apps/`](../crates/host-core/src/apps)
  (pushing and running the helper, `AppCatalog`, `AppStorage` for each app's
  internal storage), `Tree::app_breakdown` in
  [`tree/breakdowns.rs`](../crates/host-core/src/tree/breakdowns.rs) (folders plus
  internal, minus what the phone counts twice), the GUI card
  [`AppsCard.tsx`](../src/components/overview/AppsCard.tsx), the per-scan thread in
  [`host-core/app/apps.rs`](../crates/host-core/src/app/apps.rs), and the
  helper itself in [`android-helper/`](../android-helper), whose output
  format `wire::apps` parses.
- **Change logging or the diagnostics report.** Code logs with `tracing`
  macros only; the subscriber is
  [`src-tauri/src/logging.rs`](../src-tauri/src/logging.rs) (daily file in
  the app log folder, three kept, plus stderr; `RUST_LOG` overrides the info
  default). The GUI's console lines reach the same file through the `log_ui`
  command, masked at info and in full at debug. The report is built by
  [`host-core/diagnostics/`](../crates/host-core/src/diagnostics) (pure
  `render` and `scrub`, with tests) and `App::diagnostics`, shown by
  [`DiagnosticsBar`](../src/components/DiagnosticsBar.tsx). Paths from the
  phone stay at debug level; never log the token.
- **Change a screen.** The Overview tab is
  [`src/components/overview`](../src/components/overview), the Explorer tab
  [`src/components/explorer`](../src/components/explorer), the header
  [`shell/`](../src/components/shell); setup and failure are in
  [`screens/`](../src/components/screens). State lives in
  [`src/hooks`](../src/hooks), pure helpers in [`src/lib`](../src/lib).
  Colours come from the custom properties in [`App.css`](../src/App.css):
  use `bg-panel`, `text-muted`, `border-line` and the `--cat-*` category
  colours rather than fixed colours, so both themes keep working.

## 5. How to run things

First time:

```bash
npm install            # or npm ci
npm run setup          # fetch pinned adb into src-tauri/bin/
npm run build:daemon   # cross-compile the phone daemon (needs ANDROID_NDK_HOME)
```

Run and build:

```bash
npm run tauri dev      # desktop app with Vite hot reload; phone plugged in
npm run dev            # GUI only, in a browser (no host behind it)
npm run build          # type-check and bundle the GUI
```

Checks:

```bash
npm run lint && npm run typecheck && npm run format:check
npm test               # vitest
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p socketsweep-sim      # one crate, e.g. the pool property tests
```

Shape limits instead of line counts: ESLint caps nesting depth and parameters
and, with the local rule in [`eslint-rules/`](../eslint-rules), exported
bindings per module (10); clippy caps arguments (5) and nesting (4); and
[`check-exports.mjs`](../scripts/check-exports.mjs), part of `npm run lint`,
caps public items per Rust file (10; its allowlist names the type catalogues
that are exempt). A file over a limit is split by idea.

Against a real phone or emulator (build the daemon first; the options are
listed at the top of [`main.rs`](../crates/bench/src/main.rs)):

```bash
cargo run --release -p socketsweep-bench -- time --serial <serial> --runs 3     # time full scans (add --open <path> --at <ms> for a click)
cargo run --release -p socketsweep-bench -- fixture --seed 1                  # push the seeded test tree
cargo run --release -p socketsweep-bench -- e2e --seed 1                      # connect, scan, focus, delete, copy
```

Add `--serial` when more than one device is attached. The emulator
version of the last two is [`e2e.yml`](../.github/workflows/e2e.yml).
