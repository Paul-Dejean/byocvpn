# Kill switch and lockdown plan

Reference: Mullvad's `docs/security.md` (https://github.com/mullvad/mullvadvpn-app/blob/main/docs/security.md).

## Status

Implemented on branch `feat/kill-switch-lockdown`, from `main`. All six phases are written.

### Checked

- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass on macOS.
- Frontend type-check, lint and formatting pass.
- The relay forwarded a real `CONNECT` to `sts.amazonaws.com:443` and refused `example.com` (the `#[ignore]` test in `crates/daemon/src/relay.rs`).
- The Android Rust code compiles for `aarch64-linux-android`, the plugin's Kotlin compiles and the manifest merges.
- The Windows firewall code type-checks and passes clippy against the real `windows-sys` bindings for `x86_64-pc-windows-msvc`, in a scratch crate with a stub for `byocvpn_core`. The whole daemon cannot be cross-compiled from macOS.

### Not checked

- No firewall rule has been applied on a real machine, on any OS. `pfctl`, `iptables`, `ip6tables` and the Windows Filtering Platform all need administrator rights. Only the rule and filter builders are tested.
- The Linux and Windows builds of the full workspace were not compiled here; CI lints all three.
- The relay has not carried a real call from the cloud SDKs with credentials.
- Nothing was run on an Android device.

### Differences from the plan below

- **Three states, not four.** The daemon handles a connect as one blocking command, so `Connecting` is never observable. `TunnelState` is `Disconnected`, `Connected`, `Blocked`.
- **Lockdown lives only in the daemon** (`lockdown.json`). `VpnSettings` is removed from the app settings, so there is one source of truth and it is enforced before any app starts.
- **No seam traits in the daemon.** `main` does not have the `system/` seams from `test/daemon-effects`. Rules and policies are pure, tested functions; the effect side still calls the commands directly.
- **Relay has no token.** It listens on a fixed loopback port (61820, or 61821 in debug builds) and only forwards to an allowlist: `*.amazonaws.com`, `*.googleapis.com`, `*.oraclecloud.com`, `management.azure.com`, `login.microsoftonline.com`, `prices.azure.com`, `apexapps.oracle.com`, port 443 only. Any local process that is explicitly configured to use it can reach those hosts while blocked.
- **The exemption is "root" on macOS and Linux, not the daemon alone**: `user root` in `pf`, `--uid-owner 0` in `iptables`. Other root processes can therefore get out while blocked. This matches Mullvad; a dedicated group would be stricter. On Windows the exemption is the daemon's executable only.
- **The relay resolves names with `hickory-resolver`** against Cloudflare and Google, a new dependency of the daemon.
- **The proxy is set through `HTTPS_PROXY`.** The desktop app sets it at startup. The CLI forbids `unsafe`, so it re-runs itself once with the variable set. The AWS client reads it through a `doc(hidden)` builder hook of `aws-smithy-http-client`, which may change between releases. To check on Linux: whether the webview or a browser opened from the app inherits the variable.
- **Android keeps the interface without a swap in the first instant.** The service holds the interface and gives Rust a duplicate descriptor, so a dead tunnel blocks at once; the blocking interface that excludes the app then replaces it.
- **The update check is not gated.** It is desktop only, and the webview is not relayed, so the firewall already blocks it.
- **Windows filters do not outlive the daemon.** They are added in a dynamic Windows Filtering Platform session, so they disappear if the daemon stops or crashes and are reapplied when it starts. This was chosen because the code has never run: a mistake cannot leave a machine offline after the service is stopped. The cost is a leak window if the daemon crashes mid-session. The tunnel is matched by its addresses, not its interface.
- **Not done:** starting the systemd unit before the network, and a tray entry to turn lockdown off.

## Goal

| | Today | Target |
|---|---|---|
| Kill switch, macOS and Linux | toggle, on by default | always on, no setting |
| Kill switch, Windows | none (`NoopKillSwitch`) | always on |
| Kill switch, Android | none: a dropped tunnel leaks | always on, by keeping the VPN interface |
| Lockdown, desktop | none | toggle in the app, off by default |
| Lockdown, Android | Android system setting | unchanged, plus a button and a status line |
| Cloud provider traffic while blocked | blocked on desktop | always allowed |

Definitions used in this plan:

- **Kill switch**: while a session exists (connecting, connected, or dropped), nothing leaves the device outside the tunnel. It lifts only when the user disconnects.
- **Lockdown**: the same block also applies when there is no session at all.
- **Blocked**: any moment where the firewall is closed and no tunnel carries traffic. The app must still be able to list, spawn and terminate servers.

