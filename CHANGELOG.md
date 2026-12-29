# Changelog

## Unreleased

See the [feature mapping](docs/FEATURES.md) for planned work.

## v1.8.4 · 2026-12-29

1. Fix disabling GNOME system proxy when no `system-proxy-backup.json` exists or the prior backup already pointed to the local proxy port: `SystemProxy::disable()` restores owned backups first and explicitly sets `org.gnome.system.proxy mode` to `none` whenever GNOME still points at the client's own proxy, while preserving pre-existing external proxies and syncing live toggle state in Settings
2. Default subscription imports/refreshes, application update checks/downloads, and source-build core downloads to direct (`no_proxy`) first, falling back automatically to the running local Mihomo mixed proxy and distinct environment proxies only when direct access fails (preserving explicit per-profile proxy overrides)

## v1.8.3 · 2026-12-16

1. Update pinned Mihomo core to `v1.19.35` with verified `x86_64` and `aarch64` archive and binary SHA-256 checksums

## v1.8.2 · 2026-12-07

1. Enable Mihomo `unified-delay: true` in client runtime defaults (matching `Settings → Core → Basic network` and desktop Clash Verge delay measurements) and add a one-time v1→v2 workspace migration that enables `unified-delay` for existing workspaces without resetting user-customized DNS, mode, ports, TUN, or explicit `unified-delay: false` opt-outs

## v1.8.1 · 2026-12-02

1. Prevent duplicate `mihomo` launches and port-fallback collisions during in-app update restarts or concurrent launches: wait for the restarted systemd user service to become ready before `exec`ing the updated TUI, wait for an active/activating background service before spawning a foreground core, and serialize core startup with a dedicated `core.lock`

## v1.8.0 · 2026-12-01

1. Beautify dark and light themes across all 8 pages with semantic palette colors, aligned quick controls, bold 1-line table headers, latency/log/rule/unlock color hierarchy, keycap toolbar styling, right-sized modals, cleaner sidebar header, and fixed `60×18` narrow Home layout
2. Make the TUI noticeably smoother with input event coalescing, idle/animating adaptive polling, non-blocking background worker tasks (`ImportProfile`, user commands, snapshots, status checks), O(1)-viewport multiline YAML rendering, and stale-snapshot race protection
3. Add structured animated waiting/switching feedback for mihomo operations across the header pill, waiting banner, group summary, sidebar, status bar, inline target rows, and profile import modal, with full `zh-CN` / `zh-TW` / `en` localization
4. Add `Check for updates` (`检查更新`) under `Settings → About` with live progress, one-key update/restart, and fix completeness gaps (`enhance` global toggle wiring, live `Profiles → Enhancements` and `Logs` toolbars, narrow `Rules` checkbox column, modal form error routing, human-readable profile timestamps, and keyboard edge cases)

## v1.7.2 · 2026-12-01

1. Update pinned Mihomo to `v1.19.34` with verified x86_64/aarch64 archives and binaries
2. Support hidden nested `url-test` auto-select proxy groups: keep `hidden: true` groups out of the tab bar, preserve subscription group member order, resolve the active chain (`group → leaf`) and effective leaf latency, and show per-candidate latencies in the Proxies detail bar
3. Trigger nested `URLTest` / `Fallback` / `LoadBalance` / `Smart` delay checks before parent group delay tests (both manual `r` and scheduled auto-delay) while tolerating partial sub-group timeouts, and allow unfixing a highlighted nested auto-select group with `c`

## v1.7.1 · 2026-10-29

1. Enable boot autostart by default with a workspace systemd user service and user lingering, preserving explicit opt-outs
2. Synchronize service status and repair autostart when reopening the TUI or keeping the core in the background
3. Show an actionable permission error when user lingering cannot be enabled

## v1.7.0 · 2026-10-18

1. Add Home update/download progress, verified release installation, retry, and restart controls
2. Update pinned Mihomo to `v1.19.32` with verified x86_64/aarch64 assets
3. Key provider caches by source to prevent incorrect routing after subscription switches
4. Default subscription activation to `rule` mode and show the rule-selected proxy group

