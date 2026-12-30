use std::{marker::PhantomData, rc::Rc};

use windows::core::{w, ComInterface, IUnknown};
use windows::Win32::System::Com::{
    CLSIDFromProgID, CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch,
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, DISPATCH_METHOD,
};
use windows::Win32::System::Ole::GetActiveObject;

use super::{
    dispatch,
    properties::{AssemblyItem, AssemblyTreeNode, CustomProperty},
};
use crate::{Error, Result};

/// Représente l'initialisation COM sur le thread courant.
///
/// L'appartement COM est automatiquement libéré à la destruction de cette valeur.
pub struct ComApartment {
    _not_send_or_sync: PhantomData<Rc<()>>,
}

impl ComApartment {
    /// Initialise COM en mode appartement à thread unique (STA) sur le thread appelant.
    ///
    /// Conservez cette valeur tant que les objets SolidWorks associés sont utilisés. Elle libère
    /// automatiquement COM à sa destruction, sur le même thread.
    ///
    /// # Errors
    /// Renvoie une erreur si Windows ne peut pas initialiser COM sur ce thread.
    pub fn initialize() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.map_err(Error::from_windows)?;
        Ok(Self {
            _not_send_or_sync: PhantomData,
        })
    }
}

impl Drop for ComApartment {
    /// Libère l'initialisation COM associée à cette valeur.
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// Connexion à une instance SolidWorks et opérations disponibles sur ses documents.
///
/// Cette valeur est liée au thread sur lequel [`connect`](Self::connect) a été appelée.
pub struct SolidWorksApp {
    dispatch: IDispatch,
    started_by_program: bool,
    _not_send_or_sync: PhantomData<Rc<()>>,
}

impl SolidWorksApp {
    /// Se connecte à SolidWorks s'il est déjà actif, ou le démarre sinon.
    ///
    /// Cette méthode doit être appelée après l'initialisation de COM sur le thread courant.
    /// L'instance est mémorisée afin que [`shutdown`](Self::shutdown) ne ferme que celle
    /// démarrée par ce programme.
    ///
    /// # Errors
    /// Renvoie une erreur si SolidWorks ne peut pas être trouvé, démarré ou contacté via COM.
    pub fn connect() -> Result<Self> {
        Self::connect_com().map_err(Error::from_windows)
    }

    fn connect_com() -> windows::core::Result<Self> {
        let clsid = unsafe { CLSIDFromProgID(w!("SldWorks.Application"))? };
        let mut running_instance: Option<IUnknown> = None;

        if unsafe { GetActiveObject(&clsid, None, &mut running_instance) }.is_ok() {
            if let Some(running_instance) = running_instance {
                return Ok(Self {
                    dispatch: running_instance.cast()?,
                    started_by_program: false,
                    _not_send_or_sync: PhantomData,
                });
            }
        }

        let dispatch =
            unsafe { CoCreateInstance::<_, IDispatch>(&clsid, None, CLSCTX_LOCAL_SERVER)? };
        Ok(Self {
            dispatch,
            started_by_program: true,
            _not_send_or_sync: PhantomData,
        })
    }

    /// Récupère les propriétés personnalisées générales d'une pièce ou d'un assemblage.
    ///
    /// # Arguments
    /// * `file_path` — chemin d'un fichier `.sldprt` ou `.sldasm`.
    ///
    /// # Errors
    /// Renvoie une erreur si le format du fichier est invalide ou si un appel SolidWorks échoue.
    pub fn get_file_properties(&self, file_path: &str) -> Result<Vec<CustomProperty>> {
        super::properties::get_file_properties(&self.dispatch, file_path)
            .map_err(Error::from_windows)
    }

    /// Met à jour les propriétés personnalisées existantes et sauvegarde le document.
    ///
    /// # Arguments
    /// * `file_path` — chemin d'un fichier `.sldprt` ou `.sldasm`.
    /// * `properties` — propriétés modifiées à écrire.
    ///
    /// # Errors
    /// Renvoie une erreur si une propriété ne peut pas être modifiée ou si la sauvegarde échoue.
    pub fn update_file_properties(
        &self,
        file_path: &str,
        properties: &[CustomProperty],
    ) -> Result<()> {
        super::properties::update_file_properties(&self.dispatch, file_path, properties)
            .map_err(Error::from_windows)
    }

    /// Exporte des pièces et des assemblages en STEP AP214 à côté des fichiers source.
    ///
    /// Le tuple retourné contient le nombre d'exports réussis et les erreurs propres à chaque
    /// fichier. Une erreur globale est renvoyée si la configuration STEP ne peut pas être gérée.
    ///
    /// # Errors
    /// Renvoie une erreur si une préférence SolidWorks ne peut pas être lue, définie ou restaurée.
    pub fn export_step_files(&self, file_paths: &[String]) -> Result<(usize, Vec<String>)> {
        super::properties::export_step_files(&self.dispatch, file_paths)
            .map_err(Error::from_windows)
    }

