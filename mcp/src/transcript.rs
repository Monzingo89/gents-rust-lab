//! Bounded timestamped source text. Similarity never grants identity authority.
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const LIMIT: usize = 1024 * 1024;
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Transcript {
    pub segments: Vec<Segment>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}
impl Transcript {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.segments.len() <= 10000,
            "transcript segment budget exceeded"
        );
        let mut previous = 0;
        for segment in &self.segments {
            ensure!(
                segment.start_ms >= previous
                    && segment.end_ms > segment.start_ms
                    && segment.end_ms <= 86400000
                    && segment.end_ms - segment.start_ms <= 300000
                    && !segment.text.trim().is_empty()
                    && segment.text.len() <= 2048,
                "invalid bounded timestamped segment"
            );
            previous = segment.start_ms;
        }
        Ok(())
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= LIMIT, "transcript byte budget exceeded");
        let value: Self = serde_json::from_slice(bytes)?;
        value.validate()?;
        Ok(value)
    }
    pub fn captions(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= LIMIT, "caption byte budget exceeded");
        let text = std::str::from_utf8(bytes)?
            .trim_start_matches('\u{feff}')
            .trim();
        let segments = if text.starts_with('{') {
            json3(text)?
        } else if text.starts_with('<') {
            xml(text)?
        } else {
            cues(text)?
        };
        let value = Self { segments };
        ensure!(
            !value.segments.is_empty(),
            "no timestamped caption text available"
        );
        value.validate()?;
        ensure!(
            serde_json::to_vec(&value)?.len() <= LIMIT,
            "normalized transcript byte budget exceeded"
        );
        Ok(value)
    }
}
fn clean(text: &str) -> String {
    let mut content = String::new();
    let mut remaining = text;
    while let Some(start) = remaining.find('<') {
        content.push_str(&remaining[..start]);
        remaining = &remaining[start..];
        if let Some(end) = remaining.find('>') {
            let tag = remaining[1..end]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_start_matches('/');
            let name = tag.split('.').next().unwrap_or("");
            if matches!(name, "v" | "c" | "b" | "i" | "u" | "ruby" | "rt")
                || (tag.contains(':')
                    && tag
                        .bytes()
                        .all(|ch| ch.is_ascii_digit() || ch == b':' || ch == b'.'))
            {
                remaining = &remaining[end + 1..];
                continue;
            }
        }
        content.push('<');
        remaining = &remaining[1..];
    }
    content.push_str(remaining);
    let content = content.replace("&nbsp;", " ");
    let content = quick_xml::escape::unescape(&content).unwrap_or_else(|_| content.clone().into());
    content.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn decimal_ms(text: &str) -> Result<u64> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    ensure!(
        !whole.is_empty()
            && whole.bytes().all(|b| b.is_ascii_digit())
            && fraction.len() <= 9
            && fraction.bytes().all(|b| b.is_ascii_digit()),
        "invalid caption decimal timestamp"
    );
    let seconds: u64 = whole.parse()?;
    ensure!(seconds <= 86400, "caption timestamp exceeds day bound");
    let millis: u64 = format!("{fraction:0<3}")
        .chars()
        .take(3)
        .collect::<String>()
        .parse()?;
    Ok(seconds * 1000 + millis)
}
fn timestamp(text: &str) -> Result<u64> {
    let text = text.replace(',', ".");
    let parts = text.split(':').collect::<Vec<_>>();
    ensure!(
        matches!(parts.len(), 2 | 3),
        "caption timestamp needs minutes and seconds"
    );
    let hours: u64 = if parts.len() == 3 {
        parts[0].parse()?
    } else {
        0
    };
    let minutes: u64 = parts[parts.len() - 2].parse()?;
    let seconds = decimal_ms(parts[parts.len() - 1])?;
    ensure!(
        hours < 24 && minutes < 60 && seconds < 60000,
        "invalid clock timestamp"
    );
    Ok(hours * 3600000 + minutes * 60000 + seconds)
}
fn cues(text: &str) -> Result<Vec<Segment>> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut segments = Vec::new();
    for block in normalized.split("\n\n") {
        let block = block.trim();
        if block.starts_with("WEBVTT") {
            ensure!(
                !block.contains("-->"),
                "VTT header needs a separating blank line"
            );
            continue;
        }
        if block.is_empty()
            || block == "NOTE"
            || block.starts_with("NOTE ")
            || block.starts_with("NOTE\n")
            || block.starts_with("STYLE\n")
            || block.starts_with("REGION\n")
        {
            continue;
        }
        let lines = block.lines().collect::<Vec<_>>();
        let index = lines
            .iter()
            .position(|line| line.contains("-->"))
            .context("caption cue missing timestamps")?;
        ensure!(index <= 1, "invalid caption cue header");
        let (start, end) = lines[index]
            .split_once("-->")
            .context("caption timing missing")?;
        let body = clean(&lines[index + 1..].join(" "));
        ensure!(!body.is_empty(), "caption cue has no readable text");
        segments.push(Segment {
            start_ms: timestamp(start.trim())?,
            end_ms: timestamp(
                end.split_whitespace()
                    .next()
                    .context("caption end missing")?,
            )?,
            text: body,
        });
    }
    Ok(segments)
}
fn json3(text: &str) -> Result<Vec<Segment>> {
    let value: Value = serde_json::from_str(text)?;
    let events = value["events"]
        .as_array()
        .context("JSON3 caption events missing")?;
    ensure!(events.len() <= 20000, "caption event budget exceeded");
    let mut segments = Vec::new();
    for event in events {
        let Some(parts) = event["segs"].as_array() else {
            continue;
        };
        ensure!(parts.len() <= 2048, "caption text fragment budget exceeded");
        let body = parts
            .iter()
            .map(|part| {
                part["utf8"]
                    .as_str()
                    .context("caption fragment text missing")
            })
            .collect::<Result<Vec<_>>>()?
            .join("");
        let body = clean(&body);
        if body.is_empty() {
            continue;
        }
        let start = event["tStartMs"]
            .as_u64()
            .context("caption start missing")?;
        let duration = event["dDurationMs"]
            .as_u64()
            .context("caption duration missing; no end time inferred")?;
        segments.push(Segment {
            start_ms: start,
            end_ms: start
                .checked_add(duration)
                .context("caption timestamp overflow")?,
            text: body,
        });
    }
    Ok(segments)
}
fn xml(text: &str) -> Result<Vec<Segment>> {
    use quick_xml::{events::Event, Reader, XmlVersion};
    let mut reader = Reader::from_str(text);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = Vec::<String>::new();
    let mut seen = false;
    let mut active: Option<(usize, Segment)> = None;
    let mut segments = Vec::new();
    for _ in 0..100000 {
        match reader.read_event()? {
            Event::Start(start) => {
                let tag = start.name().as_ref().to_string();
                if stack.is_empty() {
                    ensure!(
                        !seen && matches!(tag.as_str(), "transcript" | "timedtext"),
                        "one supported caption XML root required"
                    );
                    seen = true;
                }
                ensure!(stack.len() < 16, "caption XML depth exceeded");
                let attributes = start
                    .attributes()
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                ensure!(
                    attributes.len() <= 32,
                    "caption XML attribute budget exceeded"
                );
                if matches!(tag.as_str(), "text" | "p") {
                    ensure!(active.is_none(), "nested caption cues unsupported");
                    let get = |key: &str| -> Result<String> {
                        Ok(attributes
                            .iter()
                            .find(|attr| attr.key.as_ref() == key)
                            .context("caption timing attribute missing")?
                            .normalized_value(XmlVersion::Implicit1_0)?
                            .into_owned())
                    };
                    let (start_ms, duration) = if tag == "text" {
                        (decimal_ms(&get("start")?)?, decimal_ms(&get("dur")?)?)
                    } else {
                        (get("t")?.parse::<u64>()?, get("d")?.parse::<u64>()?)
                    };
                    active = Some((
                        stack.len(),
                        Segment {
                            start_ms,
                            end_ms: start_ms
                                .checked_add(duration)
                                .context("caption timestamp overflow")?,
                            text: String::new(),
                        },
                    ));
                } else if tag == "br" {
                    if let Some((_, cue)) = &mut active {
                        cue.text.push(' ');
                    }
                }
                stack.push(tag);
            }
            Event::Text(text) => {
                if let Some((_, cue)) = &mut active {
                    cue.text.push_str(&text.xml10_content());
                }
            }
            Event::CData(text) => {
                if let Some((_, cue)) = &mut active {
                    cue.text.push_str(&text.xml10_content());
                }
            }
            Event::GeneralRef(reference) => {
                let encoded = format!("&{};", reference.as_ref());
                let decoded = quick_xml::escape::unescape(&encoded)?;
                if let Some((_, cue)) = &mut active {
                    cue.text.push_str(&decoded);
                }
            }
            Event::End(_) => {
                ensure!(stack.pop().is_some(), "unbalanced caption XML");
                if active
                    .as_ref()
                    .is_some_and(|(depth, _)| *depth == stack.len())
                {
                    let (_, mut cue) = active.take().context("caption cue missing")?;
                    cue.text = clean(&cue.text);
                    segments.push(cue);
                }
            }
            Event::Decl(_) | Event::Comment(_) => (),
            Event::Eof => {
                ensure!(
                    seen && stack.is_empty() && active.is_none(),
                    "incomplete caption XML"
                );
                return Ok(segments);
            }
            _ => anyhow::bail!("caption DTDs and processing instructions are forbidden"),
        }
        ensure!(
            active
                .as_ref()
                .is_none_or(|(_, cue)| cue.text.len() <= 8192)
                && segments.len() <= 10000,
            "caption text budget exceeded"
        );
    }
    anyhow::bail!("caption XML event budget exceeded")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vtt_srt_json3_and_both_xml_dialects_keep_source_timestamps_and_text() {
        for input in [
            "WEBVTT\n\n00:01.250 --> 00:03.500 align:start\n<v Seller>Omega &amp; 00042</v>\n",
            "1\r\n00:00:01,250 --> 00:00:03,500\r\nOmega &amp; 00042\r\n",
            r#"{"events":[{"tStartMs":1250,"dDurationMs":2250,"segs":[{"utf8":"Omega & 00042"}]}]}"#,
            r#"<transcript><text start="1.25" dur="2.25">Omega &amp; 00042</text></transcript>"#,
            r#"<timedtext><body><p t="1250" d="2250"><s>Omega &amp; 00042</s></p></body></timedtext>"#,
        ] {
            let transcript = Transcript::captions(input.as_bytes()).unwrap();
            assert_eq!(transcript.segments.len(), 1);
            let first = &transcript.segments[0];
            assert_eq!((first.start_ms, first.end_ms), (1250, 3500));
            assert_eq!(first.text, "Omega & 00042");
            Transcript::from_json(&serde_json::to_vec(&transcript).unwrap()).unwrap();
        }
    }
    #[test]
    fn bad_timing_entities_oversized_or_ambiguous_data_cannot_become_a_transcript() {
        for input in [
            r#"<!DOCTYPE transcript [<!ENTITY x SYSTEM "file:///private/sentinel">]><transcript><text start="1" dur="2">&x;</text></transcript>"#,
            r#"<transcript><text start="1" dur="2">&unknown;</text></transcript>"#,
            "00:70.000 --> 00:80.000\ninvalid\n",
            "00:02.000 --> 00:01.000\nbackward\n",
            r#"{"events":[{"tStartMs":1000,"segs":[{"utf8":"no inferred end"}]}]}"#,
            "<html>not captions</html>",
            "WEBVTT\n\n",
        ] {
            assert!(Transcript::captions(input.as_bytes()).is_err(), "{input}");
        }
        assert!(Transcript::captions(&vec![b' '; LIMIT + 1]).is_err());
        assert_eq!(
            clean("value < 5 and <rare> literal, <b>blue</b>"),
            "value < 5 and <rare> literal, blue"
        );
    }
}