## v1.6.0 · 2026-09-17

1. Bundle `geoip.metadb` and the MetaCubeXD Web UI with the release and seed them into the workspace before the first configuration parse, so a blocked GitHub no longer stalls the first launch or the first profile import
2. Default GeoData updates and Web UI downloads to the project mirror `clash-verge-tui.wty-yy.top`; the `GeoData source` setting can keep mihomo's MetaCubeX defaults or a custom `geox-url`, and subscriptions can no longer override the client's choice
3. Extend the mirror Worker with whitelisted `/geodata`, `/ui`, `/core`, and `/latest-version` routes, install the core from the mirror with a GitHub fallback, and check updates without api.github.com
4. Keep `mihomo -t` offline, retry configuration reloads across the controller restart window, and show a core-initializing status before the first successful connection

## v1.5.0 · 2026-09-16

1. Download `--source proxy` installs through the project Cloudflare Worker mirror `https://clash-verge-tui.wty-yy.top`; `--github-proxy` still switches to other prefixes
2. Write the release tag into the published `install.sh` at publish time and check the pinned version in CI, so `--source proxy` installs the current release instead of v1.4.8
3. Add the `deploy/gh-mirror/` Worker with `MIRROR_DOMAIN` and `ORIGIN` variables, release-asset whitelisting, edge caching, and `node --test` coverage

## v1.4.11 · 2026-09-16

1. Keep the interface usable at any zoom level: below `76 × 24` the sidebar collapses into the bottom hint, Home metrics condense to one line, and lists drop secondary columns so the main content fills the window down to tiny sizes
2. Clamp dialogs, fields, and buttons to the visible buffer, fixing the crash when a zoomed terminal opened a form
3. Pin Rust 1.88.0 through `rust-toolchain.toml` and the CI workflows so local, CI, and release builds use the same compiler

## v1.4.10 · 2026-09-15

1. Offer a quit choice when the foreground TUI owns the core: keep it running through the workspace systemd user service, stop it, or cancel; sessions attached to a running service print the service name with status and stop commands on exit
2. Pin the lowest-metric egress interface in the runtime configuration when TUN is enabled on a host with several default routes, so multi-homed machines no longer bind the core to an uplink without internet; explicit outbound interfaces take precedence

## v1.4.9 · 2026-09-14

1. Fall back to the next free local port at startup when the saved mixed or controller port is in use, and persist the resolved port
2. Print command-line errors, startup notices, and installer progress in English regardless of the system locale
3. Translate the full application error catalog for English and Traditional Chinese

## v1.4.8 · 2026-09-09

1. Keep the Home traffic axis fixed at `0–100 MiB/s` so tiny rates remain near zero

## v1.4.7 · 2026-09-09

1. Use a fixed `0–100 MiB/s` Home traffic chart scale so tiny rates remain near zero

## v1.4.6 · 2026-09-09

1. Cap short-lived traffic spikes against the median throughput

## v1.4.5 · 2026-09-09

1. Stabilize the Home traffic chart scale against isolated rate spikes
2. Keep sustained throughput changes visible while capping anomalous samples

## v1.4.4 · 2026-09-09

1. Replace unavailable Gitee release downloads with tested domestic GitHub proxy downloads
2. Add `--source proxy` and `--github-proxy` installer modes with pinned release version and checksum verification
3. Bound proxy download stalls and keep GitHub direct installation available

## v1.4.3 · 2026-09-09

1. Enable client DNS overwrite by default with fake-IP and stable resolver endpoints
2. Migrate legacy workspaces from global mode and disabled DNS to client-owned `rule` mode and DNS overrides
3. Disable default fallback GeoIP bootstrap so initial TUN startup does not download an MMDB

## v1.4.2 · 2026-09-08

