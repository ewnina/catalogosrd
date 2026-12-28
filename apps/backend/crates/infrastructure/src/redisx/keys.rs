//! Claves de Redis con namespace. El `tenant_id` es un `Uuid` tipado y cada segmento se valida con una
//! lista blanca estricta: un segmento no puede contener `:` ni comodines, de modo que ninguna entrada
//! externa puede construir una clave de otro tenant ni de otro namespace.

use std::fmt;
use uuid::Uuid;

const MAX_PARTS: usize = 8;
const MAX_PART_LEN: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    NoParts,
    TooManyParts,
    InvalidPart,
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoParts => "la clave necesita al menos un segmento",
            Self::TooManyParts => "demasiados segmentos en la clave",
            Self::InvalidPart => "segmento de clave inválido (solo a-z 0-9 _ - .)",
        })
    }
}

impl std::error::Error for KeyError {}

/// Clave validada. Solo se puede construir con los constructores de este módulo.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key(String);

impl Key {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `t:{tenant}:{parte}:...` (p. ej. `t:{tenant}:pub:{publicacion}:item:{slug}`).
    pub fn tenant(tenant: Uuid, parts: &[&str]) -> Result<Self, KeyError> {
        Self::build(format!("t:{tenant}"), parts)
    }

    /// `g:{parte}:...` para datos no ligados a un tenant (nunca datos privados de un negocio).
    pub fn global(parts: &[&str]) -> Result<Self, KeyError> {
        Self::build("g".to_owned(), parts)
    }

    /// `rate:{scope}:{identificador_hmac}:{ventana}`.
    pub(crate) fn rate(scope: &str, identifier_hmac: &str, window: u64) -> Result<Self, KeyError> {
        let window = window.to_string();
        Self::build("rate".to_owned(), &[scope, identifier_hmac, &window])
    }

    fn build(prefix: String, parts: &[&str]) -> Result<Self, KeyError> {
        if parts.is_empty() {
            return Err(KeyError::NoParts);
        }
        if parts.len() > MAX_PARTS {
            return Err(KeyError::TooManyParts);
        }
        let mut key = prefix;
        for part in parts {
            if !valid_part(part) {
                return Err(KeyError::InvalidPart);
            }
            key.push(':');
            key.push_str(part);
        }
        Ok(Self(key))
    }
}

fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && part.len() <= MAX_PART_LEN
        && part.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn tenant_keys_are_namespaced_per_tenant() {
        let a = Key::tenant(tenant(1), &["pub", "p1", "item", "zapato"]).unwrap();
        let b = Key::tenant(tenant(2), &["pub", "p1", "item", "zapato"]).unwrap();
        assert_ne!(a, b);
        assert_eq!(
            a.as_str(),
            "t:00000000-0000-0000-0000-000000000001:pub:p1:item:zapato"
        );
        assert!(a.as_str().starts_with("t:"));
    }

    #[test]
    fn global_and_tenant_namespaces_never_collide() {
        let g = Key::global(&["x"]).unwrap();
        let t = Key::tenant(tenant(1), &["x"]).unwrap();
        assert_ne!(g, t);
        assert!(g.as_str().starts_with("g:"));
    }

    #[test]
    fn segments_cannot_inject_another_namespace_or_pattern() {
        let attacks = [
            "x:t:00000000-0000-0000-0000-000000000002:pub",
            "a:b",
            "*",
            "a*",
            "a?b",
            "[a-z]",
            "a b",
            "a\nb",
            "a\0b",
            "A",
            "ñ",
            "",
            "../x",
            "a/b",
            "{x}",
        ];
        for bad in attacks {
            assert_eq!(
                Key::tenant(tenant(1), &[bad]),
                Err(KeyError::InvalidPart),
                "debía rechazar {bad:?}"
            );
            assert_eq!(Key::global(&[bad]), Err(KeyError::InvalidPart));
        }
    }

    #[test]
    fn rejects_empty_oversized_and_overlong() {
        assert_eq!(Key::global(&[]), Err(KeyError::NoParts));
        assert_eq!(Key::global(&["a"; 9]), Err(KeyError::TooManyParts));
        assert_eq!(Key::global(&[&"a".repeat(129)]), Err(KeyError::InvalidPart));
        assert!(Key::global(&[&"a".repeat(128)]).is_ok());
    }
}
