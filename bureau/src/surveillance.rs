//! Seuls l’arrêt idempotent et la lecture utilisent un groupe interruptible.
//! Le pilote et le superviseur lancés par le relais héritent de ce groupe.
//! Ne jamais interrompre une transaction de commande ou de restauration ici.
use rustix::process::{Pid, Signal, kill_process_group};
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

pub(super) fn borner(cmd: &mut Command, delai: Duration) -> io::Result<Output> {
    let limite = Instant::now() + delai;
    let mut enfant = cmd.process_group(0).stdout(Stdio::piped()).spawn()?;
    let groupe = Pid::from_child(&enfant);
    let mut flux = enfant.stdout.take().expect("sortie redirigée");
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    // Vider le tube pendant l’exécution, y compris si la vue dépasse sa capacité.
    let resultat = (|| {
        std::thread::Builder::new().spawn(move || {
            let mut buf = Vec::new();
            let _ = tx.send(flux.read_to_end(&mut buf).map(|_| buf));
        })?;
        let stdout = rx
            .recv_timeout(limite.saturating_duration_since(Instant::now()))
            .map_err(|_| io::ErrorKind::TimedOut)??;
        // Une fin de tube précède souvent la sortie du pilote de peu.
        let mut pause = Duration::from_micros(125);
        loop {
            if let Some(status) = enfant.try_wait()? {
                return Ok(Output {
                    status,
                    stdout,
                    stderr: Vec::new(),
                });
            }
            if Instant::now() >= limite {
                return Err(io::ErrorKind::TimedOut.into());
            }
            std::thread::sleep(pause.min(limite.saturating_duration_since(Instant::now())));
            pause = (pause * 2).min(Duration::from_millis(5));
        }
    })();
    if resultat.is_err() {
        // L’enfant n’a pas encore été récolté. Son identifiant reste réservé.
        if groupe == Pid::INIT || kill_process_group(groupe, Signal::KILL).is_err() {
            let _ = enfant.kill();
        }
        let _ = enfant.wait();
    }
    resultat
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groupe_muet_et_sortie_fermee() {
        for script in ["sleep 5 & wait", "exec 1>&-; sleep 5"] {
            let debut = Instant::now();
            let err = borner(
                Command::new("/bin/sh").args(["-c", script]),
                Duration::from_millis(100),
            )
            .unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::TimedOut);
            assert!(debut.elapsed() < Duration::from_secs(3));
        }
        let sortie = borner(
            Command::new("/bin/sh").args(["-c", "printf ok; exit 2"]),
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(sortie.stdout, b"ok");
        assert_eq!(sortie.status.code(), Some(2));
    }
}