1. Bundle a pinned `GeoSite.dat` snapshot in Linux release archives
2. Install GeoSite data with the application and seed it into new workspaces before Mihomo validation
3. Verify the bundled GeoSite SHA-256 and preserve existing workspace GeoData updates

## v1.4.1 · 2026-09-08

1. Build static musl release bundles for Linux x86_64/aarch64 without system glibc dependencies
2. Support older curl versions in the one-command installer
3. Reject dynamically linked release binaries and verify installation on Ubuntu 20.04

## v1.4.0 · 2026-09-08

1. Add English and Traditional Chinese interfaces with system locale detection and persistent language selection
2. Add `--language auto|en|zh-CN|zh-TW` for startup and snapshots
3. Adapt translated controls and profile import hit areas to terminal width
4. Add centered bilingual README headers, independent-project attribution, and dependency license inventory
5. Remove `CHANGELOG.zh-CN.md` and maintain the English changelog
6. Handle TUN DNS setup and cleanup through a restricted root service with per-user, per-workspace sockets
7. Add a focusable `s Save` button to profile forms while preserving text input
8. Translate nested application errors, including proxy port conflicts
9. Block automatic TUN routing when another active TUN adapter is present
10. Remove the workspace preparation message from startup
11. Add explicit TUN service install/repair and uninstall actions in Settings, with masked password entry and an active-TUN uninstall guard
12. Add `--source gitee` installation with Gitee release discovery, verified bundles, and mirror publishing instructions
13. Add language selection to Home quick controls and use `s Save` across editable forms, preserving text input and Ctrl+S compatibility
14. Add cropped English and Chinese demo GIFs and remove unused previews

## v1.3.4 · 2026-09-07

### Fix TUN shutdown

- Fix mihomo hot reload leaving the old TUN interface behind and a rollback then failing with `device or resource busy`.
- Validate and stage TUN toggles or parameter changes, then restart the managed core and verify that shutdown removes the target interface.
- Have the workspace worker explicitly tell the main process which changes require a restart while retaining hot reload for ordinary settings.
- Restore the complete previous workspace and restart its configuration when new-core startup or interface verification fails.

## v1.3.3 · 2026-09-07

### Fix TUN permission service installation

- Keep `PathChanged` absolute after systemd escaping instead of quoting it into a `bad-setting` path unit.
- Give the capability watcher the minimal read and file-owner capabilities required to verify and update a private `0700` user-owned core.
- Apply TUN capabilities directly after sudo succeeds, then enable the watcher for later core replacements.
- Capture and sanitize sudo/helper errors so the TUI distinguishes a bad password, sudo policy denial, and systemd/helper failures.

## v1.3.2 · 2026-09-07

### Fix profile link import

- Expand the `[ Import ]` mouse target across the two-line right side of the URL field, with real mouse-event coverage at 76×24 and 120×40.
- Track profile downloads independently from mihomo operations so an earlier completion cannot reject or discard an import result.
- Fill an empty name from the profile title, attachment filename, configuration name, or source domain; use a generic name for IP sources and preserve names entered by the user.
- Decode inferred names, limit their length, and remove control and bidirectional text-control characters.

## v1.3.1 · 2026-09-07

### Make profile link import prominent

- Move the profile file URL to the first focused row of create/edit forms, immediately above the full YAML editor.
- Render a prominent right-side `[ Import ]` button and show `[ Importing ]` while downloading.
- Rename the Profiles toolbar entry to `a Link import` and keep the same ordering at the 76×24 minimum size.
- Load existing complete YAML when editing remote profiles for direct before/after review.
- Retry transient connection and TLS failures in installation and packaging downloads.

## v1.3.0 · 2026-09-07

### Home mixed proxy port