## Tunnel states

One state machine, owned by the daemon on desktop and by `vpn_backend/android.rs` on Android.

| State | Entered when | Traffic policy |
|---|---|---|
| Disconnected | start, or user disconnect | open; with lockdown on, same as Blocked |
| Connecting | connect requested | closed, plus the WireGuard endpoint and the tunnel |
| Connected | tunnel task running | closed, plus the WireGuard endpoint and the tunnel |
| Blocked | tunnel task ended by itself, or connect failed after the rules were applied | closed |

Allowed in every closed state: loopback, DHCPv4 and DHCPv6, the IPv6 neighbour discovery subset, and the cloud exemption (see Decision 1). DNS is not allowed outside the tunnel.

## Decision 1: how cloud traffic is exempted on desktop

This is the one open design choice. Both options need the same firewall rule shape (a pass rule matching an identity), so the rest of the plan does not depend on it.

### Option A: relay in the daemon (recommended)

The daemon listens on loopback and accepts HTTP `CONNECT` requests. The app's cloud clients use it as their proxy while the state is Blocked.

- The daemon does not make the cloud calls. It resolves the hostname and forwards encrypted bytes. TLS ends in the app, so credentials and request content never reach the daemon.
- The firewall passes the daemon's own sockets (`user root` on `pf`, owner or mark match on Linux, executable path on Windows). This is what Mullvad does.
- The daemon resolves names itself, with an in-process resolver, so no DNS rule is opened for the rest of the machine.
- The relay only accepts an allowlist of cloud hostname suffixes (AWS, Azure, GCP, Oracle), and a token handed out over the IPC socket, so other local processes cannot use it as a way out.

### Option B: a group on the app

The installer creates a `byocvpn` group, and the firewall passes sockets owned by that group.

- A group belongs to a process, not to individual calls. The cloud calls are made inside the UI process and the CLI, so the whole app has to run under that group: a small setgid launcher installed by the `.pkg` and `.deb` scripts, which switches group and starts the real app.
- The exemption then covers everything the app does, including the webview's third-party calls, as on Android.
- **DNS is the problem.** Name lookups are done by a system service (`mDNSResponder` on macOS, usually `systemd-resolved` on Linux), which is not in the group. The app could connect to an address but could not resolve `ec2.us-east-1.amazonaws.com`. The ways out are to open DNS for every process, which is a leak, or to give each of the four cloud clients an in-app resolver, which costs as much as giving them a proxy.
- Does not exist on Windows; there the rule would match the executable path instead.

### Why A

Both options need one hook in each cloud client (a proxy for A, a resolver for B). A also solves DNS and keeps the exemption limited to cloud hosts. B depends on file mode bits and on AppKit and GTK accepting a process started through a setgid launcher, neither of which is verified.

## Phase 0: spike, to settle Decision 1

### Done: can each cloud client take a proxy?

Checked by reading the SDK sources at the versions in `Cargo.lock`. Nothing was run.

| Client | How it takes a proxy | Change needed |
|---|---|---|
| AWS (`aws-smithy-http-client` 1.5.3) | `ProxyConfig` on the HTTP client builder | build the HTTP client explicitly in `crates/infra/aws/src/auth.rs` and set it on the `SdkConfig` |
| Azure REST and pricing | `reqwest` `.proxy()` | one builder call in `client.rs` and `pricing.rs` |
| Azure tokens (`azure_identity`) | `ClientOptions.transport` accepts a `reqwest::Client` | pass options in `crates/infra/azure/src/auth.rs` |
| Oracle REST and pricing | `reqwest` `.proxy()` | one builder call in `client.rs` and `pricing.rs` |
| GCP own `http` client | `reqwest` `.proxy()` | one builder call in `client.rs` |
| GCP SDK clients (`google-cloud-gax-internal` 0.7.22) | **no option.** It builds its own `reqwest` client, which reads `HTTPS_PROXY` from the environment when the client is built | see below |

All four can use the relay. GCP is the awkward one: its SDK only takes a proxy from the process environment.

### Decided: the relay is always used on desktop, with no fallback

All cloud traffic goes through the relay in every state. One code path, and GCP works.

- At startup, before any thread starts, the app and the CLI set `HTTPS_PROXY` to the relay and configure the AWS client with the same address.
- In Connected, the relay's outgoing traffic follows the routes into the tunnel like everything else.
- There is no direct path when the daemon is down. Cloud operations fail with a clear "daemon not running" error, as in Mullvad, where the app does nothing without its daemon.
- Consequences accepted: listing and terminating servers, the CLI, and running the app alone in development all need the daemon.
- Android has no relay: the OS exempts the app.

