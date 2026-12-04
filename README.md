# Get Audio Info

Prints the duration or metadata tags of an audio file.

Errors are printed to STDERR. Successful results are printed to STDOUT.

```plaintext
>get-audio-info --help
Prints information about an audio file.

Usage: get-audio-info.exe <COMMAND>

Commands:
  length  Print the duration of an audio file
  tag     Print the tags of an audio file
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version

>get-audio-info length --help
Print the duration of an audio file

Usage: get-audio-info.exe length [OPTIONS] <FILE>

Arguments:
  <FILE>  Target audio file

Options:
      --fast           Use fast duration calculation
  -t, --track <TRACK>  Select an audio track by its zero-based index (0 selects the default track) [default: 0]
  -j, --json           Output duration in JSON format
  -h, --help           Print help

>get-audio-info tag --help
Print the tags of an audio file

Usage: get-audio-info.exe tag [OPTIONS] <FILE>

Arguments:
  <FILE>  Target audio file

Options:
  -t, --track <TRACK>  Select an audio track by its zero-based index (0 selects the default track) [default: 0]
  -j, --json           Output tags in JSON format
  -h, --help           Print help

>get-audio-info length song.flac
0h 4m 2s 660ms

>get-audio-info length --json song.flac
{"hour":0,"minute":4,"second":2,"millisecond":660}

>get-audio-info length --fast song.flac
0h 4m 2s 660ms

>get-audio-info tag song2.flac
ALBUM: Mag Mell
ARTIST: Mili
TALB: Mag Mell
TCON:
TIT2: Nine Point Eight
TITLE: Nine Point Eight
TPE1: Mili
TPE2: Mili
TRACK: 2
TRCK: 2
TXXX: -10.86 dB
TXXX: 1.066661
TYER: 2014
YEAR: 2014

>get-audio-info tag --json song2.flac
[
  {
    "key": "ALBUM",
    "value": "Mag Mell",
    "standard_key": "Album(\"Mag Mell\")"
  },
  {
    "key": "ARTIST",
    "value": "Mili",
    "standard_key": "Artist(\"Mili\")"
  },
  {
    "key": "TALB",
    "value": "Mag Mell",
    "standard_key": "Album(\"Mag Mell\")"
  },
  {
    "key": "TCON",
    "value": "",
    "standard_key": "Genre(\"\")"
  },
  {
    "key": "TIT2",
    "value": "Nine Point Eight",
    "standard_key": "TrackTitle(\"Nine Point Eight\")"
  },
  {
    "key": "TITLE",
    "value": "Nine Point Eight",
    "standard_key": "TrackTitle(\"Nine Point Eight\")"
  },
  {
    "key": "TPE1",
    "value": "Mili",
    "standard_key": "Artist(\"Mili\")"
  },
  {
    "key": "TPE2",
    "value": "Mili",
    "standard_key": "AlbumArtist(\"Mili\")"
  },
  {
    "key": "TRACK",
    "value": "2",
    "standard_key": "TrackNumber(2)"
  },
  {
    "key": "TRCK",
    "value": "2",
    "standard_key": "TrackNumber(2)"
  },
  {
    "key": "TXXX",
    "value": "-10.86 dB",
    "standard_key": "ReplayGainTrackGain(\"-10.86 dB\")"
  },
  {
    "key": "TXXX",
    "value": "1.066661",
    "standard_key": "ReplayGainTrackPeak(\"1.066661\")"
  },
  {
    "key": "TYER",
    "value": "2014",
    "standard_key": "RecordingYear(2014)"
  },
  {
    "key": "YEAR",
    "value": "2014",
    "standard_key": "RecordingYear(2014)"
  }
]

>get-audio-info tag --track 1 concert.ogg
TITLE: Second Track
```

`--track` uses the container's zero-based track index. Index `0` selects the format's default audio track; other indexes select that exact track and must refer to an audio track. The tag command scans the stream so it can see metadata revisions embedded later in formats such as OGG; a later declaration of the same tag replaces its earlier value.

Duration is decoded by default. Decode or packet errors fail the command rather than returning a partial duration. `--fast` uses duration information stored in the file when available and may be less accurate.