- Show the current mixed proxy port in Home quick controls and open a compact editor with Enter or double-click.
- Validate `1–65535` and port availability before saving, apply through mihomo validation, and update an enabled system proxy to the new port.
- Use `7890` consistently for new workspaces, demo configuration, Settings, and CLI help while retaining ports saved by existing workspaces.
- Use plain `s` to save and apply the Home port form; retain `Ctrl+S` in free-text forms so the letter `s` remains typeable.
- Replace the generic TUN timeout with confirmation, a masked in-TUI system-password form, a per-user/workspace systemd capability watcher, managed-core restart, and automatic continuation of the TUN setting.
- Remove graphical PolicyKit prompts and pass the transient password only to `sudo -S` over standard input, using the same terminal flow on desktops and servers.
- Accept only the pinned official Mihomo hash in the privileged helper, require a regular user-owned core without group/world write access, and grant only `CAP_NET_ADMIN` / `CAP_NET_BIND_SERVICE`.

## v1.2.0 · 2026-09-07

### Profile file link import

- Add a profile file URL field and a right-side **Import** button above the YAML editor in profile create/edit forms.
- Download asynchronously by mouse click or Enter on the URL field while keeping the TUI responsive and showing progress.
- Fill the editor only after URL, size, UTF-8, and Clash YAML validation; never save or replace the active profile automatically.
- Keep errors in the current dialog and discard results after the link changes, the form closes, or a request becomes stale.
- Verify complete import with the supplied private test link: 35 nodes and 3 groups, without adding the link or source configuration to the repository.

## v1.1.0 · 2026-09-07

### Managed core and Linux distribution

- Start the live managed workspace by default, retain `--demo` for explicit UI previews, and remove external-controller attachment from the public CLI.
- Pin Mihomo v1.19.29 to match the Clash Verge Rev v2.5.2 baseline on x86_64/aarch64; discover bundled cores or download the official release when absent.
- Verify both the upstream archive and extracted binary SHA-256, repairing damaged, replaced, or independently upgraded workspace cores to the application-pinned version.
- Create the authoritative private workspace manifest on first launch and continue storing profiles, enhancements, runtime configuration, secrets, and UI preferences locally.
- Remove user-provided core paths from systemd units so the daemon and foreground TUI share the same managed core and workspace.
- Add Linux bundles, checksum files, an x86_64/aarch64 release workflow, and a `curl | sh` one-line installer.
- Replace in-app core self-upgrades with the application release policy while retaining independent GeoData and WebUI updates.

## v1.0.1 · 2026-09-07

### Fixed

- Use a keyed reverse sort for remote backup history, satisfying the newer Clippy version used by CI.

## v1.0.0 · 2026-09-07

### Linux feature release

- Connect GNOME manual/PAC proxy, guard and restoration, TUN, DNS, LAN, ports, and traffic tunnels.
- Add systemd user services, login startup, foreground attachment, and core crash recovery.
- Add encrypted local backups, 10-file retention, WebDAV upload/list/restore/delete, and corrupt-file handling.
- Add reachability/region checks, GeoData, workspace-only core upgrades, WebUI, version checks, log rotation, and diagnostics.
- Use private Unix sockets; controller address/secret changes take effect after restart without replacing the system core binary.
- Improve large-file editing, lightweight polling, automatic delay checks, and rollback; see the acceptance scope and limitations.

## v0.3.0 · 2026-09-07

### Added

- Live profile CRUD, ordering, local file/YAML import, usage details, and scheduled refresh.
- Ordered YAML / JavaScript enhancements with core validation before application and rollback on failure.
- Empty-workspace direct startup, atomic manifests, interprocess locks, isolated validation, and Linux parent-death cleanup.
- Preserve unsaved forms while previous operations are pending.

## v0.2.0 · 2026-09-07

### Added

- Attach to an existing HTTP(S) controller with `--connect`, secret-file or `MIHOMO_SECRET` authentication, and headless `--check` diagnostics.
- Start an isolated local mihomo with `--core`, default loopback ports 17897 / 19097, and child-process cleanup on exit.
- JSON subscription manifests, Clash YAML validation, original-config caching, partial-import handling, and explicit download proxies.
- Live group membership, manual selection, group delay tests, modes, connection details and closing, rule toggles, and provider updates.
- Actual rates, totals, memory, log streaming, and reconnection, with background requests independent of terminal input.
- Reread cached profiles and switch configurations in managed mode; persist live UI preferences separately from demo data.

