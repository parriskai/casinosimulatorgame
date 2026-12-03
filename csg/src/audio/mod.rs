use std::{io::Cursor, sync::Arc};

use ahash::AHashMap;
use kira::{AudioManager as InternalAudioManager, AudioManagerSettings as InternalAudioManagerSettings, DefaultBackend, sound::{PlaybackState, static_sound::{StaticSoundData, StaticSoundHandle}}};
use slotmap::SlotMap;
use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioTrack(usize);

slotmap::new_key_type!{
    struct PlayingTrackKey;
}

pub struct PlayingTrack(PlayingTrackKey);

struct PlayingSoundData{
    handle: StaticSoundHandle,
    audio: AudioTrack,
    repeat: bool,
}

pub struct AudioManager{
    vfs: Arc<dyn CasinoFS>,

    audio_tracks: Vec<StaticSoundData>,
    audio_tracks_by_name: AHashMap<String, AudioTrack>,

    playing_tracks: SlotMap<PlayingTrackKey, PlayingSoundData>,

    iam: InternalAudioManager<DefaultBackend>,
} impl AudioManager{
    pub fn create(vfs: Arc<dyn CasinoFS>) -> AudioManager{
        let iam = InternalAudioManager::new(InternalAudioManagerSettings::default()).unwrap();

        AudioManager{
            vfs,

            audio_tracks: Vec::new(),
            audio_tracks_by_name: AHashMap::new(),

            playing_tracks: SlotMap::with_key(),

            iam
        }
    }

    pub fn get_audio_track(&mut self, file: &str) -> GResult<AudioTrack>{
        let entry = self.audio_tracks_by_name.entry(file.to_string());
        entry.or_try_insert_with(|| {
            let file = self.vfs.read_all(file).g_err()?.to_vec();
            let buf = Cursor::new(file);
            let sound_data = StaticSoundData::from_cursor(buf).unwrap();

            let index = AudioTrack(self.audio_tracks.len());

            self.audio_tracks.push(sound_data);

            Ok(index)
        }).cloned()
    }

    pub fn play(&mut self, audio: AudioTrack, repeat: bool) -> PlayingTrack{
        tracing::info!(target: "AudioManager", "Audio track {:?} starting", audio);

        let handle = self.iam.play(self.audio_tracks[audio.0].clone()).unwrap();
        let track = PlayingSoundData{
            handle,
            audio,
            repeat
        };

        PlayingTrack(self.playing_tracks.insert(track))

    }

    pub fn tick(&mut self){
        self.playing_tracks.retain(|_, track|{
            let state = track.handle.state();

            if state == PlaybackState::Stopped{
                if track.repeat{
                    tracing::info!(target: "AudioManager", "Audio track {:?} finished, repeating", track.audio);
                    track.handle = self.iam.play(self.audio_tracks[track.audio.0].clone()).unwrap();
                } else {
                    tracing::debug!(target: "AudioManager", "Audio track {:?} finished", track.audio);
                    return false;
                }
            }
            return true;
        });
    }
}