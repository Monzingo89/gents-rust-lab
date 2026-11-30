//! Trusted typed storage mappings only. Domain authorization, hashing,
//! serialization and acceptance remain in their existing workflow owners.
use super::{Deletable, Keyed, Mapping, Replace, Upsert};
use rusqlite::{Row, ToSql};

// Compile-time typed field lists eliminate repeated parameter/row boilerplate.
// This is not an input-driven schema or an entity dispatch registry.
macro_rules! entity {
    ($name:ident,$table:literal,{$($field:ident:$ty:ty),+ $(,)?}) => {
        #[derive(Clone,Debug,PartialEq)]
        pub struct $name {$(pub $field:$ty),+}
        impl Mapping for $name {
            type Input=Self;type Record=Self;
            const TABLE:&'static str=$table;
            const COLUMNS:&'static [&'static str]=&[$(stringify!($field)),+];
            const RETURNING:&'static [&'static str]=Self::COLUMNS;
            fn values(input:&Self)->Vec<&dyn ToSql>{vec![$(&input.$field),+]}
            fn decode(row:&Row<'_>)->rusqlite::Result<Self>{Ok(Self{$($field:row.get(stringify!($field))?),+})}
        }
    }
}
entity!(BindingSource,"mcp_binding_sources_v1",{
    run_id:String,policy_revision:i64,path:String,actor:String,tool:String,
    arguments_sha256:String,result_sha256:String,pointer:String,value_json:String,value_sha256:String,created:i64
});
impl Upsert for BindingSource {
    const CONFLICT: &'static [&'static str] = &["run_id", "policy_revision", "path"];
    const UPDATE: &'static [&'static str] = &[
        "arguments_sha256",
        "result_sha256",
        "value_json",
        "value_sha256",
        "created",
    ];
}
entity!(BindingArtifact,"mcp_binding_artifacts_v1",{
    run_id:String,policy_revision:i64,path:String,actor:String,op:String,
    arguments_sha256:String,result_sha256:String,artifact_sha256:String,created:i64
});
impl Upsert for BindingArtifact {
    const CONFLICT: &'static [&'static str] = &["run_id", "policy_revision", "path", "op"];
    const UPDATE: &'static [&'static str] = &[
        "arguments_sha256",
        "result_sha256",
        "artifact_sha256",
        "created",
    ];
}
entity!(TaskSource,"task_sources_v1",{tenant:String,subject:String,id:String,body:String,sha256:String});
impl Upsert for TaskSource {
    const CONFLICT: &'static [&'static str] = &["tenant", "subject", "id"];
    const UPDATE: &'static [&'static str] = &["body", "sha256"];
}
impl Keyed for TaskSource {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["tenant", "subject", "id"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
impl Deletable for TaskSource {}

#[derive(Debug)]
pub struct NewAudit {
    pub run_id: String,
    pub kind: String,
    pub body: String,
    pub created: i64,
}
pub struct AuditEntry;
impl Mapping for AuditEntry {
    type Input = NewAudit;
    type Record = i64;
    const TABLE: &'static str = "audit";
    const COLUMNS: &'static [&'static str] = &["run_id", "kind", "body", "created"];
    const RETURNING: &'static [&'static str] = &["rowid"];
    fn values(input: &NewAudit) -> Vec<&dyn ToSql> {
        vec![&input.run_id, &input.kind, &input.body, &input.created]
    }
    fn decode(row: &Row<'_>) -> rusqlite::Result<i64> {
        row.get(0)
    }
}
impl Keyed for BindingSource {
    type Key = (String, i64, String);
    const KEY: &'static [&'static str] = Self::CONFLICT;
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
impl Keyed for BindingArtifact {
    type Key = (String, i64, String, String);
    const KEY: &'static [&'static str] = Self::CONFLICT;
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2, &key.3]
    }
}
entity!(PythonCustody,"python_source_custody",{
    run_id:String,actor:String,policy_revision:i64,path:String,source_sha256:String,operation:String,offset_bytes:i64,arguments:String,result:String
});
impl Upsert for PythonCustody {
    const CONFLICT: &'static [&'static str] = &[
        "run_id",
        "actor",
        "policy_revision",
        "path",
        "source_sha256",
        "operation",
        "offset_bytes",
    ];
    const UPDATE: &'static [&'static str] = &["arguments", "result"];
}
entity!(RustReadback,"rust_source_readbacks",{
    run_id:String,policy_revision:i64,actor:String,path:Option<String>,source_sha256:Option<String>,arguments_sha256:String,result_sha256:String
});
impl Upsert for RustReadback {
    const CONFLICT: &'static [&'static str] = &["run_id", "policy_revision", "actor", "path"];
    const UPDATE: &'static [&'static str] = &["source_sha256", "arguments_sha256", "result_sha256"];
}
entity!(NativeWorkerLease,"task_native_worker_v1",{singleton:i64,body:String});
impl Upsert for NativeWorkerLease {
    const CONFLICT: &'static [&'static str] = &["singleton"];
    const UPDATE: &'static [&'static str] = &["body"];
}
impl Keyed for NativeWorkerLease {
    type Key = i64;
    const KEY: &'static [&'static str] = &["singleton"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![key]
    }
}
entity!(MemoryRecord,"mcp_memory",{
    id:String,run_id:String,agent:String,phase:String,kind:String,body:String,sha256:String,source_refs:String,policy_revision:i64,created:i64
});

