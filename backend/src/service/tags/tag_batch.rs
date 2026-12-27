//! Pilotage des traitements par lot.
//!
//! Générique à tous les lots — écriture de tags aujourd'hui, renommage et
//! déplacement demain. La commande qui lance un lot rend la main tout de suite ;
//! c'est par ici qu'on l'interrompt.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;
use sqlx::SqlitePool;

use crate::core::batch::runner::{self as batch_runner, BatchProgress, BatchReport};
use crate::core::audio_metadata::injector::edit::TagEdit;
use crate::core::audio_metadata::injector::injector;
use crate::service::library::move_service;
use crate::service::tags::tag_editor::{apply_and_resync, TagEditPayload};
use crate::utils::http::command_reply::CommandError;

/// Demande l'annulation d'un lot en cours.
///
/// Renvoie `false` si le lot est inconnu ou déjà terminé — l'interface peut
/// alors retirer son bouton sans rien signaler d'anormal.
///
/// L'annulation n'est pas immédiate : elle est constatée entre deux fichiers,
/// jamais pendant une écriture. Le compte rendu final arrive normalement, avec
/// le décompte de ce qui n'a pas été traité.
pub fn cancel_batch(job_id: String) -> bool {
    let cancelled = batch_runner::registry().cancel(&job_id);
    if cancelled {
        tracing::info!("🛑 Annulation demandée pour le lot {job_id}");
    }
    cancelled
}

/// L'avancement d'un lot en cours, et son bilan une fois fini.
pub fn batch_status(job_id: &str) -> (Option<BatchProgress>, Option<BatchReport>) {
    batch_runner::registry().status(job_id)
}

/// Photographie les champs qu'un lot va réécrire, pour pouvoir l'annuler.
///
/// La lecture est bloquante : cinq cents fichiers sur un partage réseau n'ont rien à
/// faire sur la boucle asynchrone.
async fn snapshot_tags(
    pool: &SqlitePool,
    paths: &[String],
    edit_of: Arc<impl Fn(&str) -> Option<Arc<TagEdit>> + Send + Sync + 'static>,
) -> Option<String> {
    let list = paths.to_vec();
    let snapshots: HashMap<String, String> = tokio::task::spawn_blocking(move || {
        use rayon::prelude::*;
        list.into_par_iter()
            .filter_map(|path| {
                let before = injector::snapshot(Path::new(&path), &*edit_of(&path)?).ok()?;
                Some((path, serde_json::to_string(&before).ok()?))
            })
            .collect()
    })
    .await
    .ok()?;

    move_service::journal_tags(pool, None, paths, |path| snapshots.get(path).cloned()).await.ok()
}

/// Lance un lot d'écritures : `edit_of` donne les modifications de chaque fichier.
///
/// Rend la main tout de suite avec l'identifiant du lot : le traitement se poursuit en
/// fond et rend compte par les événements `batch-progress` puis `batch-done`. Attendre
/// la fin bloquerait l'interface pendant des minutes sur une bibliothèque réseau.
///
/// L'annulation passe par `cancel_batch` avec cet identifiant.
async fn start_batch(
    pool: &SqlitePool,
    paths: Vec<String>,
    edit_of: impl Fn(&str) -> Option<Arc<TagEdit>> + Send + Sync + 'static,
) -> String {
    let edit_of = Arc::new(edit_of);

    // L'instantané est pris **avant** que rien ne soit écrit : c'est lui qui
    // rend le lot annulable, et le prendre après n'aurait aucun sens.
    if snapshot_tags(pool, &paths, edit_of.clone()).await.is_none() {
        tracing::warn!("🏷️ Instantané des tags non enregistré : ce lot ne pourra pas être annulé");
    }

    let job_id = uuid::Uuid::new_v4().to_string();
    let cancel = batch_runner::registry().start(&job_id);
    let pool = pool.clone();

    let id = job_id.clone();
    crate::app::platform::runtime::spawn(async move {
        let write = move |path: String| {
            let edit = edit_of(&path);
            let pool = pool.clone();
            async move {
                // Un chemin sans modification associée ne peut venir que d'une
                // incohérence de l'appelant : on le signale plutôt que de le taire.
                let edit = edit.ok_or_else(|| "Aucune modification pour ce fichier".to_string())?;
                apply_and_resync(&pool, &path, edit).await.map_err(String::from)?;
                Ok(())
            }
        };
        let report = batch_runner::run(id, cancel, paths, batch_runner::DEFAULT_CONCURRENCY, write, |progress| {
            batch_runner::registry().progress(&progress);
            crate::app::events::emit("batch-progress", progress);
        })
        .await;

        tracing::info!(
            "🏷  Lot terminé : {}/{} réussis, {} échecs{}",
            report.succeeded,
            report.total,
            report.failures.len(),
            if report.cancelled { ", annulé" } else { "" }
        );

        crate::app::events::emit("batch-done", &report);
        batch_runner::registry().finish(report);
    });

    job_id
}

