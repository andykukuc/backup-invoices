# backup-invoices

A lightweight Rust binary that rsyncs an invoice directory to a remote NAS over SSH. Designed to run as a cron job or systemd service on a Linux server.

## What it does

- Runs `rsync` over SSH to mirror a local invoice share to a QNAP NAS
- Logs every run with timestamps to `/var/log/backup-invoices.log` and stdout
- Uses `--checksum` for accurate change detection (not just timestamps)
- Uses `--delete` to keep the destination in sync with the source
- Exits with code `1` on failure so cron/systemd can detect and alert

## Requirements

- Rust 1.70+ (to build)
- `rsync` installed on the host
- SSH key-based access to the destination NAS

## Configuration

Edit the constants at the top of `src/main.rs` before building:

```rust
const SOURCE: &str = "/mnt/samba_pool/samba/invoices/";
const DEST_HOST: &str = "admin@nas.yourdomain.com";
const DEST_PORT: &str = "22";
const DEST_PATH: &str = "/share/backups/invoices/";
const SSH_KEY: &str = "/home/youruser/.ssh/nas_key";
const LOG_PATH: &str = "/var/log/backup-invoices.log";
```

## Build

```bash
git clone git@github.com:andykukuc/backup-invoices.git
cd backup-invoices
cargo build --release
```

The binary will be at `target/release/backup-invoices`.

## Usage

```bash
./target/release/backup-invoices
```

Sample log output:
```
[2026-05-14 02:00:01] --- backup-invoices started ---
[2026-05-14 02:00:03] rsync: sending incremental file list
[2026-05-14 02:00:04] rsync: Invoice_2026_0042.xlsm
[2026-05-14 02:00:05] --- backup-invoices complete: SUCCESS ---
```

## Automating with systemd

Create `/etc/systemd/system/backup-invoices.service`:
```ini
[Unit]
Description=Invoice backup to NAS

[Service]
Type=oneshot
ExecStart=/usr/local/bin/backup-invoices
```

Create `/etc/systemd/system/backup-invoices.timer`:
```ini
[Unit]
Description=Run invoice backup nightly

[Timer]
OnCalendar=*-*-* 02:00:00
Persistent=true

[Install]
WantedBy=timers.target
```

Enable:
```bash
systemctl enable --now backup-invoices.timer
```

## License

MIT
