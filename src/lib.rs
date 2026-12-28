//! Automatisation de SolidWorks sur Windows.
//!
//! Cette crate encapsule les appels COM utilisés par SWCom. Elle fournit une instance
//! [`SolidWorksApp`] et les structures de données nécessaires à la gestion des propriétés,
//! des assemblages et des exports.
//!
//! # Threading
//!
//! Les objets SolidWorks et COM sont liés au thread qui les a créés. Créez un
//! [`ComApartment`] puis une [`SolidWorksApp`] sur le même thread, et effectuez tous leurs
//! appels sur ce thread. Ne les envoyez pas à un autre thread.
//!
//! # Exemple
//!
//! ```no_run
//! use solidworks_automation::{ComApartment, Result, SolidWorksApp};
//!
//! fn read_properties(path: &str) -> Result<usize> {
//!     let _com = ComApartment::initialize()?;
//!     let solidworks = SolidWorksApp::connect()?;
//!     let properties = solidworks.get_file_properties(path)?;
//!     solidworks.shutdown()?;
//!     Ok(properties.len())
//! }
//! ```

mod application;
mod dispatch;
mod error;
mod properties;

pub use application::{ComApartment, SolidWorksApp};
pub use error::{Error, Result};
pub use properties::{AssemblyItem, AssemblyItemKind, AssemblyTreeNode, CustomProperty};
