//! Real LanceDB in isolated directories. A simulated crash is a dropped store reopened from disk.
use miolo_domain::indexing::decisions::publication::{ChunkRow, Pointer};
use miolo_infrastructure::indexing::publication_store::{
    PublicationStore, StagedChunk, StoreError,
};
use std::{fmt::Debug, fs, path::PathBuf};

/// Each test owns a fresh directory; nothing is shared between runs.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("miolo-publication-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// A failed step in the proof must stop the test, never pass silently.
fn must<T, E: Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => unreachable!("expected Ok, got {error:?}"),
    }
}

fn chunk(id: &str, origin: Option<&str>, vector: &[f32]) -> StagedChunk {
    StagedChunk {
        chunk_id: id.to_string(),
        origin: origin.map(str::to_string),
        vector: vector.to_vec(),
    }
}

fn stage_revision(store: &PublicationStore, revision: &str, batches: u32) {
    for ordinal in 0..batches {
        let id = format!("{revision}-{ordinal}");
        must(store.stage_batch(
            "manual",
            revision,
            ordinal,
            &[chunk(&id, Some("manual.md#1"), &[0.1, 0.2])],
        ));
    }
}

#[test]
fn req_base_03_queda_durante_preparacao_mantem_versao_anterior_apos_reinicio() {
    let dir = scratch("preparacao");
    let store = must(PublicationStore::open(&dir));
    must(store.ensure_document("manual"));
    stage_revision(&store, "r1", 2);
    assert_eq!(must(store.publish("manual", "r1", 0)), 1);

    // The process stopped after staging only batch 0 of the next revision.
    must(store.stage_batch(
        "manual",
        "r2",
        0,
        &[chunk("r2-0", Some("manual.md#1"), &[0.3, 0.4])],
    ));
    drop(store);

    let reopened = must(PublicationStore::open(&dir));
    assert_eq!(
        must(reopened.active("manual")),
        Pointer {
            revision: "r1".into(),
            version: 1
        }
    );
    assert_eq!(
        must(reopened.visible_chunk_ids("manual")),
        vec!["r1-0".to_string(), "r1-1".to_string()]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn req_base_03_troca_em_armazenamento_real_expoe_so_a_revisao_nova_apos_reinicio() {
    let dir = scratch("troca");
    let store = must(PublicationStore::open(&dir));
    must(store.ensure_document("manual"));
    stage_revision(&store, "r1", 2);
    assert_eq!(must(store.publish("manual", "r1", 0)), 1);
    stage_revision(&store, "r2", 3);
    assert_eq!(must(store.publish("manual", "r2", 1)), 2);
    drop(store);

    let reopened = must(PublicationStore::open(&dir));
    let pointer = must(reopened.active("manual"));
    assert_eq!((pointer.revision.as_str(), pointer.version), ("r2", 2));
    let visible = must(reopened.visible_chunk_ids("manual"));
    assert_eq!(visible.len(), 3);
    assert!(visible.iter().all(|id| id.starts_with("r2-")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn req_base_03_escrita_atrasada_nao_substitui_a_versao_atual() {
    let dir = scratch("atrasada");
    let store = must(PublicationStore::open(&dir));
    must(store.ensure_document("manual"));
    stage_revision(&store, "r1", 1);
    assert_eq!(must(store.publish("manual", "r1", 0)), 1);
    stage_revision(&store, "r2", 1);
    assert_eq!(must(store.publish("manual", "r2", 1)), 2);

    // A stale candidate still expects version 1; the pointer must not move back.
    stage_revision(&store, "r3", 1);
    assert_eq!(
        store.publish("manual", "r3", 1),
        Err(StoreError::Conflict { current_version: 2 })
    );
    assert_eq!(must(store.active("manual")).revision, "r2");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn req_base_03_repeticao_da_mesma_escrita_nao_duplica_evidencia() {
    let dir = scratch("repeticao");
    let store = must(PublicationStore::open(&dir));
    let same = [chunk("r1-0", Some("manual.md#1"), &[0.1, 0.2])];
    must(store.stage_batch("manual", "r1", 0, &same));
    must(store.stage_batch("manual", "r1", 0, &same));
    let staged = must(store.read_staged("r1"));
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].rows.len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn req_base_04_lote_lido_do_armazenamento_preserva_origem_e_vetor() {
    let dir = scratch("lote-lido");
    let store = must(PublicationStore::open(&dir));
    must(store.stage_batch(
        "manual",
        "r1",
        0,
        &[
            chunk("a", Some("manual.md#1"), &[0.1, 0.2]),
            chunk("b", None, &[0.5]),
        ],
    ));
    let staged = must(store.read_staged("r1"));
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].ordinal, 0);
    assert_eq!(
        staged[0].rows,
        vec![
            ChunkRow {
                origin_present: true,
                vector: vec![0.1, 0.2]
            },
            ChunkRow {
                origin_present: false,
                vector: vec![0.5]
            },
        ]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn req_base_03_identificador_com_sql_e_recusado_antes_de_consultar() {
    let dir = scratch("sql");
    let store = must(PublicationStore::open(&dir));
    assert_eq!(
        store.active("x' OR '1'='1").err(),
        Some(StoreError::InvalidIdentifier)
    );
    let _ = fs::remove_dir_all(&dir);
}