Rejected: using the relay only in Blocked. For GCP it would mean changing a process-wide environment variable at runtime, which is not safe in a multi-threaded process.

### Still to do

- On macOS, confirm with a throwaway anchor that a `pf` rule with `user root` passes the daemon's sockets while `block out all` is active. Needs `sudo`.
- Confirm by running it that a relay address carrying a token (`http://token@127.0.0.1:port`) is sent as proxy credentials by `reqwest` and by the AWS client.

## Phase 1: shared model (`crates/core`)

- `tunnel.rs`: replace `VpnStatus.connected: bool` with a state (`Disconnected`, `Connecting`, `Connected`, `Blocked`) plus `lockdown_enabled`. Regenerate the TypeScript bindings.
- `settings.rs`: remove `session_killswitch`; add `lockdown_enabled`, default `false`. Update `crates/ui/src-tauri/src/store_migration.rs`.
- `daemon_client.rs`: remove `kill_switch_enabled` from `VpnConnectParams`; add `DaemonCommand::SetLockdown { enabled }`. Remove the flag from `core/src/session.rs`.
- Daemon `vpn/session.rs`: drop `kill_switch_enabled` from `PersistedSession`. Old files still parse, since unknown fields are ignored.

## Phase 2: desktop daemon (`crates/daemon`)

### Policy as a value

- New pure function `build_firewall_policy(state, lockdown_enabled)` returning what is open: tunnel interface, WireGuard endpoint, the always-allowed set, the exemption identity.
- `KillSwitch::apply(server_ip, tun_name)` becomes `apply(&FirewallPolicy)`. Each platform keeps a pure rule builder with its own tests, and an effect side tested with ordered mock expectations.

### Rule sets

- macOS (`firewall/macos.rs`): extend `build_anchor_rules` with DHCP, neighbour discovery and the exemption rule.
- Linux (`firewall/linux.rs`): same additions. **Today only `iptables` is called, so IPv6 is not filtered at all.** Add the `ip6tables` equivalent.
- Local network access: not allowed in this plan. Could become an "Allow LAN" setting later, as in Mullvad.

### Behaviour

- `vpn/connect.rs`: the kill switch is unconditional. A failure to apply it fails the connect (today it is only a warning). Delete the "kill switch disabled" path.
- Tunnel task ends by itself: move to Blocked, keep the rules, report it in `Status`. Today the rules already stay, but the state is not modelled.
- `vpn/disconnect.rs`: `clear_system_state` applies the Disconnected policy, which keeps the rules when lockdown is on.
- `SetLockdown`: persist the flag in the daemon's own state file and reapply the current policy at once.
- Daemon start: read the flag and apply the policy before listening, then run `try_restore_session`.
- Daemon stop: keep the rules if lockdown is on or a session exists.

### Packaging

- `packaging/uninstaller-pkg-scripts/postinstall`, `packaging/deb-scripts/prerm`: remove the firewall rules. Neither does today, so an uninstall with lockdown on would leave the machine offline.
- `packaging/byocvpn-daemon.service`: start before the network is up, to shorten the unprotected window at boot.
- Accept as a known limit: a short window at boot before the daemon applies the rules.

### Recovery

- CLI command to turn lockdown off (`byocvpn_cli lockdown off`), for when the UI is not usable.
- Tray entry showing the blocked state.

## Phase 3: cloud exemption (assuming Option A)

- Daemon: `CONNECT` relay on loopback, hostname allowlist, token check, in-process resolver. The allowlist check and request parsing are pure functions with tests.
- `crates/app`: on desktop, always build providers with the relay as proxy. This belongs in `byocvpn_app`, the only crate that names the four providers; each infra crate takes the proxy as a constructor argument, and GCP picks it up from `HTTPS_PROXY`.
- When the daemon is not running, cloud operations return a "daemon not running" error instead of a network failure.
- `CLAUDE.md` and `scripts/dev.sh`: note that the app alone no longer reaches the cloud without the daemon.
- The webview's third-party calls (`queries/networkLocation.ts`, `queries/updates.ts`) do not use the relay and so fail while blocked. The UI skips them in Blocked instead of showing an error.

## Phase 4: Android

The VPN service is never dropped while a session exists. Today it is stopped when the tunnel dies; the plan keeps it running and swaps the interface it holds.

### Kill switch

The **blocking interface** has the same addresses and default routes as the normal one, nothing reads from it, and ByocVPN's own package is excluded with `addDisallowedApplication` so the app can still reach the cloud. Android only allows choosing excluded apps when an interface is created, so going to Blocked is a swap: the new interface is established before the old descriptor is closed, leaving no gap.

