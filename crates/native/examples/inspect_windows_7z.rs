//! Static reading for tools/controllo_automatico.py.

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let file = args.next().ok_or("Expected an archive file.")?;
    let app = args.next().and_then(|value| value.into_string().ok()).ok_or("Expected an app id.")?;
    let program = artcraft_launcher_native::seven_zip::inspect(std::path::Path::new(&file), &app)?;
    println!("{}", program.display());
    Ok(())
}
