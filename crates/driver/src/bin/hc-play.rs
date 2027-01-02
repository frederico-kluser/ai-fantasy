//! Game-only worker. Installed next to the local server as hc-guard.
use std::process::ExitCode;

fn main() -> ExitCode {
    if !std::env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--metal-worker")])
    {
        eprintln!("Erro: comando inválido — Solução: abra o servidor do jogo");
        return ExitCode::from(2);
    }
    #[cfg(target_os = "macos")]
    if hermeneutic_driver::device::metal::serve_game().is_ok() {
        return ExitCode::SUCCESS;
    }
    eprintln!("Erro: executor de partida indisponível — Solução: confira o perfil e o supervisor");
    ExitCode::FAILURE
}
