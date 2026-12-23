# wifi-keep

Keeps a Linux laptop on the Wi-Fi network you choose. When the connection drops, or the laptop has moved to another
network, `wifi-keep` brings it back as soon as your network is in range.

## How it works

- Every 10 seconds it asks NetworkManager whether your chosen profile is connected.
- If it is not, and the network is in range, it connects.
- If the network is out of range, it leaves your current connection alone.
- While your network is gone or refuses to connect, it tries only once a minute.

## Install

You need Linux with NetworkManager, a Wi-Fi network you have already connected to once, and
[Rust](https://rustup.rs) 1.85 or newer.

```sh
git clone https://github.com/cocodedk/wifi-keep
cd wifi-keep
cargo install --locked --path .
```

## Use

List your saved networks, then start it with the name or UUID of the one you want:

```sh
nmcli -f NAME,UUID,TYPE connection show
wifi-keep "My Wi-Fi"
```

It prints `My Wi-Fi: connected` once your network is in use. Press Ctrl+C to stop it.

To run it in the background every time you log in, use the UUID:

```sh
mkdir -p ~/.config/systemd/user
cp systemd/wifi-keep@.service ~/.config/systemd/user/
systemctl --user enable --now wifi-keep@YOUR-UUID.service
```

See what it does with `journalctl --user -u 'wifi-keep@*' -f`. To use another network for a while, stop it first with
`systemctl --user stop 'wifi-keep@*'`.

## Safety

- It runs as your own user, never as root.
- It never sees your Wi-Fi password: NetworkManager keeps it.
- It uses only Rust's standard library, and `unsafe` code is forbidden.
- It opens no network connections of its own and starts one program, `nmcli`, without a shell.

## Why Rust

[Rattle](https://github.com/anthropics/rattle) and [Blood](https://github.com/anomalyco/blood) were considered too.
In December 2026 both projects warn against production use: Rattle is an unmaintained research preview with known
holes, and Blood's ownership checker has known gaps. Rust is memory safe and proven in production.

## Author

**Babak Bandpey** — [cocode.dk](https://cocode.dk) | [LinkedIn](https://linkedin.com/in/babakbandpey) | [GitHub](https://github.com/cocodedk)

## License

[MITNC-1.0](LICENSE) | © 2026 [Cocode](https://cocode.dk)
