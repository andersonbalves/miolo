//! LanceDB adapter for staged revisions and the active pointer. Readers follow only the pointer.
use futures::TryStreamExt;
use lancedb::{
    Connection, Table,
    arrow::{
        arrow_array::{
            Array, ListArray, RecordBatch, RecordBatchIterator, RecordBatchReader, StringArray,
            UInt32Array, UInt64Array, types::Float32Type,
        },
        arrow_schema::{DataType, Field, Schema},
    },
    connect,
    query::{ExecutableQuery, QueryBase},
};
use miolo_domain::indexing::decisions::publication::{BatchShape, ChunkRow, Pointer};
use std::{collections::BTreeMap, fmt::Display, path::Path, sync::Arc};

const CHUNKS_TABLE: &str = "chunks";
const POINTERS_TABLE: &str = "pointers";

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    /// The pointer no longer has the expected version. The current version is returned.
    Conflict {
        current_version: u64,
    },
    UnknownDocument,
    InvalidIdentifier,
    Infrastructure(String),
}

/// A chunk written to a staged revision. `origin` is `None` when the source is unknown.
#[derive(Clone, Debug, PartialEq)]
pub struct StagedChunk {
    pub chunk_id: String,
    pub origin: Option<String>,
    pub vector: Vec<f32>,
}

pub struct PublicationStore {
    runtime: tokio::runtime::Runtime,
    chunks: Table,
    pointers: Table,
}

fn infra(error: impl Display) -> StoreError {
    StoreError::Infrastructure(error.to_string())
}

/// Identifiers reach SQL filters, so only a conservative alphabet is accepted.
fn safe_id(value: &str) -> Result<&str, StoreError> {
    let valid = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if valid {
        Ok(value)
    } else {
        Err(StoreError::InvalidIdentifier)
    }
}

fn chunks_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("document", DataType::Utf8, false),
        Field::new("revision", DataType::Utf8, false),
        Field::new("ordinal", DataType::UInt32, false),
        Field::new("chunk_id", DataType::Utf8, false),
        Field::new("origin", DataType::Utf8, true),
        Field::new(
            "vector",
            DataType::List(Arc::new(Field::new("item", DataType::Float32, true))),
            false,
        ),
    ]))
}

fn pointers_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("document", DataType::Utf8, false),
        Field::new("revision", DataType::Utf8, false),
        Field::new("version", DataType::UInt64, false),
    ]))
}

fn reader(batch: RecordBatch) -> Box<dyn RecordBatchReader + Send> {
    let schema = batch.schema();
    Box::new(RecordBatchIterator::new(vec![Ok(batch)], schema))
}

