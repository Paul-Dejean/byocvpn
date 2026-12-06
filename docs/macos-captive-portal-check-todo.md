# To check: macOS captive-portal check under lockdown

## The question

When lockdown (or a blocked session) keeps the firewall closed, does macOS still bring a newly
joined Wi-Fi network fully up? If not, the daemon can never reach the VPN server on that network
and the user stays blocked until they turn lockdown off.

## Why it might not

Mullvad documents this in `docs/allow-macos-network-check.md` of `mullvadvpn-app`: after joining a
network, macOS runs its captive-portal check (`captive.apple.com`, `netcts.cdn-apple.com`) and
withholds the default route until the check finishes or times out. With everything blocked the
check cannot finish, so the network stays without a default route for a while.

Their workaround: in the blocked state a local resolver answers those two names with
`198.51.100.1` (TTL 3 seconds), so the check completes at once. It does not make hotel or café
login pages work; it only gets the default route published.

## Manual test

Not runnable in CI; needs a real Mac and a real Wi-Fi network.

- [ ] Enable lockdown, no VPN session.
- [ ] Turn Wi-Fi off, then join a network (ideally a different one).
- [ ] Time how long `route -n get default` takes to show a gateway.
- [ ] Try to connect to a VPN server as soon as the Wi-Fi shows connected: does it succeed, fail,
      or succeed only after a delay?
- [ ] Repeat with a blocked session (kill the tunnel while connected) instead of lockdown.
- [ ] Repeat on a network with a real login page: confirm the expected answer is "turn lockdown
      off, log in, turn it back on".

## If the delay is real

Option to evaluate: a resolver used only in the blocked state that answers the two Apple names
with a fixed address, as Mullvad does. Everything else stays as it is (DNS set per network
service with `networksetup`, recovery file, change notifications).
