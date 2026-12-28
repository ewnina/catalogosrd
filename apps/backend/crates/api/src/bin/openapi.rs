//! Imprime el documento OpenAPI en stdout. Uso: `cargo run -q -p api --bin openapi`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", api::openapi::json()?);
    Ok(())
}
