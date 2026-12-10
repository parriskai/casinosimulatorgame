use std::{io::Cursor, sync::{Arc, OnceLock}, thread::JoinHandle, time::Duration};

use ahash::AHashMap;
use crossbeam::channel::{Receiver, Sender};
use glfw::Key::H;
use kira::{AudioManager as InternalAudioManager, AudioManagerSettings as InternalAudioManagerSettings, DefaultBackend, Tween, sound::{PlaybackState, static_sound::{StaticSoundData, StaticSoundHandle}}};
use rand::RngExt;
use slotmap::SlotMap;
use wgpu::naga::compact::KeepUnused::No;
use crate::prelude::*;

slotmap::new_key_type!{
    struct PlayingTrackKey;
}

struct PlayingSoundData{
    handle: StaticSoundHandle,
    audio: usize,
    repeat: bool,
}

pub struct AudioManager{
    command_channel: Receiver<AudioCommand>,
    
    vfs: Arc<dyn CasinoFS>,

    audio_tracks: Vec<StaticSoundData>,
    audio_tracks_by_name: AHashMap<String, usize>,

    playing_tracks: SlotMap<PlayingTrackKey, PlayingSoundData>,

    iam: InternalAudioManager<DefaultBackend>,
} impl AudioManager{
    pub fn create(vfs: Arc<dyn CasinoFS>) -> AudioManager{
        let (command_sender, command_channel) = crossbeam::channel::unbounded();

        AUDIO_COMMAND_SENDER.set(command_sender).expect("Audio engine already initialized");
            
        let iam = InternalAudioManager::new(InternalAudioManagerSettings::default()).unwrap();

        AudioManager{
            command_channel,

            vfs,

            audio_tracks: Vec::new(),
            audio_tracks_by_name: AHashMap::new(),

            playing_tracks: SlotMap::with_key(),

            iam
        }
    }

    fn get_audio_track(&mut self, file: &str) -> GResult<usize>{
        let entry = self.audio_tracks_by_name.entry(file.to_string());
        entry.or_try_insert_with(|| {
            let file = self.vfs.read_all(file).g_err()?.to_vec();
            let buf = Cursor::new(file);
            let sound_data = StaticSoundData::from_cursor(buf).unwrap();

            let index = self.audio_tracks.len();

            self.audio_tracks.push(sound_data);

            Ok(index)
        }).cloned()
    }

    fn play(&mut self, audio: usize, repeat: bool, volume: f32) -> PlayingTrackKey{
        tracing::info!(target: "AudioManager", "Audio track {:?} starting", audio);

        let mut handle = self.iam.play(self.audio_tracks[audio].clone()).unwrap();
        
        handle.set_volume(volume, Tween::default());

        let track = PlayingSoundData{
            handle,
            audio,
            repeat
        };

        self.playing_tracks.insert(track)

    }

    fn audio_thread(&mut self){
        loop {
            let commands: Vec<AudioCommand> = self.command_channel.try_iter().collect();

            for command in commands{
                match command{
                    AudioCommand::CreateAudio(file, reply) => {
                        reply.send(self.get_audio_track(file)).unwrap();
                    },

                    AudioCommand::PlayAudio(audio, repeat, volume, reply) => {
                        reply.send(self.play(audio, repeat, volume)).unwrap();
                    },

                    AudioCommand::PauseAudio(audio) => {
                        self.playing_tracks[audio].handle.pause(Tween{start_time: kira::StartTime::Immediate, duration: Duration::from_millis(500), easing: kira::Easing::Linear});
                    }

                    AudioCommand::ResumeAudio(audio) => {
                        self.playing_tracks[audio].handle.resume(Tween{start_time: kira::StartTime::Immediate, duration: Duration::from_millis(500), easing: kira::Easing::Linear});
                    }

                    AudioCommand::SetRepeat(audio, repeat) => {
                        self.playing_tracks[audio].repeat = repeat;
                    }

                    AudioCommand::SetVolume(audio, volume) => {
                        self.playing_tracks[audio].handle.set_volume(volume, Tween::default());
                    }

                    AudioCommand::StopAudio(audio) => {
                        self.playing_tracks.remove(audio).unwrap().handle.stop(Tween::default());
                    }

                    AudioCommand::ShutdownAudioManager => {
                        return;
                    }
                }
            }

            self.playing_tracks.retain(|_, track|{
                let state = track.handle.state();

                if state == PlaybackState::Stopped{
                    if track.repeat{
                        tracing::info!(target: "AudioManager", "Audio track {:?} finished, repeating", track.audio);
                        track.handle = self.iam.play(self.audio_tracks[track.audio].clone()).unwrap();
                    } else {
                        tracing::debug!(target: "AudioManager", "Audio track {:?} finished", track.audio);
                        return false;
                    }
                }
                return true;
            });
        }
    }

    pub fn run(mut self) -> JoinHandle<()>{
        std::thread::Builder::new()
            .name("Audio Engine".into())
            .spawn(move || {
                self.audio_thread();
            })
            .expect("Failed to spawn audio thread")
    }
}

