use serde::Serialize;
use std::{collections::BTreeMap, error::Error, path::Path};
use symphonia::core::{
  formats::FormatReader,
  meta::{MetadataRevision, RawValue, Tag},
};

use crate::audio::open_audio;
use crate::audio::select_track;

#[derive(Serialize, Clone)]
struct AudioTag {
  key: String,
  value: String,
  standard_key: Option<String>,
}

fn raw_value_to_string(value: &RawValue) -> String {
  match value {
    RawValue::String(value) => value.to_string(),
    RawValue::StringList(values) => values.join(", "),
    RawValue::UnsignedInt(value) => value.to_string(),
    RawValue::SignedInt(value) => value.to_string(),
    RawValue::Float(value) => value.to_string(),
    RawValue::Boolean(value) => value.to_string(),
    RawValue::Flag => String::new(),
    RawValue::Binary(data) => data.iter().map(|byte| format!("{:02X}", byte)).collect::<String>(),
    _ => String::new(),
  }
}

fn convert_tag(tag: &Tag) -> AudioTag {
  AudioTag { key: tag.raw.key.clone(), value: raw_value_to_string(&tag.raw.value), standard_key: tag.std.as_ref().map(|key| format!("{:?}", key)) }
}

// Use the raw key and standard key to identify a tag.
// A newer revision replaces the previous value.
fn collect_revision(revision: &MetadataRevision, tags: &mut BTreeMap<(String, String), AudioTag>) {
  for tag in &revision.media.tags {
    let converted = convert_tag(tag);
    let identity = (converted.key.to_ascii_uppercase(), converted.standard_key.clone().unwrap_or_default());

    tags.insert(identity, converted);
  }
}

// Consume every metadata revision currently available.
fn collect_metadata(format: &mut dyn FormatReader, tags: &mut BTreeMap<(String, String), AudioTag>) {
  let mut metadata = format.metadata();

  loop {
    if let Some(revision) = metadata.current() {
      collect_revision(revision, tags);
    }

    if metadata.is_latest() {
      break;
    }

    metadata.pop();
  }
}

pub fn run(path: &Path, json: bool, track_index: usize) -> Result<(), Box<dyn Error>> {
  let mut format = open_audio(path)?;
  let track_id = select_track(format.as_ref(), track_index)?;
  let mut tags: BTreeMap<(String, String), AudioTag> = BTreeMap::new();

  // Collect metadata found during probing.
  collect_metadata(format.as_mut(), &mut tags);

  // Read the entire file to discover additional metadata.
  loop {
    match format.next_packet() {
      Ok(Some(packet)) => {
        if packet.track_id == track_id {
          collect_metadata(format.as_mut(), &mut tags);
        }
      },
      Ok(None) => break,
      Err(symphonia::core::errors::Error::ResetRequired) => {
        return Err("Audio track configuration changed while reading metadata.".into());
      },
      Err(err) => {
        return Err(Box::new(err));
      },
    }
    // Collect newly discovered metadata revisions.
    collect_metadata(format.as_mut(), &mut tags);
  }

  // Collect metadata one last time after reaching EOF.
  collect_metadata(format.as_mut(), &mut tags);

  let output: Vec<AudioTag> = tags.into_values().collect();

  if json {
    println!("{}", serde_json::to_string_pretty(&output)?);
  } else {
    for tag in output {
      println!("{}: {}", tag.key, tag.value);
    }
  }

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn later_revision_replaces_the_same_tag() {
    let mut tags = BTreeMap::new();
    let first = AudioTag { key: "TITLE".into(), value: "old".into(), standard_key: Some("TrackTitle".into()) };
    let later = AudioTag { key: "TITLE".into(), value: "new".into(), standard_key: Some("TrackTitle".into()) };
    let identity = (String::from("TITLE"), String::from("TrackTitle"));

    tags.insert(identity.clone(), first);
    tags.insert(identity.clone(), later);

    assert_eq!(tags.get(&identity).map(|tag| tag.value.as_str()), Some("new"));
  }
}