    /// Exporte chaque dessin `.slddrw` en PDF à côté du fichier source.
    ///
    /// Le tuple retourné contient le nombre d'exports réussis et les erreurs propres à chaque
    /// dessin ; un échec individuel n'interrompt pas les exports suivants.
    ///
    /// # Errors
    /// Cette opération signale les échecs individuels dans le second élément du tuple.
    pub fn export_drawing_pdfs(&self, drawing_paths: &[String]) -> Result<(usize, Vec<String>)> {
        super::properties::export_drawing_pdfs(&self.dispatch, drawing_paths)
            .map_err(Error::from_windows)
    }

    /// Retourne le format papier (`A4`, `A3`, `A2`, `A1`, `A0` ou `Autre`) de la feuille active.
    ///
    /// # Errors
    /// Renvoie une erreur si le chemin n'est pas un dessin ou si sa feuille ne peut pas être lue.
    pub fn drawing_paper_size(&self, file_path: &str) -> Result<String> {
        super::properties::drawing_paper_size(&self.dispatch, file_path)
            .map_err(Error::from_windows)
    }

    /// Imprime un dessin `.slddrw` sur l'imprimante spécifiée avec son format de feuille.
    ///
    /// Les réglages d'impression initiaux du document sont restaurés après l'opération.
    ///
    /// # Errors
    /// Renvoie une erreur si le format a changé, si l'imprimante ne le prend pas en charge, ou
    /// si l'impression ou la restauration des réglages échoue.
    pub fn print_drawing(
        &self,
        file_path: &str,
        paper_format: &str,
        printer_name: &str,
    ) -> Result<()> {
        super::properties::print_drawing(&self.dispatch, file_path, paper_format, printer_name)
            .map_err(Error::from_windows)
    }

    /// Ouvre ou active un document SolidWorks et place sa fenêtre au premier plan.
    ///
    /// Le document reste ouvert après l'appel, même si l'instance SolidWorks a été lancée par
    /// l'application.
    ///
    /// # Arguments
    /// * `file_path` — chemin d'un fichier `.sldprt` ou `.sldasm`.
    ///
    /// # Errors
    /// Renvoie une erreur si le document ne peut pas être ouvert ou activé.
    pub fn open_file_and_activate(&self, file_path: &str) -> Result<()> {
        super::properties::open_file_and_activate(&self.dispatch, file_path)
            .map_err(Error::from_windows)
    }

    /// Retourne l'arborescence d'un assemblage et les quantités totales aplaties.
    ///
    /// Les composants identiques sont regroupés sous leur parent direct. Le second élément du
    /// tuple conserve la liste aplatie nécessaire aux exports de nomenclature.
    ///
    /// # Arguments
    /// * `file_path` — chemin d'un fichier `.sldasm`.
    ///
    /// # Errors
    /// Renvoie une erreur si le document n'est pas un assemblage ou si un appel SolidWorks échoue.
    pub fn get_assembly_tree(
        &self,
        file_path: &str,
    ) -> Result<(AssemblyTreeNode, Vec<AssemblyItem>)> {
        super::properties::get_assembly_tree(&self.dispatch, file_path).map_err(Error::from_windows)
    }

    /// Exporte les mises à plat DXF des pièces de tôlerie vers `dxf auto` à côté de l'assemblage.
    ///
    /// # Arguments
    /// * `assembly_path` — chemin de l'assemblage maître.
    /// * `sheet_metal_paths` — chemins des pièces reconnues comme tôlerie.
    ///
    /// # Errors
    /// Renvoie une erreur si le dossier de sortie ne peut pas être créé ou si le chemin de
    /// l'assemblage est invalide. Les échecs d'export individuels sont retournés séparément.
    pub fn export_sheet_metal_dxf(
        &self,
        assembly_path: &str,
        sheet_metal_paths: &[String],
    ) -> Result<(std::path::PathBuf, usize, Vec<String>)> {
        // Documents opened in an instance this program started are left to
        // shutdown()'s ExitApp instead of being closed one by one.
        super::properties::export_sheet_metal_dxf(
            &self.dispatch,
            assembly_path,
            sheet_metal_paths,
            !self.started_by_program,
        )
        .map_err(Error::from_windows)
    }

    /// Ferme SolidWorks uniquement si [`connect`](Self::connect) l'a démarré.
    ///
    /// Ne fait rien si l'instance était déjà active avant la connexion.
    ///
    /// # Errors
    /// Renvoie une erreur si SolidWorks ne peut pas être fermé.
    pub fn shutdown(&self) -> Result<()> {
        if self.started_by_program {
            dispatch::invoke(&self.dispatch, "ExitApp", DISPATCH_METHOD, &mut [], false)
                .map_err(Error::from_windows)?;
        }
        Ok(())
    }
}