entity!(TaskChunk,"task_chunks_v1",{tenant:String,subject:String,source:String,snapshot:String,start:i64,end:i64,terms:String});
entity!(TaskRecord,"task_records_v1",{tenant:String,subject:String,id:String,request:String,result:String,created:i64});
impl Keyed for TaskRecord {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["tenant", "subject", "id"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
entity!(RetrievalCache,"task_retrieval_cache_v1",{tenant:String,subject:String,key:String,body:String,sha256:String,expires:i64});
impl Replace for RetrievalCache {}
entity!(TaskAnswer,"task_answers_v1",{tenant:String,subject:String,key:String,body:String,sha256:String,created:i64,expires:i64});
impl Replace for TaskAnswer {}
impl Keyed for TaskAnswer {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["tenant", "subject", "key"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
entity!(Embedding,"task_embeddings_v1",{tenant:String,subject:String,identity:String,content_sha:String,body:String,created:i64});
impl Replace for Embedding {}
impl Keyed for Embedding {
    type Key = (String, String, String, String);
    const KEY: &'static [&'static str] = &["tenant", "subject", "identity", "content_sha"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2, &key.3]
    }
}
entity!(SemanticEntry,"task_semantic_v1",{tenant:String,subject:String,scope:String,alias:String,body:String,sha256:String,expires:i64});
impl Replace for SemanticEntry {}

entity!(ItemBatch,"mcp_item_batches_v1",{
    run_id:String,creator:String,id:String,epoch:i64,path:String,sha256:String,
    sheet:Option<String>,columns_json:String,definition_sha:String,state:String,created:i64
});
impl Keyed for ItemBatch {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["run_id", "creator", "id"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
entity!(ItemRow,"mcp_item_rows_v1",{
    run_id:String,creator:String,batch:String,row_index:i64,item_id:String,
    data_json:String,data_sha:String,state:String,lease_actor:Option<String>,
    lease_token:Option<String>,version:i64
});
impl Keyed for ItemRow {
    type Key = (String, String, String, i64);
    const KEY: &'static [&'static str] = &["run_id", "creator", "batch", "row_index"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2, &key.3]
    }
}
entity!(ItemObservation,"mcp_item_observations_v1",{
    run_id:String,creator:String,batch:String,row_index:i64,token:String,actor:String,
    epoch:i64,version:i64,request_sha:String,record_json:String,record_sha:String,created:i64
});
impl Keyed for ItemObservation {
    type Key = (String, String, String, String);
    const KEY: &'static [&'static str] = &["run_id", "creator", "batch", "token"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2, &key.3]
    }
}

entity!(PublicCapture,"mcp_public_captures_v1",{
    run_id:String,actor:String,id:String,epoch:i64,tool:String,args_sha:String,result_sha:String,
    path:String,sha256:String,metadata_json:String,metadata_sha:String,result_json:String,created:i64
});
impl Keyed for PublicCapture {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["run_id", "actor", "id"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
entity!(TranscriptionRecord,"mcp_transcriptions_v1",{
    run_id:String,actor:String,id:String,epoch:i64,args_sha:String,result_sha:String,
    path:String,sha256:String,source_path:String,source_sha256:String,result_json:String,created:i64
});
impl Keyed for TranscriptionRecord {
    type Key = (String, String, String);
    const KEY: &'static [&'static str] = &["run_id", "actor", "id"];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql> {
        vec![&key.0, &key.1, &key.2]
    }
}
