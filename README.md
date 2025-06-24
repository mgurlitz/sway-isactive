# sway-isactive

A lightweight daemon that monitors Sway window manager state and publishes it to Redis for consumption by unprivileged background services.

## How it works

Periodically checks for the existence of the Sway IPC socket (`/run/user/$UID/sway-ipc.*.sock`) and publishes the result to Redis. This allows unprivileged services on other machines to determine whether a Sway desktop environment is currently running.

## Protocol

**Redis Key:** `sway-isactive`
**Values:** `"1"` (running) or `"0"` (not running)
**TTL:** 180 seconds

The key is automatically deleted if checking fails, and expires after 180 seconds if not refreshed.

## CLI Usage

### Modes

**Set mode** (default)
```bash
sway-isactive
```
Checks Sway state once and publishes to Redis. Run this from a systemd user service or cron job.

**Loop mode**
```bash
sway-isactive --loop
```
Continuously monitors Sway state, checking every 120 seconds. Useful for development or standalone daemon setups.

**Get mode**
```bash
sway-isactive <any-arg-except-loop>
```
Queries Redis and exits with status code 0 if Sway is running, 1 otherwise.

### Examples

**Check if Sway is running:**
```bash
if sway-isactive get; then
    echo "Sway is active"
fi
```

**Monitor continuously:**
```bash
sway-isactive --loop
```

## Sample Use Case: Raspberry Pi Light Controller

A Raspberry Pi running a background service can automatically control smart lights based on whether your desktop is active.

**On the desktop (where Sway runs):**

Create `~/.config/systemd/user/sway-isactive.service`:
```ini
[Unit]
Description=Publish Sway state to Redis

[Service]
ExecStart=/usr/local/bin/sway-isactive --loop
Restart=always

[Install]
WantedBy=default.target
```

Enable and start:
```bash
systemctl --user enable --now sway-isactive.service
```

**On the Raspberry Pi (unprivileged user):**

```bash
#!/bin/bash
# /home/pi/bin/light-controller.sh

while true; do
    if sway-isactive check; then
        # Desktop is active - enable bright lights
        hue-control --brightness 100
    else
        # Desktop is idle - dim lights
        hue-control --brightness 20
    fi
    sleep 60
done
```

The Raspberry Pi service runs as a regular user with no special privileges, querying Redis to make lighting decisions based on your desktop state.

## Configuration

Redis connection details are currently hardcoded in `src/main.rs:10`. Modify the connection string as needed:
```rust
let client = redis::Client::open("redis://:password@host:port")?;
```

## Building

```bash
nix build
# or
cargo build --release
```
