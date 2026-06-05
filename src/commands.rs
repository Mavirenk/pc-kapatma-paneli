use std::io;
use std::process::Command;

/// Belirtilen saniye sonra sistemi kapatmak için shutdown komutu çalıştırır.
pub fn schedule_shutdown(seconds: u32) -> io::Result<()> {
    Command::new("shutdown")
        .args(["-s", "-t", &seconds.to_string()])
        .spawn()?;
    Ok(())
}

/// Zamanlanmış kapatma işlemini iptal eder.
pub fn cancel_shutdown() -> io::Result<()> {
    Command::new("shutdown")
        .arg("-a")
        .spawn()?;
    Ok(())
}
