mod angular_check;
mod arithmetic;
mod audio_inspect;
mod dotnet_check;
mod files;
mod host_resources;
mod image_asset;
mod item_batch;
mod media_generate;
mod memory;
mod owned_rust_call;
mod public_capture;
mod python_check;
mod rust_verify;
mod skills;
mod table;
mod table_document;
mod table_join;
mod table_read;
mod tasks;
mod tool_describe;
mod transcript_match;
mod transcription;
pub fn builtins() -> Vec<Box<dyn crate::Tool>> {
    builtins_with_repository(&crate::repository::Engine::default())
}
pub(crate) fn builtins_with_repository(
    persistence: &crate::repository::Engine,
) -> Vec<Box<dyn crate::Tool>> {
    vec![
        Box::new(arithmetic::IntegerArithmetic),
        Box::new(audio_inspect::AudioInspect),
        Box::new(image_asset::ImageAsset),
        Box::new(public_capture::PublicSource("public_capture")),
        Box::new(public_capture::PublicSource("public_media")),
        Box::new(public_capture::CaptureRead(persistence.clone())),
        Box::new(item_batch::ItemBatch(persistence.clone())),
        Box::new(item_batch::ItemExport(persistence.clone())),
        Box::new(transcript_match::TranscriptMatch(persistence.clone())),
        Box::new(transcription::Transcription(false)),
        Box::new(transcription::Transcription(true)),
        Box::new(media_generate::ImageGenerate),
        Box::new(media_generate::AudioGenerate),
        Box::new(table::TableAggregate),
        Box::new(table_join::TableJoin),
        Box::new(table_read::TableReadJson),
        Box::new(table_document::TableDocument),
        Box::new(memory::Append::new(persistence.clone())),
        Box::new(memory::Search),
        Box::new(skills::List),
        Box::new(skills::Read),
        Box::new(tool_describe::Describe),
        Box::new(files::Files),
        Box::new(host_resources::HostResources),
        Box::new(rust_verify::RustVerify),
        Box::new(python_check::PythonCheck),
        Box::new(angular_check::AngularCheck),
        Box::new(dotnet_check::DotnetCheck(false)),
        Box::new(dotnet_check::DotnetCheck(true)),
        Box::new(owned_rust_call::OwnedRustCall),
        Box::new(tasks::TaskTool("destructure_task", persistence.clone())),
        Box::new(tasks::TaskTool("list_capabilities", persistence.clone())),
        Box::new(tasks::TaskTool("discover_models", persistence.clone())),
        Box::new(tasks::TaskTool("execute_task", persistence.clone())),
        Box::new(tasks::TaskTool("get_task_status", persistence.clone())),
        Box::new(tasks::TaskTool("cancel_task", persistence.clone())),
        Box::new(tasks::TaskTool("ingest_sources", persistence.clone())),
        Box::new(tasks::TaskTool("search_knowledge", persistence.clone())),
        Box::new(tasks::TaskTool("inspect_cache", persistence.clone())),
        Box::new(tasks::TaskTool("invalidate_cache", persistence.clone())),
    ]
}

pub use table_read::validate_text as validate_table_text;
/// The async/task service has its own typed intake/catalog. Legacy company
/// prompts keep their established packet budget; native tools/list still shows
/// these tools when the current actor has an explicit grant.
pub fn is_task_capability(name: &str) -> bool {
    matches!(
        name,
        "destructure_task"
            | "list_capabilities"
            | "discover_models"
            | "execute_task"
            | "get_task_status"
            | "cancel_task"
            | "ingest_sources"
            | "search_knowledge"
            | "inspect_cache"
            | "invalidate_cache"
    )
}
