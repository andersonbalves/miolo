//! Publishes a revision as a whole. A staged revision becomes visible only when every batch
//! arrived and the expected pointer version still matches; checks run before any effect.
use alloc::{collections::BTreeSet, string::String, vec::Vec};

/// Stable code for a revision kept invisible because it is incomplete or failed validation.
pub const REVISION_INCOMPLETE: &str = "revision_incomplete";
/// Stable code for a candidate that lost the race against a newer pointer version.
pub const REVISION_CONFLICT: &str = "revision_conflict";

/// What the store reports about a staged revision: which batch ordinals reached it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedRevision {
    pub revision: String,
    pub expected_batches: u32,
    pub staged_ordinals: BTreeSet<u32>,
}

/// The single pointer readers follow for a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub revision: String,
    pub version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Publication {
    Publish { next_version: u64 },
    Incomplete { missing: Vec<u32> },
    Conflict { current_version: u64 },
}

/// A stale candidate is a conflict even when it is also incomplete: it must never replace data.
pub fn decide_publication(
    staged: &StagedRevision,
    expected_version: u64,
    active: &Pointer,
) -> Publication {
    if active.version != expected_version {
        return Publication::Conflict {
            current_version: active.version,
        };
    }
    let missing: Vec<u32> = (0..staged.expected_batches)
        .filter(|ordinal| !staged.staged_ordinals.contains(ordinal))
        .collect();
    if missing.is_empty() {
        Publication::Publish {
            next_version: expected_version.saturating_add(1),
        }
    } else {
        Publication::Incomplete { missing }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reconciliation {
    AlreadyPublished,
    Pending,
}

/// On restart, a job whose revision already holds the pointer must not publish again.
pub fn reconcile(job_revision: &str, active: &Pointer) -> Reconciliation {
    if active.revision == job_revision {
        Reconciliation::AlreadyPublished
    } else {
        Reconciliation::Pending
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChunkRow {
    pub origin_present: bool,
    pub vector: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BatchShape {
    pub ordinal: u32,
    pub rows: Vec<ChunkRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRejection {
    OutOfOrder,
    MissingOrigin,
    DimensionMismatch,
    NonFiniteValue,
}

/// Checks the batch arriving at `expected_ordinal`. Order is checked first, then origin, dimension and values.
pub fn check_batch(
    batch: &BatchShape,
    expected_ordinal: u32,
    dimension: usize,
) -> Result<(), BatchRejection> {
    if batch.ordinal != expected_ordinal {
        return Err(BatchRejection::OutOfOrder);
    }
    for row in &batch.rows {
        if !row.origin_present {
            return Err(BatchRejection::MissingOrigin);
        }
        if row.vector.len() != dimension {
            return Err(BatchRejection::DimensionMismatch);
        }
        if row.vector.iter().any(|value| !value.is_finite()) {
            return Err(BatchRejection::NonFiniteValue);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{collections::BTreeSet, string::ToString, vec};

    fn staged(expected: u32, ordinals: &[u32]) -> StagedRevision {
        StagedRevision {
            revision: "r2".to_string(),
            expected_batches: expected,
            staged_ordinals: ordinals.iter().copied().collect::<BTreeSet<u32>>(),
        }
    }

    fn pointer(revision: &str, version: u64) -> Pointer {
        Pointer {
            revision: revision.to_string(),
            version,
        }
    }

    #[test]
    fn req_base_03_queda_durante_preparacao_mantem_versao_anterior() {
        // The process stopped after staging only batch 0 of 3: the old pointer stays.
        let decision = decide_publication(&staged(3, &[0]), 1, &pointer("r1", 1));
        assert_eq!(
            decision,
            Publication::Incomplete {
                missing: vec![1, 2]
            }
        );
    }

    #[test]
    fn req_base_03_publica_revisao_completa_com_versao_esperada() {
        let decision = decide_publication(&staged(3, &[0, 1, 2]), 1, &pointer("r1", 1));
        assert_eq!(decision, Publication::Publish { next_version: 2 });
    }

    #[test]
    fn req_base_03_escrita_atrasada_nao_substitui_versao_atual() {
        // Another writer already moved the pointer to version 2; this candidate expected 1.
        let decision = decide_publication(&staged(3, &[0, 1, 2]), 1, &pointer("r9", 2));
        assert_eq!(decision, Publication::Conflict { current_version: 2 });
    }

    #[test]
    fn req_base_03_reinicio_reconhece_revisao_publicada_sem_nova_publicacao() {
        assert_eq!(
            reconcile("r2", &pointer("r2", 2)),
            Reconciliation::AlreadyPublished
        );
        assert_eq!(reconcile("r2", &pointer("r1", 1)), Reconciliation::Pending);
    }

    #[test]
    fn req_base_04_rejeita_lote_fora_de_ordem() {
        let batch = BatchShape {
            ordinal: 2,
            rows: vec![row(true, &[0.1, 0.2])],
        };
        assert_eq!(check_batch(&batch, 1, 2), Err(BatchRejection::OutOfOrder));
    }

    #[test]
    fn req_base_04_rejeita_dimensao_incorreta() {
        let batch = BatchShape {
            ordinal: 0,
            rows: vec![row(true, &[0.1, 0.2, 0.3])],
        };
        assert_eq!(
            check_batch(&batch, 0, 2),
            Err(BatchRejection::DimensionMismatch)
        );
    }

    #[test]
    fn req_base_04_rejeita_valor_nao_finito() {
        let batch = BatchShape {
            ordinal: 0,
            rows: vec![row(true, &[0.1, f32::NAN])],
        };
        assert_eq!(
            check_batch(&batch, 0, 2),
            Err(BatchRejection::NonFiniteValue)
        );
    }

    #[test]
    fn req_base_04_bloqueia_origem_indisponivel_sem_inventar_localizador() {
        let batch = BatchShape {
            ordinal: 0,
            rows: vec![row(false, &[0.1, 0.2])],
        };
        assert_eq!(
            check_batch(&batch, 0, 2),
            Err(BatchRejection::MissingOrigin)
        );
    }

    #[test]
    fn req_base_04_aceita_lote_valido_na_ordem_esperada() {
        let batch = BatchShape {
            ordinal: 0,
            rows: vec![row(true, &[0.1, 0.2])],
        };
        assert_eq!(check_batch(&batch, 0, 2), Ok(()));
    }

    fn row(origin_present: bool, vector: &[f32]) -> ChunkRow {
        ChunkRow {
            origin_present,
            vector: vector.to_vec(),
        }
    }
}
