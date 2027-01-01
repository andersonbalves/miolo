//! Publishes a staged revision as a whole: validate every batch, decide, then swap the pointer once.
//! Expected rejections are values; only storage failures leave as infrastructure errors.
use miolo_domain::indexing::decisions::publication::{
    self as decisions, BatchRejection, BatchShape, Publication, REVISION_CONFLICT,
    REVISION_INCOMPLETE, Reconciliation, StagedRevision,
};
use miolo_infrastructure::indexing::publication_store::{PublicationStore, StoreError};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum PublishOutcome {
    Published {
        version: u64,
    },
    /// A restart found the pointer already on this revision: nothing is written again.
    AlreadyPublished,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PublicationError {
    Incomplete {
        missing: Vec<u32>,
    },
    Rejected {
        ordinal: u32,
        reason: BatchRejection,
    },
    Conflict {
        current_version: u64,
    },
    Storage(String),
}

impl PublicationError {
    /// One line for the operator: stable code and reason, never a stored value.
    pub fn diagnostic(&self) -> String {
        match self {
            Self::Incomplete { missing } => {
                format!("{REVISION_INCOMPLETE} reason=incomplete missing={missing:?}")
            }
            Self::Rejected { ordinal, reason } => format!(
                "{REVISION_INCOMPLETE} reason={} ordinal={ordinal}",
                reason_label(*reason)
            ),
            Self::Conflict { current_version } => {
                format!("{REVISION_CONFLICT} current_version={current_version}")
            }
            Self::Storage(message) => format!("storage_unavailable detail={message}"),
        }
    }
}

fn reason_label(reason: BatchRejection) -> &'static str {
    match reason {
        BatchRejection::OutOfOrder => "out_of_order",
        BatchRejection::MissingOrigin => "missing_origin",
        BatchRejection::DimensionMismatch => "dimension_mismatch",
        BatchRejection::NonFiniteValue => "non_finite_value",
    }
}

/// `expected_version` is the pointer version the job read when it started staging.
pub struct Request<'a> {
    pub document: &'a str,
    pub revision: &'a str,
    pub expected_batches: u32,
    pub expected_version: u64,
    pub dimension: usize,
}

pub fn publish_revision(
    store: &PublicationStore,
    request: &Request<'_>,
) -> Result<PublishOutcome, PublicationError> {
    let active = store.active(request.document).map_err(storage)?;
    if decisions::reconcile(request.revision, &active) == Reconciliation::AlreadyPublished {
        return Ok(PublishOutcome::AlreadyPublished);
    }

    let batches = store.read_staged(request.revision).map_err(storage)?;
    validate_batches(&batches, request.dimension)?;

    let staged = StagedRevision {
        revision: request.revision.to_string(),
        expected_batches: request.expected_batches,
        staged_ordinals: batches
            .iter()
            .map(|batch| batch.ordinal)
            .collect::<BTreeSet<_>>(),
    };
    match decisions::decide_publication(&staged, request.expected_version, &active) {
        Publication::Incomplete { missing } => Err(PublicationError::Incomplete { missing }),
        Publication::Conflict { current_version } => {
            Err(PublicationError::Conflict { current_version })
        }
        Publication::Publish { .. } => {
            match store.publish(request.document, request.revision, request.expected_version) {
                Ok(version) => Ok(PublishOutcome::Published { version }),
                Err(StoreError::Conflict { current_version }) => {
                    Err(PublicationError::Conflict { current_version })
                }
                Err(error) => Err(storage(error)),
            }
        }
    }
}

/// Batches arrive sorted by ordinal, so the position of each batch is its expected ordinal.
fn validate_batches(batches: &[BatchShape], dimension: usize) -> Result<(), PublicationError> {
    for (position, batch) in batches.iter().enumerate() {
        let expected = u32::try_from(position).unwrap_or(u32::MAX);
        decisions::check_batch(batch, expected, dimension).map_err(|reason| {
            PublicationError::Rejected {
                ordinal: batch.ordinal,
                reason,
            }
        })?;
    }
    Ok(())
}