`crates/android/android/src/main/java/ByocVpnService.kt`

- Add the function that creates the blocking interface.
- The service keeps that interface's descriptor and closes it when the service stops. Rust needs no descriptor in Blocked.
- Run as a foreground service with a persistent notification ("VPN connected" or "Traffic blocked"), so Android does not kill it in the background.

`crates/android/android/src/main/java/AndroidVpnPlugin.kt`

- Add a `block` command calling the function above.

`crates/android/android/src/main/AndroidManifest.xml`

- Declare the foreground service permission and service type, and the notification permission for Android 13+.

`crates/android/src/lib.rs`

- Add the matching Rust method, `establish_blocking_interface`.

`crates/ui/src-tauri/src/vpn_backend/android.rs`

- Tunnel task ends by itself: call `establish_blocking_interface` and publish Blocked. Today `run_status_stream` calls `disconnect_tunnel` and stops the service.
- Connect fails after the interface is up: go to Blocked. Today it stops the service.
- Reconnect: establish a normal interface, which replaces the blocking one, and start a new tunnel task.
- Disconnect: stop the service, as today.
- Stop reading `kill_switch_enabled`, which Phase 1 removes.

Known limits: the user revoking the VPN in system settings, starting another VPN app, or Android killing the process removes the interface. Only the system lockdown covers those.

### Lockdown (system setting, not controllable by the app)

`AndroidVpnPlugin.kt` and `crates/android/src/lib.rs`

- A command opening `Settings.ACTION_VPN_SETTINGS`.
- A command reading `isAlwaysOn()` and `isLockdownEnabled()` (Android 10+).

`vpn_backend/android.rs`

- Handle Android starting the service by itself under always-on: the app shows Disconnected and nothing is established until the user connects.

### UI on Android

- `SessionKillswitchCard.tsx`: kill switch row reads "always on", replacing the "Managed by Android" text. Lockdown row shows the status and a button to the system settings.
- Connection screen: the Blocked state with Reconnect and Disconnect (shared with desktop, Phase 5).
- `queries/networkLocation.ts`, `queries/updates.ts`: skip the IP lookup and the update check while Blocked, or while disconnected with lockdown on. Android exempts the whole app, so those would go to a third party from the real IP.

### To verify on a real phone

- Kill the tunnel mid-session: other apps are blocked, ByocVPN can still spawn a server.
- Reconnect from Blocked: no moment where another app gets out.
- With both system toggles on and the VPN down: ByocVPN can still list regions and spawn.
- App in the background for a long time: the service survives.

## Phase 5: UI (`crates/ui`)

- `SessionKillswitchCard.tsx`: the kill switch row becomes information only ("always on").
- New lockdown row: a toggle on desktop; on Android, the status and a button to the system settings.
- Connection screen: a Blocked state with Reconnect and Disconnect, and a short explanation that the app can still manage servers.
- Hide the lockdown toggle on Windows until Phase 6.
- Update `dev/browserPreviewMocks.ts`.

## Phase 6: Windows

- Replace `NoopKillSwitch` with Windows Filtering Platform rules: same policy, exemption by the daemon's executable path.
- Until then, Windows has neither feature and the UI must say so.

## Verification

- Unit tests for every rule builder, the policy function, the state transitions, and the relay's allowlist and parsing. No unit test touches `pfctl`, `iptables` or the routing table.
- `#[ignore]` system tests on CI runners: apply each policy and check that a blocked destination fails and the exemption succeeds.
- Manual matrix per platform:

| Case | Expected |
|---|---|
| kill the tunnel task mid-session | other apps offline, app can spawn and terminate |
| server terminated mid-session | no leak, Disconnect restores the network |
| disconnect, lockdown off | network normal |
| disconnect, lockdown on | other apps offline, app can spawn |
| reboot with lockdown on | blocked once the daemon is up |
| daemon crash while connected | still blocked, session restored on restart |
| uninstall with lockdown on | network normal |

## Suggested order

1. Phase 0 spike.
2. Phase 4 Android kill switch: independent of Decision 1, and closes a real leak.
3. Phases 1 and 2: always-on kill switch and lockdown on macOS and Linux.
4. Phase 3: cloud exemption. Lockdown should not ship on desktop before this.
5. Phase 5 alongside each of the above.
6. Phase 6.

## Out of scope

- Detecting a dead server while the tunnel task is still running (no handshake for some time) and moving to Blocked automatically. Until then the user presses Disconnect.
- "Allow LAN" and split tunnelling.
- iOS.
