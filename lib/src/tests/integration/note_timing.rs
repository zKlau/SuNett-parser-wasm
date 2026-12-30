use super::super::read_file;
use crate::model::key_signature::{Duration, DURATION_QUARTER_TIME};
use crate::model::song::Song;
use crate::types::enums::BeatStatus;
use std::fs;

fn older_songs() -> Vec<(String, Song)> {
    let mut songs = Vec::new();
    for entry in fs::read_dir("../test").unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let data = read_file(name.clone());
        let mut song = Song::default();
        let result = match name.rsplit('.').next().unwrap() {
            "gp3" => song.read_gp3(&data),
            "gp4" => song.read_gp4(&data),
            "gp5" => song.read_gp5(&data),
            _ => continue,
        };
        result.unwrap_or_else(|e| panic!("{name}: {e}"));
        songs.push((name, song));
    }
    assert!(!songs.is_empty());
    songs
}

#[test]
fn tuplets_shorten_notes() {
    for (value, enters, times, expected) in [(4, 3, 2, 640), (8, 3, 2, 320), (8, 5, 4, 384), (16, 6, 4, 160)] {
        let duration = Duration { value, tuplet_enters: enters, tuplet_times: times, ..Default::default() };
        assert_eq!(duration.time(), expected, "1/{value} in {enters}:{times}");
    }
}

#[test]
fn every_voice_starts_with_its_measure() {
    for (name, song) in older_songs() {
        for track in &song.tracks {
            for (index, measure) in track.measures.iter().enumerate() {
                assert_eq!(measure.start, DURATION_QUARTER_TIME, "{name} measure {index}");
                for voice in &measure.voices {
                    let mut expected = measure.start;
                    for beat in &voice.beats {
                        assert_eq!(beat.start, Some(expected), "{name} measure {index}");
                        if beat.status != BeatStatus::Empty {
                            expected += i64::from(beat.duration.time());
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn measures_carry_their_time_signature() {
    for (name, song) in older_songs() {
        for track in &song.tracks {
            for (index, measure) in track.measures.iter().enumerate() {
                assert_eq!(measure.time_signature, song.measure_headers[index].time_signature, "{name} measure {index}");
            }
        }
    }
}
