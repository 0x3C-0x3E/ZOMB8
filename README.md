# ZOMB8
Multiplayer zombie arena shooter using UDP and the hecs ECS-System. Written in rust btw

## Building

> [!WARNING]
> see [Configuration](#Configuration) on how to change the server IP
### Client
```bash
cargo build -p client --release
```
### Server
```bash
cargo build -p server --release
```

## Configuration
The config file is located in assets/config.toml

Default Config file:
```
server_ip = "192.168.2.119"

port = 6969
tps = 20
```

# Todo

- [x] different bullet types
- [x] different player colors
- [ ] out of bounds check on server
- [ ] more guns
- [ ] bombs
- [ ] health packs give you extra health when full
- [ ] optional to pick up weapon crates
- [ ] username system
- [ ] server side anticheat
- [ ] lobby map
- [ ] using a HashMap<NetworkID, Entity> on the server for O(1)
