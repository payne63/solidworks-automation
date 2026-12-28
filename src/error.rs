use std::fmt;

/// Erreur survenue lors d'une opération SolidWorks ou de son initialisation COM.
///
/// Ce type masque les détails de l'implémentation COM afin que les applications utilisatrices
/// n'aient pas à dépendre directement de la crate `windows`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    message: String,
}

impl Error {
    /// Crée une erreur métier avec un message descriptif.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub(crate) fn from_windows(error: windows::core::Error) -> Self {
        Self {
            message: format!("{error:?}"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// Résultat d'une opération SolidWorks.
pub type Result<T> = std::result::Result<T, Error>;
