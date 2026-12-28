//! Casos de uso, puertos y DTO. Depende solo de `domain`.

/// Identifica un binario de la plataforma en logs y health.
pub fn service_label(service: &str) -> String {
    format!("{}/{}", domain::PLATFORM_NAME, service)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_combines_platform_and_service() {
        assert_eq!(service_label("api"), "catalog-platform/api");
    }
}
