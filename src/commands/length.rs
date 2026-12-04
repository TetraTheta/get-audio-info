use serde::Serialize;
use std::{error::Error, io, path::Path};
use symphonia::core::{
  codecs::audio::{AudioDecoder, AudioDecoderOptions},
  errors::Error as SymphoniaError,
  formats::{FormatReader, Track},
};

use crate::audio::open_audio;
use crate::audio::select_track;

#[derive(Serialize)]
struct AudioLength {
  hour: u64,
  minute: u64,
  second: u64,
  millisecond: u64,
}

impl AudioLength {
  fn from_milliseconds(ms: u64) -> Self {
    Self { hour: ms / 3_600_000, minute: (ms / 60_000) % 60, second: (ms / 1_000) % 60, millisecond: ms % 1_000 }
  }
}

fn make_error(message: &str) -> Box<dyn Error> {
  Box::new(io::Error::other(message.to_string()))
}

fn print_length(total_ms: u64, json: bool) -> Result<(), Box<dyn Error>> {
  let length = AudioLength::from_milliseconds(total_ms);

  if json {
    println!("{}", serde_json::to_string(&length)?);
  } else {
    println!("{}h {}m {}s {}ms", length.hour, length.minute, length.second, length.millisecond);
  }

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn milliseconds_split_into_hour_minute_second_and_millisecond() {
    let length = AudioLength::from_milliseconds(3_661_234);

    assert_eq!(length.hour, 1);
    assert_eq!(length.minute, 1);
    assert_eq!(length.second, 1);
    assert_eq!(length.millisecond, 234);
  }
}

// Fast calculation using track information.
fn get_fast_duration_from_track(track: &Track) -> Result<u64, Box<dyn Error>> {
  // Prefer the track's duration and time base.
  if let (Some(duration), Some(time_base)) = (track.duration, track.time_base) {
    if let Some(time) = time_base.calc_duration(duration) {
      return Ok((time.as_secs_f64() * 1000.0).round() as u64);
    }
  }

  // Fall back to frame count and sample rate.
  let codec_params = track.codec_params.as_ref().ok_or_else(|| io::Error::other("Missing codec parameters."))?;
  let frames = track.num_frames.ok_or_else(|| io::Error::other("Missing frame count."))?;
  let sample_rate = codec_params.audio().and_then(|audio| audio.sample_rate).ok_or_else(|| io::Error::other("Missing sample rate."))?;
  let total_ms = (frames as f64 / sample_rate as f64 * 1000.0).round() as u64;

  Ok(total_ms)
}

// Create a decoder for the current default audio track.
fn create_decoder(format: &dyn FormatReader, track_id: u32) -> Result<Box<dyn AudioDecoder>, Box<dyn Error>> {
  let track = format.tracks().iter().find(|track| track.id == track_id).ok_or_else(|| io::Error::other("Audio track not found."))?;
  let codec_params = track.codec_params.as_ref().ok_or_else(|| io::Error::other("Missing codec parameters."))?;
  let audio_params = codec_params.audio().ok_or_else(|| io::Error::other("Missing audio codec parameters."))?;
  let decoder = symphonia::default::get_codecs().make_audio_decoder(audio_params, &AudioDecoderOptions::default())?;

  Ok(decoder)
}

// Accurate calculation by decoding audio packets.
fn get_decoded_duration(path: &Path, track_id: u32) -> Result<u64, Box<dyn Error>> {
  let mut format = open_audio(path)?;
  let mut decoder = create_decoder(format.as_ref(), track_id)?;
  let mut total_seconds = 0.0f64;

  loop {
    let packet = match format.next_packet() {
      Ok(Some(packet)) => packet,
      // Normal end of stream.
      Ok(None) => break,
      // The stream configuration has changed.
      Err(SymphoniaError::ResetRequired) => {
        // Finalize the previous decoder.
        let _ = decoder.finalize();
        // Re-create the decoder for the new stream.
        decoder = create_decoder(format.as_ref(), track_id)?;
        continue;
      },
      // An actual demuxing or I/O error.
      Err(err) => {
        return Err(Box::new(err));
      },
    };

    if packet.track_id != track_id {
      continue;
    }

    match decoder.decode(&packet) {
      Ok(decoded) => {
        let sample_rate = decoded.spec().rate();
        if sample_rate == 0 {
          continue;
        }
        total_seconds += decoded.frames() as f64 / sample_rate as f64;
      },
      // Skip damaged or undecodable packets.
      Err(SymphoniaError::DecodeError(message)) => return Err(make_error(&format!("Audio packet could not be decoded: {message}"))),
      Err(SymphoniaError::IoError(error)) => return Err(Box::new(error)),
      Err(SymphoniaError::ResetRequired) => {
        return Err(make_error("Decoder reset required while decoding a packet."));
      },
      Err(err) => {
        return Err(Box::new(err));
      },
    }
  }

  // Finalize the last decoder.
  let _finalize_result = decoder.finalize();

  Ok((total_seconds * 1000.0).round() as u64)
}

pub fn run(path: &Path, json: bool, fast: bool, track_index: usize) -> Result<(), Box<dyn Error>> {
  let format = open_audio(path)?;
  let track_id = select_track(format.as_ref(), track_index)?;
  let total_ms = if fast {
    let track = format.tracks().iter().find(|track| track.id == track_id).ok_or_else(|| io::Error::other("Audio track not found."))?;
    get_fast_duration_from_track(track)?
  } else {
    get_decoded_duration(path, track_id)?
  };

  print_length(total_ms, json)
}
