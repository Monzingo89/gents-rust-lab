//! Native ASR derivation records. Matching uses the existing scoped transaction,
//! immutable owner approval and canonical receipts, never a caller-supplied URL.
use crate::{
    repository::{entities::TranscriptionRecord, Engine},
    transcript::Transcript,
    ToolContext,
};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

#[cfg(test)]
mod tests;

pub(crate) fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS mcp_transcriptions_v1(run_id TEXT NOT NULL,actor TEXT NOT NULL,id TEXT NOT NULL,epoch INTEGER NOT NULL,args_sha TEXT NOT NULL,result_sha TEXT NOT NULL,path TEXT NOT NULL,sha256 TEXT NOT NULL,source_path TEXT NOT NULL,source_sha256 TEXT NOT NULL,result_json TEXT NOT NULL,created INTEGER NOT NULL,PRIMARY KEY(run_id,actor,id));CREATE INDEX IF NOT EXISTS mcp_transcription_path_v1 ON mcp_transcriptions_v1(run_id,epoch,path,sha256);")?;
    Ok(())
}

pub(crate) fn validate_window(args: &Value, result: &Value, transcript: &Transcript) -> Result<()> {
    let start = args["start_ms"]
        .as_u64()
        .context("ASR window start missing")?;
    let requested = args["duration_ms"]
        .as_u64()
        .context("ASR duration missing")?;
    let decoded = result["decoded_audio_ms"]
        .as_u64()
        .context("ASR decoded duration missing")?;
    let end = start
        .checked_add(decoded)
        .context("ASR timeline overflow")?;
    ensure!(
        decoded > 0
            && decoded <= requested.saturating_add(20)
            && result["sample_rate"] == 16000
            && result["channels"] == 1
            && result["timestamp_estimates"] == true
            && result["endpoint_tolerance_ms"] == 20
            && !transcript.segments.is_empty()
            && transcript
                .segments
                .iter()
                .all(|s| s.start_ms >= start && s.end_ms <= end),
        "ASR transcript lies outside the actual decoded source window"
    );
    Ok(())
}

pub(crate) fn retain(
    engine: &Engine,
    context: &ToolContext<'_>,
    args: &Value,
    result: &Value,
) -> Result<()> {
    engine
        .repository::<TranscriptionRecord>(context.db)
        .insert(&TranscriptionRecord {
            run_id: context.scope.run.to_string(),
            actor: context.scope.actor.clone(),
            id: result["call_id"]
                .as_str()
                .context("ASR call identity missing")?
                .to_owned(),
            epoch: context.policy.revision as i64,
            args_sha: crate::digest(args.to_string().as_bytes()),
            result_sha: crate::digest(result.to_string().as_bytes()),
            path: args["output"].as_str().unwrap().to_owned(),
            sha256: result["artifact"]["sha256"]
                .as_str()
                .context("ASR artifact hash missing")?
                .to_owned(),
            source_path: args["path"].as_str().unwrap().to_owned(),
            source_sha256: args["expected_sha256"].as_str().unwrap().to_owned(),
            result_json: result.to_string(),
            created: crate::now_ms() as i64,
        })?;
    Ok(())
}

