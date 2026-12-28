//! Tipos y reglas puras del dominio. Sin dependencias de infraestructura.

/// Nombre de la plataforma, usado por los binarios en el arranque.
pub const PLATFORM_NAME: &str = "catalog-platform";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_name_is_stable() {
        assert_eq!(PLATFORM_NAME, "catalog-platform");
    }
}