/// Applique le **même** jeu de modifications à plusieurs fichiers. Rend l'identifiant du lot.
pub async fn write_tags_batch(
    pool: &SqlitePool,
    paths: Vec<String>,
    edit: TagEditPayload,
) -> Result<String, CommandError> {
    injector::refuse_cue_tracks(paths.iter())?;
    // La préparation a lieu **une seule fois** pour tout le lot. La refaire par
    // fichier redécoderait et réencoderait la même image cinq cents fois.
    let edit = Arc::new(prepare_shared_edit(edit).await?);
    Ok(start_batch(pool, paths, move |_| Some(edit.clone())).await)
}

/// Un fichier et les modifications qui lui sont propres.
#[derive(Debug, Deserialize)]
pub struct TagEditItem {
    pub path: String,
    pub edit: TagEditPayload,
}

/// Applique à chaque fichier des modifications **différentes**. Rend l'identifiant du lot.
///
/// Complète `write_tags_batch`, qui applique le même jeu à tous. Certaines
/// corrections ne peuvent pas être communes : numéroter les pistes d'un album
/// de 1 à N donne par définition une valeur par fichier.
///
/// Le coût à connaître : chaque élément prépare ses propres images. C'est sans
/// conséquence pour une numérotation, qui n'en comporte pas, et acceptable pour
/// un album d'une douzaine de titres — mais ce n'est pas la commande à choisir
/// pour poser une pochette sur cinq cents fichiers. `write_tags_batch` la
/// prépare une seule fois.
pub async fn write_tags_each(
    pool: &SqlitePool,
    items: Vec<TagEditItem>,
) -> Result<String, CommandError> {
    let paths: Vec<String> = items.iter().map(|item| item.path.clone()).collect();
    injector::refuse_cue_tracks(paths.iter())?;

    let prepared: HashMap<String, Arc<TagEdit>> = tokio::task::spawn_blocking(move || {
        items
            .into_iter()
            .map(|item| TagEdit::try_from(item.edit).map(|edit| (item.path, Arc::new(edit))))
            .collect::<Result<_, String>>()
    })
    .await
    .map_err(|e| format!("Préparation du lot interrompue : {e}"))??;

    Ok(start_batch(pool, paths, move |path| prepared.get(path).cloned()).await)
}

/// Convertit la charge utile une fois pour tout le lot.
///
/// Refuse une image « déjà présente » : cette référence désigne le contenu
/// d'**un** fichier précis et n'a aucun sens appliquée à cinquante autres.
/// Mieux vaut refuser que d'écrire un résultat imprévisible.
async fn prepare_shared_edit(edit: TagEditPayload) -> Result<TagEdit, String> {
    tokio::task::spawn_blocking(move || {
        // Une image « déjà présente » est désignée par son contenu dans UN
        // fichier : la référence ne veut rien dire appliquée aux quarante-neuf
        // autres. Vrai pour la liste comme pour la pochette commune.
        let references_existing = edit
            .images
            .iter()
            .flatten()
            .chain(edit.cover.iter())
            .any(|slot| slot.id.is_some());

        if references_existing {
            return Err(
                "Sur plusieurs fichiers, seules de nouvelles images peuvent être \
                 appliquées : une image déjà présente appartient à un seul fichier."
                    .to_string(),
            );
        }

        TagEdit::try_from(edit)
    })
    .await
    .map_err(|e| format!("Préparation du lot interrompue : {e}"))?
}