enum AudioCommand{
    CreateAudio(&'static str, crossbeam::channel::Sender<GResult<usize>>),

    PlayAudio(usize, bool, f32, crossbeam::channel::Sender<PlayingTrackKey>),
    PauseAudio(PlayingTrackKey),
    ResumeAudio(PlayingTrackKey),

    SetRepeat(PlayingTrackKey, bool),
    SetVolume(PlayingTrackKey, f32),

    StopAudio(PlayingTrackKey),

    ShutdownAudioManager
}


static AUDIO_COMMAND_SENDER: OnceLock<Sender<AudioCommand>> = OnceLock::new();

fn send_audio_command(command: AudioCommand) {
    AUDIO_COMMAND_SENDER.get()
        .expect("Audio engine not initialized")
        .send(command)
        .expect("Audio thread disconnected");
}

pub unsafe fn shutdown_audio(jh: JoinHandle<()>) {
    send_audio_command(AudioCommand::ShutdownAudioManager);
    jh.join().unwrap();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioTrack(usize);
impl AudioTrack{
    pub fn create(file: &'static str) -> GResult<AudioTrack>{
        let (tx, rx) = crossbeam::channel::bounded(1);

        send_audio_command(AudioCommand::CreateAudio(file, tx));

        let handle = rx.recv().unwrap()?;

        Ok(AudioTrack(handle))
    }

    pub fn play(&self, repeat: bool, volume: f32) -> PlayingTrack{
        let (tx, rx) = crossbeam::channel::bounded(1);

        send_audio_command(AudioCommand::PlayAudio(self.0, repeat, volume, tx));

        let handle = rx.recv().unwrap();

        PlayingTrack(handle)
    }
}

pub struct PlayingTrack(PlayingTrackKey);
impl PlayingTrack{
    pub fn pause(&self){
        send_audio_command(AudioCommand::PauseAudio(self.0));
    }

    pub fn resume(&self){
        send_audio_command(AudioCommand::ResumeAudio(self.0));
    }

    pub fn set_repeat(&self, repeat: bool){
        send_audio_command(AudioCommand::SetRepeat(self.0, repeat));
    }

    pub fn set_volume(&self, volume: f32){
        send_audio_command(AudioCommand::SetVolume(self.0, volume));
    }

    pub fn stop_audio(self){
        send_audio_command(AudioCommand::StopAudio(self.0));
    }
}

pub struct SoundArray{
    audio_tracks: Vec<AudioTrack>
} impl SoundArray{
    pub fn create(files: Vec<&'static str>) -> SoundArray{
        let audio_tracks: Vec<AudioTrack> = files.into_iter().filter_map(|file| {
                match AudioTrack::create(file){
                    Ok(at) => Some(at),
                    Err(e) => {
                        tracing::error!("Failed to load audio track {file} from sound array because {e}");
                        None
                    }
                }
            }
        ).collect();

        SoundArray{
            audio_tracks
        }
    }

    pub fn play_random(&self, rng: &mut rand::rngs::ThreadRng, volume: f32) -> PlayingTrack{
        assert!(!self.audio_tracks.is_empty(), "No sounds to play!");
        
        self.audio_tracks[rng.random_range(0..self.audio_tracks.len())].play(false, volume)
    }
}