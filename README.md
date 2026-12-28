# solidworks-automation

Automatisation de SolidWorks via COM pour SWCom.

Bibliothèque Rust qui permet de contrôler SolidWorks depuis du code Rust en utilisant l'API COM Windows.

## Fonctionnalités

- Connexion à une instance SolidWorks via COM
- Manipulation des applications, documents et propriétés SolidWorks
- Gestion des erreurs COM

## Installation

Ajoute cette bibliothèque à ton `Cargo.toml` :

```toml
[dependencies]
solidworks-automation = { path = "chemin/vers/solidworks-automation" }
```

## Utilisation

```rust
use solidworks_automation::application::SolidworksApplication;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ouvre une connexion à SolidWorks
    let app = SolidworksApplication::new()?;
    // ... ton code ici
    Ok(())
}
```

## Prérequis

- Windows
- SolidWorks installé
- Rust stable

## License

Privé — tous droits réservés.