fn storage(error: StoreError) -> PublicationError {
    match error {
        StoreError::Conflict { current_version } => PublicationError::Conflict { current_version },
        StoreError::UnknownDocument => PublicationError::Storage("unknown_document".to_string()),
        StoreError::InvalidIdentifier => {
            PublicationError::Storage("invalid_identifier".to_string())
        }
        StoreError::Infrastructure(message) => PublicationError::Storage(message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use miolo_infrastructure::indexing::publication_store::StagedChunk;
    use std::{
        fs,
        path::{Path, PathBuf},
    };

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("miolo-publish-flow-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn chunk(id: &str, origin: Option<&str>, vector: &[f32]) -> StagedChunk {
        StagedChunk {
            chunk_id: id.to_string(),
            origin: origin.map(str::to_string),
            vector: vector.to_vec(),
        }
    }

    fn stage(store: &PublicationStore, revision: &str, ordinal: u32, chunks: &[StagedChunk]) {
        if store
            .stage_batch("manual", revision, ordinal, chunks)
            .is_err()
        {
            unreachable!("staging must succeed in the proof");
        }
    }

    fn open(dir: &Path) -> PublicationStore {
        match PublicationStore::open(dir) {
            Ok(store) => store,
            Err(error) => unreachable!("store must open: {error:?}"),
        }
    }

    /// Publishes revision r1 with two valid batches so later scenarios start from version 1.
    fn with_published_r1(dir: &Path) -> PublicationStore {
        let store = open(dir);
        if store.ensure_document("manual").is_err() {
            unreachable!("document must exist");
        }
        let ok = [chunk("r1-0", Some("manual.md#1"), &[0.1, 0.2])];
        stage(&store, "r1", 0, &ok);
        stage(
            &store,
            "r1",
            1,
            &[chunk("r1-1", Some("manual.md#2"), &[0.3, 0.4])],
        );
        let request = Request {
            document: "manual",
            revision: "r1",
            expected_batches: 2,
            expected_version: 0,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Ok(PublishOutcome::Published { version: 1 })
        );
        store
    }

    #[test]
    fn req_base_03_queda_durante_preparacao_nao_publica_lote_parcial() {
        let dir = scratch("preparacao");
        let store = with_published_r1(&dir);
        stage(
            &store,
            "r2",
            0,
            &[chunk("r2-0", Some("manual.md#1"), &[0.5, 0.6])],
        );
        let request = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 2,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Err(PublicationError::Incomplete { missing: vec![1] })
        );
        assert_eq!(
            store.active("manual").map(|p| p.revision).ok(),
            Some("r1".into())
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_03_queda_apos_troca_reconhece_revisao_sem_publicar_de_novo() {
        let dir = scratch("apos-troca");
        let store = with_published_r1(&dir);
        stage(
            &store,
            "r2",
            0,
            &[chunk("r2-0", Some("manual.md#1"), &[0.5, 0.6])],
        );
        stage(
            &store,
            "r2",
            1,
            &[chunk("r2-1", Some("manual.md#2"), &[0.7, 0.8])],
        );
        let request = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 2,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Ok(PublishOutcome::Published { version: 2 })
        );
        // The job died before recording completion; the restart runs the same request again.
        drop(store);
        let reopened = open(&dir);
        assert_eq!(
            publish_revision(&reopened, &request),
            Ok(PublishOutcome::AlreadyPublished)
        );
        assert_eq!(reopened.active("manual").map(|p| p.version).ok(), Some(2));
        assert_eq!(
            reopened
                .visible_chunk_ids("manual")
                .map(|ids| ids.len())
                .ok(),
            Some(2)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_03_escrita_atrasada_retorna_revision_conflict() {
        let dir = scratch("atrasada");
        let store = with_published_r1(&dir);
        stage(
            &store,
            "r2",
            0,
            &[chunk("r2-0", Some("manual.md#1"), &[0.5, 0.6])],
        );
        stage(
            &store,
            "r2",
            1,
            &[chunk("r2-1", Some("manual.md#2"), &[0.7, 0.8])],
        );
        // Another writer moved the pointer to version 2 before this candidate published.
        let other = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 2,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &other),
            Ok(PublishOutcome::Published { version: 2 })
        );
        stage(
            &store,
            "r3",
            0,
            &[chunk("r3-0", Some("manual.md#1"), &[0.9, 0.1])],
        );
        let stale = Request {
            document: "manual",
            revision: "r3",
            expected_batches: 1,
            expected_version: 1,
            dimension: 2,
        };
        let outcome = publish_revision(&store, &stale);
        assert_eq!(
            outcome,
            Err(PublicationError::Conflict { current_version: 2 })
        );
        assert!(outcome.is_err_and(|error| error.diagnostic().starts_with(REVISION_CONFLICT)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_04_vetor_incompativel_mantem_revisao_invisivel() {
        let dir = scratch("dimensao");
        let store = with_published_r1(&dir);
        stage(
            &store,
            "r2",
            0,
            &[chunk("r2-0", Some("manual.md#1"), &[0.5, 0.6, 0.7])],
        );
        let request = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 1,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Err(PublicationError::Rejected {
                ordinal: 0,
                reason: BatchRejection::DimensionMismatch
            })
        );
        assert_eq!(
            store.active("manual").map(|p| p.revision).ok(),
            Some("r1".into())
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_04_origem_indisponivel_bloqueia_a_publicacao() {
        let dir = scratch("origem");
        let store = with_published_r1(&dir);
        stage(&store, "r2", 0, &[chunk("r2-0", None, &[0.5, 0.6])]);
        let request = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 1,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Err(PublicationError::Rejected {
                ordinal: 0,
                reason: BatchRejection::MissingOrigin
            })
        );
        assert_eq!(store.active("manual").map(|p| p.version).ok(), Some(1));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_04_lote_fora_de_ordem_mantem_revisao_invisivel() {
        let dir = scratch("ordem");
        let store = with_published_r1(&dir);
        stage(
            &store,
            "r2",
            0,
            &[chunk("r2-0", Some("manual.md#1"), &[0.5, 0.6])],
        );
        stage(
            &store,
            "r2",
            2,
            &[chunk("r2-2", Some("manual.md#3"), &[0.7, 0.8])],
        );
        let request = Request {
            document: "manual",
            revision: "r2",
            expected_batches: 3,
            expected_version: 1,
            dimension: 2,
        };
        assert_eq!(
            publish_revision(&store, &request),
            Err(PublicationError::Rejected {
                ordinal: 2,
                reason: BatchRejection::OutOfOrder
            })
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