fn column<'a, T: 'static>(batch: &'a RecordBatch, name: &str) -> Result<&'a T, StoreError> {
    batch
        .column_by_name(name)
        .and_then(|array| array.as_any().downcast_ref::<T>())
        .ok_or_else(|| infra(format!("unexpected column {name}")))
}

impl PublicationStore {
    /// Opens or creates both tables under `path`. Nothing is published by opening.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let uri = path.to_str().ok_or(StoreError::InvalidIdentifier)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(infra)?;
        let (chunks, pointers) = runtime
            .block_on(async {
                let db: Connection = connect(uri).execute().await?;
                let names = db.table_names().execute().await?;
                if !names.iter().any(|name| name == CHUNKS_TABLE) {
                    db.create_empty_table(CHUNKS_TABLE, chunks_schema())
                        .execute()
                        .await?;
                }
                if !names.iter().any(|name| name == POINTERS_TABLE) {
                    db.create_empty_table(POINTERS_TABLE, pointers_schema())
                        .execute()
                        .await?;
                }
                let chunks = db.open_table(CHUNKS_TABLE).execute().await?;
                let pointers = db.open_table(POINTERS_TABLE).execute().await?;
                Ok::<_, lancedb::Error>((chunks, pointers))
            })
            .map_err(infra)?;
        Ok(Self {
            runtime,
            chunks,
            pointers,
        })
    }

    /// Creates the pointer at version 0 with no revision. An existing pointer is left untouched.
    pub fn ensure_document(&self, document: &str) -> Result<(), StoreError> {
        safe_id(document)?;
        let batch = RecordBatch::try_new(
            pointers_schema(),
            vec![
                Arc::new(StringArray::from(vec![document])),
                Arc::new(StringArray::from(vec![""])),
                Arc::new(UInt64Array::from(vec![0_u64])),
            ],
        )
        .map_err(infra)?;
        let mut merge = self.pointers.merge_insert(&["document"]);
        merge.when_not_matched_insert_all();
        self.runtime
            .block_on(merge.execute(reader(batch)))
            .map_err(infra)?;
        Ok(())
    }

    /// Writes one batch under its revision. Repeating a write does not duplicate a chunk.
    pub fn stage_batch(
        &self,
        document: &str,
        revision: &str,
        ordinal: u32,
        chunks: &[StagedChunk],
    ) -> Result<(), StoreError> {
        safe_id(document)?;
        safe_id(revision)?;
        let count = chunks.len();
        let vectors = ListArray::from_iter_primitive::<Float32Type, _, _>(
            chunks
                .iter()
                .map(|chunk| Some(chunk.vector.iter().map(|value| Some(*value)))),
        );
        let batch = RecordBatch::try_new(
            chunks_schema(),
            vec![
                Arc::new(StringArray::from(vec![document; count])),
                Arc::new(StringArray::from(vec![revision; count])),
                Arc::new(UInt32Array::from(vec![ordinal; count])),
                Arc::new(StringArray::from(
                    chunks
                        .iter()
                        .map(|chunk| chunk.chunk_id.as_str())
                        .collect::<Vec<_>>(),
                )),
                Arc::new(StringArray::from(
                    chunks
                        .iter()
                        .map(|chunk| chunk.origin.as_deref())
                        .collect::<Vec<_>>(),
                )),
                Arc::new(vectors),
            ],
        )
        .map_err(infra)?;
        let mut merge = self.chunks.merge_insert(&["revision", "chunk_id"]);
        merge.when_not_matched_insert_all();
        self.runtime
            .block_on(merge.execute(reader(batch)))
            .map_err(infra)?;
        Ok(())
    }

    /// Reads the batches of a staged revision, one per ordinal, ordered by ordinal.
    pub fn read_staged(&self, revision: &str) -> Result<Vec<BatchShape>, StoreError> {
        safe_id(revision)?;
        let batches = self.query(&self.chunks, &format!("revision = '{revision}'"))?;
        let mut grouped: BTreeMap<u32, Vec<ChunkRow>> = BTreeMap::new();
        for batch in &batches {
            let ordinals = column::<UInt32Array>(batch, "ordinal")?;
            let origins = column::<StringArray>(batch, "origin")?;
            let vectors = column::<ListArray>(batch, "vector")?;
            for row in 0..batch.num_rows() {
                let vector = vectors.value(row);
                let values = vector
                    .as_any()
                    .downcast_ref::<lancedb::arrow::arrow_array::Float32Array>()
                    .ok_or_else(|| infra("unexpected vector type"))?;
                grouped
                    .entry(ordinals.value(row))
                    .or_default()
                    .push(ChunkRow {
                        origin_present: origins.is_valid(row),
                        vector: values.values().to_vec(),
                    });
            }
        }
        Ok(grouped
            .into_iter()
            .map(|(ordinal, rows)| BatchShape { ordinal, rows })
            .collect())
    }

    /// The pointer readers see for a document.
    pub fn active(&self, document: &str) -> Result<Pointer, StoreError> {
        safe_id(document)?;
        let batches = self.query(&self.pointers, &format!("document = '{document}'"))?;
        for batch in &batches {
            let revisions = column::<StringArray>(batch, "revision")?;
            let versions = column::<UInt64Array>(batch, "version")?;
            if batch.num_rows() > 0 {
                return Ok(Pointer {
                    revision: revisions.value(0).to_string(),
                    version: versions.value(0),
                });
            }
        }
        Err(StoreError::UnknownDocument)
    }

    /// Moves the pointer to `revision` only if it still has `expected_version`.
    /// Returns the new version. Otherwise the pointer is unchanged and the current version is reported.
    pub fn publish(
        &self,
        document: &str,
        revision: &str,
        expected_version: u64,
    ) -> Result<u64, StoreError> {
        safe_id(document)?;
        safe_id(revision)?;
        let next_version = expected_version.saturating_add(1);
        let batch = RecordBatch::try_new(
            pointers_schema(),
            vec![
                Arc::new(StringArray::from(vec![document])),
                Arc::new(StringArray::from(vec![revision])),
                Arc::new(UInt64Array::from(vec![next_version])),
            ],
        )
        .map_err(infra)?;
        let mut merge = self.pointers.merge_insert(&["document"]);
        merge.when_matched_update_all(Some(format!("target.version = {expected_version}")));
        let result = self
            .runtime
            .block_on(merge.execute(reader(batch)))
            .map_err(infra)?;
        if result.num_updated_rows == 0 {
            let current_version = self.active(document)?.version;
            return Err(StoreError::Conflict { current_version });
        }
        Ok(next_version)
    }

    /// Chunk identifiers of the revision the pointer names. Staged data stays invisible.
    pub fn visible_chunk_ids(&self, document: &str) -> Result<Vec<String>, StoreError> {
        let pointer = self.active(document)?;
        let batches = self.query(
            &self.chunks,
            &format!(
                "document = '{document}' AND revision = '{}'",
                pointer.revision
            ),
        )?;
        let mut ids = Vec::new();
        for batch in &batches {
            let chunk_ids = column::<StringArray>(batch, "chunk_id")?;
            ids.extend((0..batch.num_rows()).map(|row| chunk_ids.value(row).to_string()));
        }
        ids.sort();
        Ok(ids)
    }

    fn query(&self, table: &Table, filter: &str) -> Result<Vec<RecordBatch>, StoreError> {
        self.runtime
            .block_on(async {
                let stream = table.query().only_if(filter).execute().await?;
                stream.try_collect::<Vec<RecordBatch>>().await
            })
            .map_err(infra)
    }
}
