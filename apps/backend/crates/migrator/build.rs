// Recompila el binario cuando cambian las migraciones embebidas con `sqlx::migrate!`.
fn main() {
    println!("cargo:rerun-if-changed=../../migrations");
}