/// Only accessible current-epoch producers participate in selection, before
/// limiting rows. Historical/unshared files retain unverified-file semantics.
pub(crate) fn for_artifact(
    engine: &Engine,
    context: &ToolContext<'_>,
    path: &str,
    sha: &str,
    transcript: &Transcript,
) -> Result<Option<Value>> {
    let grant = context
        .policy
        .grants
        .get(&context.scope.actor)
        .context("consumer grant missing")?;
    let actors = json!(std::iter::once(context.scope.actor.as_str())
        .chain(grant.memory_from.iter().map(String::as_str))
        .collect::<Vec<_>>())
    .to_string();
    let key:Option<(String,String)>=context.db.query_row("SELECT actor,id FROM mcp_transcriptions_v1 WHERE run_id=?1 AND epoch=?2 AND path=?3 AND sha256=?4 AND actor IN (SELECT value FROM json_each(?5)) ORDER BY created DESC,id LIMIT 1",params![context.scope.run.to_string(),context.policy.revision as i64,path,sha,actors],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let Some((actor, id)) = key else {
        return Ok(None);
    };
    let row = engine
        .repository::<TranscriptionRecord>(context.db)
        .require(&(context.scope.run.to_string(), actor, id))?;
    ensure!(
        row.epoch == context.policy.revision as i64
            && crate::digest(row.result_json.as_bytes()) == row.result_sha,
        "retained ASR record integrity failure"
    );
    let result: Value = serde_json::from_str(&row.result_json)?;
    ensure!(
        result["tool"] == "audio_transcribe"
            && result["call_id"] == row.id
            && result["artifact"]["path"] == row.path
            && result["artifact"]["sha256"] == row.sha256
            && result["source_path"] == row.source_path
            && result["source_sha256"] == row.source_sha256
            && result["generated_unverified"] == true
            && result["source_text_accuracy_verified"] == false
            && result["identity_verified"] == false
            && result["model_calls"] == 1
            && result["timestamp_basis"] == "source_media_ms",
        "ASR record detached from its published result"
    );
    let current:bool=context.db.query_row("SELECT EXISTS(SELECT 1 FROM audit WHERE run_id=?1 AND kind='mcp_tool_call' AND json_extract(body,'$.actor')=?2 AND json_extract(body,'$.tool')='audio_transcribe' AND json_extract(body,'$.phase')='worker' AND json_extract(body,'$.status')='completed' AND json_extract(body,'$.policy_revision')=?3 AND json_extract(body,'$.arguments_sha256')=?4 AND json_extract(body,'$.result_sha256')=?5)",params![row.run_id,row.actor,row.epoch,row.args_sha,row.result_sha],|r|r.get(0))?;
    ensure!(current, "canonical ASR result receipt missing");
    let reserved:bool=context.db.query_row("SELECT EXISTS(SELECT 1 FROM inference_attempt_reservations WHERE run_id=?1 AND call_id=?2 AND actor=?3 AND phase='audio_transcribe')",params![row.run_id,row.id,row.actor],|r|r.get(0))?;
    ensure!(reserved, "ASR result reservation missing");
    let intake = crate::service::inference_allowance::approved_intake(
        context.db,
        &context.scope.owner,
        context.scope.run,
    )?
    .context("approved ASR intake missing")?;
    ensure!(
        intake["transcription_profile_sha256"] == result["profile_sha256"]
            && intake["allowed_transcription_models"]
                .as_array()
                .is_some_and(|ids| ids.contains(&result["model_id"]))
            && result["segments"].as_u64() == Some(transcript.segments.len() as u64),
        "ASR result outside frozen model/source scope"
    );
    validate_window(
        &json!({"start_ms":result["start_ms"],"duration_ms":result["requested_duration_ms"]}),
        &result,
        transcript,
    )?;
    let directory = crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
    ensure!(
        crate::digest(&directory.read_bytes_complete(&row.source_path, super::MAX_SOURCE)?)
            == row.source_sha256,
        "ASR source media changed or is missing"
    );
    ensure!(
        crate::digest(&directory.read_bytes_complete(&row.path, crate::transcript::LIMIT)?)
            == row.sha256,
        "ASR transcript changed or is missing"
    );
    let source = if result["source_capture"].is_null() {
        ensure!(
            result["source_provenance_verified"] == false,
            "ASR public-source reference missing"
        );
        None
    } else {
        let parent = &result["source_capture"];
        let capture = crate::public_capture::retained(
            engine,
            context,
            parent["actor"]
                .as_str()
                .context("ASR source actor missing")?,
            parent["capture_id"]
                .as_str()
                .context("ASR source capture missing")?,
        )?;
        let published: Value = serde_json::from_str(&capture.result_json)?;
        ensure!(
            result["source_provenance_verified"] == true
                && capture.tool == "public_media"
                && published["kind"] == "media_download"
                && capture.path == row.source_path
                && capture.sha256 == row.source_sha256
                && parent["result_sha256"] == capture.result_sha,
            "ASR public source binding changed"
        );
        Some(
            json!({"actor":capture.actor,"capture_id":capture.id,"url":published["url"],"sha256":capture.sha256,"result_sha256":capture.result_sha}),
        )
    };
    Ok(Some(
        json!({"kind":"local_asr","native_binding_verified":true,"actor":row.actor,"call_id":row.id,"arguments_sha256":row.args_sha,"result_sha256":row.result_sha,
        "model_id":result["model_id"],"model_sha256":result["model_sha256"],"profile_sha256":result["profile_sha256"],
        "media_path":row.source_path,"media_sha256":row.source_sha256,"start_ms":result["start_ms"],"requested_duration_ms":result["requested_duration_ms"],"decoded_audio_ms":result["decoded_audio_ms"],
        "timestamp_basis":"source_media_ms","timestamp_estimates":true,"source_provenance_verified":source.is_some(),"source_capture":source,"source_text_accuracy_verified":false,"identity_verified":false,"generated_unverified":true,"caption_video_alignment_verified":false}),
    ))
}
