//! Deterministic candidate ranking. Similar words never establish equal identity.
#[cfg(test)]
use crate::transcript::Segment;
use crate::transcript::Transcript;
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    repository::Engine,
    Tool, ToolContext,
};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub struct TranscriptMatch(pub Engine);
struct Terms {
    words: BTreeSet<String>,
    grams: BTreeSet<[char; 3]>,
}
impl Terms {
    fn new(text: &str) -> Self {
        let normalized = text
            .chars()
            .flat_map(char::to_lowercase)
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect::<String>();
        let words = normalized.split_whitespace().map(str::to_owned).collect();
        let characters = normalized
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .collect::<Vec<_>>();
        let grams = characters
            .windows(3)
            .map(|chars| [chars[0], chars[1], chars[2]])
            .collect();
        Self { words, grams }
    }
    fn score(&self, other: &Self) -> u32 {
        let coverage = (7000 * self.words.intersection(&other.words).count())
            .checked_div(self.words.len())
            .unwrap_or(0);
        let fuzzy = (6000 * self.grams.intersection(&other.grams).count())
            .checked_div(self.grams.len() + other.grams.len())
            .unwrap_or(0);
        (coverage + fuzzy) as u32
    }
}
#[derive(Serialize)]
struct Lead {
    start_ms: u64,
    end_ms: u64,
    score_basis_points: u32,
    excerpt: String,
    excerpt_truncated: bool,
    identity_verified: bool,
}
fn distinct(mut candidates: Vec<Lead>, limit: usize) -> Vec<Lead> {
    candidates.sort_by_key(|lead| {
        (
            std::cmp::Reverse(lead.score_basis_points),
            lead.start_ms,
            lead.end_ms,
        )
    });
    let mut matches = Vec::<Lead>::new();
    for candidate in candidates {
        if matches
            .iter()
            .any(|old| candidate.start_ms < old.end_ms && candidate.end_ms > old.start_ms)
        {
            continue;
        }
        matches.push(candidate);
        if matches.len() == limit {
            break;
        }
    }
    matches
}
fn rank(query: &str, transcript: &Transcript, window: u64, limit: usize) -> Vec<Lead> {
    let query = Terms::new(query);
    let mut candidates = Vec::new();
    for start in 0..transcript.segments.len() {
        let first = &transcript.segments[start];
        let mut text = String::new();
        let mut end = first.end_ms;
        for segment in transcript.segments.iter().skip(start).take(8) {
            let next_end = end.max(segment.end_ms);
            if next_end.saturating_sub(first.start_ms) > window && !text.is_empty() {
                break;
            }
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&segment.text);
            end = next_end;
            let score = query.score(&Terms::new(&text));
            if score > 0 {
                candidates.push(Lead {
                    start_ms: first.start_ms,
                    end_ms: end,
                    score_basis_points: score,
                    excerpt: text.chars().take(512).collect(),
                    excerpt_truncated: text.chars().count() > 512,
                    identity_verified: false,
                });
            }
        }
        if candidates.len() > 256 {
            candidates = distinct(candidates, 64);
        }
    }
    distinct(candidates, limit)
}
impl Tool for TranscriptMatch {
    fn source(&self) -> &'static str {
        file!()
    }
    fn name(&self) -> &'static str {
        "transcript_match"
    }
    fn description(&self) -> &'static str {
        "Rank pinned transcript JSON against a scoped inventory row using token coverage and character-trigram similarity. JSON is {segments:[{start_ms,end_ms,text}]}. Native caption/ASR lineage is revalidated separately from text accuracy; ASR times are absolute source-media estimates. Optional fields affect ranking only; every supplied attribute remains required for identity review. Returns bounded timestamp/excerpt leads, never identity approval, proven speech accuracy, search completeness or model inference. Product agnostic."
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        true
    }
    fn file_input_fields(&self) -> &'static [&'static str] {
        &["path"]
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        let batch = crate::item_research::load(context, &self.0, &args, true)?;
        let item = crate::item_research::item(
            context,
            &self.0,
            &batch,
            args["row_index"].as_i64().context("item index required")?,
        )?;
        let values: Value = serde_json::from_str(&item.data_json)?;
        let values = values.as_object().context("invalid item attributes")?;
        let fields = if let Some(fields) = args["fields"].as_array() {
            fields
                .iter()
                .map(|field| field.as_str().context("text field required"))
                .collect::<Result<Vec<_>>>()?
        } else {
            values.keys().map(String::as_str).collect()
        };
        ensure!(
            fields.iter().all(|field| values.contains_key(*field)),
            "unknown ranking field"
        );
        let query = fields
            .iter()
            .filter_map(|field| {
                let value = &values[*field];
                if value.is_null() {
                    None
                } else {
                    Some(
                        value
                            .as_str()
                            .map_or_else(|| value.to_string(), str::to_owned),
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        ensure!(
            !Terms::new(&query).words.is_empty() && query.len() <= 8000,
            "nonempty bounded ranking values required"
        );
        let directory =
            crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
        let path = args["path"].as_str().context("transcript path required")?;
        let bytes = directory.read_bytes_complete(path, 1024 * 1024)?;
        let sha = crate::digest(&bytes);
        ensure!(args["expected_sha256"] == sha, "transcript source changed");
        let transcript = Transcript::from_json(&bytes)?;
        let provenance =
            crate::public_capture::for_artifact(&self.0, context, path, &sha, "public_media")?
                .filter(|capture| {
                    serde_json::from_str::<Value>(&capture.result_json)
                        .is_ok_and(|value| value["kind"] == "captions")
                });
        let asr =
            crate::transcription::lineage::for_artifact(&self.0, context, path, &sha, &transcript)?;
        let native = provenance.is_some() || asr.is_some();
        let lineage = asr.unwrap_or_else(||if let Some(capture)=&provenance {
            json!({"kind":"public_captions","native_binding_verified":true,"actor":capture.actor,"capture_id":capture.id,"timestamp_basis":"caption_timeline_ms","source_text_accuracy_verified":false,"caption_video_alignment_verified":false,"identity_verified":false})
        } else {json!({"kind":"unverified_file","native_binding_verified":false,"timestamp_basis":"supplied_transcript_ms_unverified","source_text_accuracy_verified":false,"identity_verified":false})});
        let matches = rank(
            &query,
            &transcript,
            args["window_ms"].as_u64().unwrap_or(30000),
            args["limit"].as_u64().unwrap_or(5) as usize,
        );
        let result = json!({"batch":batch.id,"creator":batch.creator,"row_index":item.row_index,"item_id":item.item_id,
            "inventory_sha256":batch.sha256,"transcript_path":path,"transcript_sha256":sha,"ranking_fields":fields,
            "matches":matches,"algorithm":"token coverage 70 percent plus character-trigram Dice 30 percent; overlapping windows are deduplicated",
            "all_supplied_attributes_still_required":true,"identity_verified":false,"transcript_provenance_verified":provenance.is_some(),"transcript_capture":provenance.map(|capture|json!({"actor":capture.actor,"capture_id":capture.id})),"search_exhausted":false,
            "transcript_native_lineage_verified":native,"transcript_lineage":lineage,"source_text_accuracy_verified":false,
            "untrusted_content":true,"model_calls":0,"provider_cost_usd":0});
        ensure!(
            result.to_string().len() <= 14000,
            "transcript lead packet exceeds budget; reduce limit"
        );
        crate::safety::require_persistable(&result.to_string())?;
        let receipt = crate::service::rpc::native_receipt(
            context.scope,
            self.name(),
            &crate::digest(args.to_string().as_bytes()),
            &result,
            context.policy.revision,
            false,
        )?;
        crate::service::rpc::check_tool_frame(&json!({"value":result,"receipt":receipt}))?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fuzzy_names_and_timestamps_are_leads_without_identity_authority() {
        let transcript = Transcript {
            segments: vec![
                Segment {
                    start_ms: 0,
                    end_ms: 1000,
                    text: "unrelated introduction".into(),
                },
                Segment {
                    start_ms: 10000,
                    end_ms: 12000,
                    text: "Jordan Smit".into(),
                },
                Segment {
                    start_ms: 12000,
                    end_ms: 15000,
                    text: "blue finish number 12 of 25".into(),
                },
                Segment {
                    start_ms: 60000,
                    end_ms: 62000,
                    text: "other item".into(),
                },
            ],
        };
        let found = rank("Jordan Smith blue 11/25", &transcript, 30000, 5);
        assert!(!found.is_empty());
        assert_eq!(found[0].start_ms, 10000);
        assert!(!found[0].identity_verified);
        assert!(found[0].score_basis_points < 10000);
        assert!(rank(
            "totally absent query",
            &Transcript { segments: vec![] },
            30000,
            5
        )
        .is_empty());
    }
    #[test]
    fn ranking_has_no_product_specific_identifiers() {
        let query = Terms::new("OMEGA 00042 silver");
        assert_eq!(query.score(&Terms::new("omega 00042 silver")), 10000);
        assert!(query.score(&Terms::new("omega 00043 silver")) < 10000);
        assert!(query.score(&Terms::new("omeg 00042 silver")) > 0);
    }
}
