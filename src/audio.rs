use std::{error::Error, fs::File, path::Path};
use symphonia::core::{
  formats::{FormatOptions, FormatReader, TrackType, probe::Hint},
  io::MediaSourceStream,
  meta::MetadataOptions,
};

pub fn select_track(format: &dyn FormatReader, track_index: usize) -> Result<u32, Box<dyn Error>> {
  let track = if track_index == 0 {
    format.default_track(TrackType::Audio)
  } else {
    format.tracks().get(track_index).filter(|track| track.codec_params.as_ref().and_then(|params| params.audio()).is_some())
  }
  .ok_or_else(|| std::io::Error::other(format!("Audio track {track_index} not found.")))?;

  Ok(track.id)
}

pub fn open_audio(path: &Path) -> Result<Box<dyn FormatReader>, Box<dyn Error>> {
  let file = File::open(path)?;
  let mss = MediaSourceStream::new(Box::new(file), Default::default());
  let mut hint = Hint::new();

  if let Some(extension) = path.extension() {
    if let Some(extension) = extension.to_str() {
      hint.with_extension(extension);
    }
  }

  let format = symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())?;

  Ok(format)
}
