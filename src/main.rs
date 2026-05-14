use chrono::Local;
  use std::fs;
  use std::io::Write;
  use std::process::Command;

  const SOURCE: &str = "/mnt/samba_pool/samba/invoices/";
  const DEST_HOST: &str = "admin@nas-lp.kukuclabs.net";
  const DEST_PORT: &str = "22357";
  const DEST_PATH: &str = "/share/CE_CACHEDEV1_DATA/backups_andy/invoices/";
  const SSH_KEY: &str = "/home/andykukuc/.ssh/nas-lp";
  const LOG_PATH: &str = "/var/log/backup-invoices.log";

  fn log_message(message: &str) {
      let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
      let line = format!("[{}] {}\n", timestamp, message);
      print!("{}", line);

      if let Ok(mut file) = fs::OpenOptions::new()
          .create(true)
          .append(true)
          .open(LOG_PATH)
      {
          let _ = file.write_all(line.as_bytes());
      }
  }

  fn main() {
      log_message("--- backup-invoices started ---");

      let ssh_opts = format!(
          "ssh -p {} -i {} -o StrictHostKeyChecking=accept-new -o BatchMode=yes",
          DEST_PORT, SSH_KEY
      );

      let output = Command::new("rsync")
          .args([
              "-avz",
              "--delete",
              "--checksum",
              "-e", &ssh_opts,
              SOURCE,
              &format!("{}:{}", DEST_HOST, DEST_PATH),
          ])
          .output();

      match output {
          Ok(result) => {
              let stdout = String::from_utf8_lossy(&result.stdout);
              let stderr = String::from_utf8_lossy(&result.stderr);

              if result.status.success() {
                  for line in stdout.lines() {
                      if !line.is_empty() {
                          log_message(&format!("rsync: {}", line));
                      }
                  }
                  log_message("--- backup-invoices complete: SUCCESS ---");
              } else {
                  log_message(&format!("ERROR: rsync failed: {}", stderr.trim()));
                  log_message("--- backup-invoices complete: FAILED ---");
                  std::process::exit(1);
              }
          }
          Err(e) => {
              log_message(&format!("ERROR: could not run rsync: {}", e));
              log_message("--- backup-invoices complete: FAILED ---");
              std::process::exit(1);
          }
      }
  }