### Improved

- Explain unsupported live operations instead of simulating success; redraw on input and data changes for larger rule lists.
- Remove authentication fields from runtime JSON; store subscription and runtime files privately and exclude test credentials from Git.
- Add regressions for authentication, errors, URL encoding, proxy downloads, reconnection, membership, and live actions; verify two supplied subscriptions in an isolated core.

### Scope

- Clash YAML is supported. Base64 / URI subscriptions, scheduled updates, enhancements, system proxy, TUN management, WebDAV, and unlock detection remain pending.
- `--core` owns a child process. Use `--connect` with an independent service when the core should remain running after UI exit.

## v0.1.5 · 2026-09-07

### Repository

- Prepare the GitHub repository: retain its MIT LICENSE and archive the previous GPL text at `docs/LICENSE-GPL-3.0`.
- Standardize commit subjects as `vVERSION: English summary` and align the branch with remote `master`.
- Add root `AGENTS.md` covering interaction requirements, project design, and collaboration conventions.

### Improved

- Remove blank rows between table entries and headers on pages 2–8; reduce excess tab, toolbar, and detail spacing.
- Compact backup history, the page palette, and settings forms while preserving large sidebar click targets.
- Align mouse hit regions and scrolling offsets with the compact layout for accurate selection and double-click activation.

## v0.1.4 · 2026-09-06

### Improved

- Enlarge sidebar items to three-row click targets with outlined, highlighted, bold selection styling.
- Use two-row items in short terminals to keep all eight destinations visible; show footer status only when it fits below navigation.

## v0.1.3 · 2026-09-06

### Fixed

- Focus the home profile-management button on the first click and activate it on a subsequent click, without a double-click time limit.
- Require selection again after returning to the left panel; preserve keyboard Enter behavior.

## v0.1.2 · 2026-09-06

### Added

- Focus and highlight either home panel with horizontal navigation; press Enter on the profile card to open profiles, including in small terminals.
- Show horizontal navigation hints for proxy groups, log levels, and settings categories; add Vim `h/l` navigation without intercepting form text input.
- Double-click rows, home controls, settings entries, and backup history to perform the same action as `Enter`; single clicks only select.
- Match clicks near the same item within 400 ms; reset detection after keyboard input, dragging, scrolling, resizing, or navigation.
- Preserve single-click buttons and backup restore confirmations.

## v0.1.1 · 2026-09-06

### Fixed

- Resample traffic history across the available width; scale chart height and align axis labels when resizing.
- Use checkboxes consistently for settings toggles, proxy selection, active profiles, and rule states.
- Show `j/k` navigation hints in the footer while Vim navigation is enabled; hide them when disabled.
- Read the package version for the small-terminal notice.

## v0.1.0 · 2026-09-06

### Added

- Eight terminal pages: home, proxies, profiles, connections, rules, logs, unlock checks, and settings.
- Dark and light themes, accent colors, compact navigation, and terminal resizing.
- Keyboard and mouse navigation, filtering, page palette, and shortcut help.
- Profile and rule CRUD, enhancement editing and reordering, connection details and close confirmations.
- Forms for DNS, TUN, ports, external controllers, core options, appearance, backups, and related settings.
- Chinese text input, multiline editing, basic validation, isolated persistence, and local demo backup history, restore, and deletion.
- Text and SVG snapshots, UI previews, and a GitHub Actions check workflow.
- Rendering, form, interaction, and persistence regression tests; bilingual README and CHANGELOG files.

### Scope

- All network data and actions are local simulations; mihomo is not connected.
- Subscription downloads, enhancement execution, TUN permissions, system proxy, WebDAV, and core updates remain pending.
- Desktop tray and window features use terminal equivalents or are marked inapplicable in the feature mapping.
