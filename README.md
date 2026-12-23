# wifi-keep

Keeps a Linux laptop on the Wi-Fi network you choose. When the connection drops, or the laptop has moved to another
network, `wifi-keep` brings it back as soon as your network is in range.

## Website

- [English](https://wifi-keep.cocode.dk/)
- [فارسی (Persian)](https://wifi-keep.cocode.dk/fa/)

## How it works

- Every 10 seconds it asks NetworkManager whether your chosen network is connected.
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
mkdir -p ~/.config/systemd/user
cp systemd/wifi-keep.service ~/.config/systemd/user/
systemctl --user enable wifi-keep.service
```

The last step makes it start every time you log in.

## Use

Run `wifi-keep` and type the number of the network you want to stay on:

```
$ wifi-keep
  1. Home (connected now)
  2. Office (not in range)
Keep which network? [1-2] 1
Keeping you on Home.
```

It works in the background from then on. Run `wifi-keep` again to choose another network.
You can also choose one that is not in range: `wifi-keep` connects when you get there.

- To pause it until you next log in: `systemctl --user stop wifi-keep`
- To start it again: `systemctl --user start wifi-keep`
- To see what it does: `journalctl --user -u wifi-keep -f`

While your network is gone, your computer may join another saved network by itself. `wifi-keep` moves you back when
yours returns.

## Safety

- It runs as your own user, never as root.
- It never sees your Wi-Fi password: NetworkManager keeps it.
- It uses only Rust's standard library, and `unsafe` code is forbidden.
- It opens no network connections of its own and starts two programs, `nmcli` and `systemctl`, without a shell.

## Why Rust

[Rattle](https://github.com/anthropics/rattle) and [Blood](https://github.com/anomalyco/blood) were considered too.
In December 2026 both projects warn against production use: Rattle is an unmaintained research preview with known
holes, and Blood's ownership checker has known gaps. Rust is memory safe and proven in production.

## Author

**Babak Bandpey** — [cocode.dk](https://cocode.dk) | [LinkedIn](https://linkedin.com/in/babakbandpey) | [GitHub](https://github.com/cocodedk)

## License

[MITNC-1.0](LICENSE) | © 2026 [Cocode](https://cocode.dk)
